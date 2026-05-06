mod config;
mod models;
mod server;

use cn_tigerbeetle::Client;
use proto::ledger::ledger_service_server::LedgerServiceServer;
use service::grpc::GrpcServer;
use tonic::transport::Server;

use crate::{config::ServiceConfig, server::LedgerServer};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = GrpcServer::<ServiceConfig, ()>::new()?;
    let pg_pool = server.pg_pool().await?;
    let config = server.config().config.clone();
    let tg_addr = format!("{}:{}", &config.tigerbeetle.host, &config.tigerbeetle.port);
    let client = Client::new(0, &tg_addr).unwrap();
    let service = LedgerServiceServer::new(LedgerServer { client, pg_pool });

    server.serve(Server::builder().add_service(service)).await?;

    Ok(())
}
