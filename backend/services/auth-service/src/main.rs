mod config;
mod models;
mod secret;
mod server;

use crate::config::ServiceConfig;
use crate::secret::SecretRaw;
use crate::server::AuthServer;
use proto::auth::auth_service_server::AuthServiceServer;
use service::grpc::GrpcServer;
use tonic::transport::Server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = GrpcServer::<ServiceConfig, SecretRaw>::new()?;
    let pg_pool = server.pg_pool().await?;
    let secret = server.secret().config.load_secret();
    let service = AuthServiceServer::new(AuthServer {
        pg_pool,
        config: server.config().config.clone(),
        secret,
    });

    server.serve(Server::builder().add_service(service)).await?;

    Ok(())
}
