// use crate::{
//     ServiceConfig,
//     cli::{ServiceCli, ServiceCommand},
//     server::{Server, ServerKind, rest::RestServer},
// };
// use axum::Router;
// use clap::Parser;
// use sqlx::prelude::*;
// use sqlx::{
//     PgPool,
//     postgres::{PgConnectOptions, PgPoolOptions},
// };
// use std::time::Duration;
//
// #[derive(Debug)]
// pub struct Service {
//     command: ServiceCommand,
//     config: ServiceConfig,
//     server: ServerKind,
// }
//
// impl Service {
//     pub fn new() -> Result<Self, crate::Error> {
//         // HookBuilder::default()
//         //     .capture_backtrace_by_default(true)
//         //     .install()?;
//         let cli = ServiceCli::parse();
//         match &cli.command {
//             ServiceCommand::Serve { config_file } => {
//                 let config = ServiceConfig::load(config_file)?;
//                 Ok(Self {
//                     command: cli.command.clone(),
//                     config,
//                     server: ServerKind::Rest(RestServer::new()),
//                 })
//             } // ServiceCommand::GenerateOpenapi { output } => {
//               //     std::fs::write(output, serde_yaml::to_string(&openapi)?)?;
//               //     println!("OpenAPI spec written to {output}");
//               //     std::process::exit(0);
//               // }
//         }
//     }
//
//     pub fn config(&self) -> &ServiceConfig {
//         &self.config
//     }
//
//     // pub fn config(&self) -> &C {
//     //     &self.config.config
//     // }
//
//     pub async fn pg_pool(&self) -> Result<PgPool, crate::Error> {
//         let config = self
//             .config
//             .database
//             .as_ref()
//             .ok_or_else(|| crate::Error::MissingConfig("database"))?;
//         let options = PgConnectOptions::new()
//             .host(&config.host)
//             .port(config.port)
//             .database(&config.database)
//             .username(&config.username)
//             .password(&config.password);
//         let pool = PgPoolOptions::new()
//             .max_lifetime(Some(Duration::from_secs(config.conn_max_lifetime_secs)))
//             .max_connections(config.max_open_conns)
//             .connect_with(options)
//             .await?;
//
//         // Check for writable database connection
//         match sqlx::query("SHOW transaction_read_only")
//             .fetch_one(&pool)
//             .await
//             .and_then(|row| row.try_get::<String, _>("transaction_read_only"))
//         {
//             Ok(result) => match result.as_str() {
//                 // Read-only is disabled - this is a writable connection
//                 "off" => Ok(pool),
//                 _ => Err(crate::Error::NotWritableDatabase),
//             },
//             Err(error) => Err(crate::Error::SqlxError(error)),
//         }
//     }
//
//     // pub fn add_routes(mut self, routes: impl Into<Router>) -> Self {
//     //     self.server = self.server.add_routes(routes);
//     //     self
//     // }
//
//     pub async fn start(self) -> Result<(), crate::Error> {
//         match self.command {
//             ServiceCommand::Serve { .. } => {
//                 self.server.serve(self.config.server).await?.await??;
//                 Ok(())
//             } // ServiceCommand::Job { scheduled, job, .. } => {
//               //     if scheduled {
//               //         // Run all enabled jobs
//               //         let mut job_handles = vec![];
//               //         for (name, job) in self.jobs.into_iter() {
//               //             let config = self
//               //                 .config
//               //                 .job
//               //                 .get(name)
//               //                 .ok_or(crate::Error::MissingConfig(job.name()))?;
//               //             if config.enabled {
//               //                 job_handles.push(job.spawn(config.schedule.clone()));
//               //             }
//               //         }
//               //         // Start server to serve metrics endpoint
//               //         self.server.serve(&self.config.server).await?.await??;
//               //         // Abort jobs when server stops
//               //         for handle in job_handles {
//               //             handle.abort();
//               //         }
//               //     } else {
//               //         let job =
//               //             job.ok_or_else(|| crate::Error::invalid_argument("Missing JOB argument"))?;
//               //         let job = self
//               //             .jobs
//               //             .get(job.as_str())
//               //             .ok_or_else(|| crate::Error::invalid_scheduled_job(job))?;
//               //         job.execute().await?;
//               //     }
//               //     Ok(())
//               // }
//               // ServiceCommand::GenerateOpenapi { .. } => {
//               //     unreachable!("generate-openapi is executed in new() and exits immediately")
//               // }
//         }
//     }
// }
