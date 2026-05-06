mod config;
mod models;
mod server;

use crate::{config::ServiceConfig, server::WalletServer};
use proto::wallet::wallet_service_server::WalletServiceServer;
use service::grpc::GrpcServer;
use tonic::transport::Server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = GrpcServer::<ServiceConfig, ()>::new()?;
    let pg_pool = server.pg_pool().await?;
    let service = WalletServiceServer::new(WalletServer {
        pg_pool,
        config: server.config().config.clone(),
    });

    server.serve(Server::builder().add_service(service)).await?;

    Ok(())
}
