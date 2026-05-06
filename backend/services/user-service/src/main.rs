mod config;
mod models;
mod server;

use crate::{config::ServiceConfig, server::UserServer};
use proto::user::user_service_server::UserServiceServer;
use service::grpc::GrpcServer;
use tonic::transport::Server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = GrpcServer::<ServiceConfig, ()>::new()?;
    let pg_pool = server.pg_pool().await?;
    let service = UserServiceServer::new(UserServer {
        pg_pool,
        config: server.config().config.clone(),
    });

    server.serve(Server::builder().add_service(service)).await?;

    Ok(())
}
