use auth::{Jwk, JwkCache};
use proto::auth::{GetJwkRequest, auth_service_client::AuthServiceClient};
use tonic::Request;

// async fn backoff_retry(attempt: u32) {
//     let base = 2u64.pow(attempt.min(6)); // cap at 64s
//     let mut rng = rng();
//     let jitter = rng.random_range(0..1000);
//
//     let delay = Duration::from_millis(base * 1000 + jitter);
//     sleep(delay).await;
// }

async fn fetch_jwks(
    client: &mut AuthServiceClient<tonic::transport::Channel>,
) -> Result<Vec<Jwk>, String> {
    let response = client
        .get_jwk(Request::new(GetJwkRequest {}))
        .await
        .map_err(|e| format!("gRPC error: {}", e))?
        .into_inner();

    Ok(response
        .keys
        .into_iter()
        .map(|k| Jwk {
            kid: k.kid,
            kty: k.kty,
            alg: k.alg,
            r#use: k.r#use,
            n: k.n,
            e: k.e,
        })
        .collect())
}

async fn jwk_updater_task(
    cache: JwkCache,
    mut client: AuthServiceClient<tonic::transport::Channel>,
) {
    // let mut attempt = 0;

    loop {
        match fetch_jwks(&mut client).await {
            Ok(jwks) => {
                cache.replace_all(jwks).await;

                // attempt = 0;
                println!("✅ JWK updated");

                tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
            }
            Err(err) => {
                // attempt += 1;
                eprintln!("❌ JWK fetch failed: {}", err);

                // backoff_retry(attempt).await;
            }
        }
    }
}

pub async fn spawn_jwk_updater_task(cache: JwkCache) {
    let client = AuthServiceClient::connect("http://auth-service:50051")
        .await
        .unwrap();

    let jwks = fetch_jwks(&mut client.clone()).await.unwrap();
    cache.replace_all(jwks).await;

    tokio::spawn({
        async move {
            jwk_updater_task(cache, client).await;
        }
    });
}
