use clap::Parser;
use serde::de::DeserializeOwned;
use sqlx::prelude::*;
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use std::time::Duration;
use tonic::transport::server::Router;

use crate::cli::{ServiceCli, ServiceCommand};
use crate::grpc::{GrpcSecretConfig, GrpcServiceConfig};

#[derive(Debug)]
pub struct GrpcServer<C, S> {
    command: ServiceCommand,
    config: GrpcServiceConfig<C>,
    secret: Option<GrpcSecretConfig<S>>,
}

impl<C: DeserializeOwned, S: DeserializeOwned> GrpcServer<C, S> {
    pub fn new() -> Result<Self, crate::error::Error> {
        // HookBuilder::default()
        //     .capture_backtrace_by_default(true)
        //     .install()?;
        let cli = ServiceCli::parse();
        match &cli.command {
            ServiceCommand::Serve {
                config_file,
                secret_file,
            } => {
                let config = GrpcServiceConfig::load(config_file)?;
                let secret: Option<GrpcSecretConfig<S>> = match secret_file {
                    Some(secret_file) => Some(GrpcSecretConfig::<S>::load(secret_file)?),
                    None => None,
                };

                Ok(Self {
                    config,
                    secret,
                    command: cli.command.clone(),
                })
            }
            ServiceCommand::GenerateOpenapi { output: _ } => {
                std::process::exit(0);
            }
        }
    }

    pub async fn serve(&self, router: Router) -> Result<(), Box<dyn std::error::Error>> {
        let addr = format!("{}:{}", &self.config.server.host, &self.config.server.port).parse()?;
        println!("App is running on {}", addr);
        router.serve(addr).await?;
        Ok(())
    }

    pub async fn pg_pool(&self) -> Result<PgPool, crate::error::Error> {
        let config = self
            .config
            .database
            .as_ref()
            .ok_or_else(|| crate::error::Error::MissingConfig("database"))?;
        let options = PgConnectOptions::new()
            .host(&config.host)
            .port(config.port)
            .database(&config.name)
            .username(&config.username)
            .password(&config.password);
        let pool = PgPoolOptions::new()
            .max_lifetime(Some(Duration::from_secs(config.conn_max_lifetime_secs)))
            .max_connections(config.max_open_conns)
            .connect_with(options)
            .await?;

        // Check for writable database connection
        match sqlx::query("SHOW transaction_read_only")
            .fetch_one(&pool)
            .await
            .and_then(|row| row.try_get::<String, _>("transaction_read_only"))
        {
            Ok(result) => match result.as_str() {
                // Read-only is disabled - this is a writable connection
                "off" => Ok(pool),
                _ => Err(crate::error::Error::NotWritableDatabase),
            },
            Err(error) => Err(crate::error::Error::SqlxError(error)),
        }
    }

    pub fn config(&self) -> &GrpcServiceConfig<C> {
        &self.config
    }

    pub fn secret(&self) -> &GrpcSecretConfig<S> {
        self.secret.as_ref().expect("Missing secret")
    }
}
