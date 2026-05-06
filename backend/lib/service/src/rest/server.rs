use crate::{
    cli::{ServiceCli, ServiceCommand},
    middleware::{catch_panic::CatchPanicHandler, cors::get_cors},
    rest::RestServiceConfig,
    routes::healthcheck,
};
use axum::{Router, routing::get};
use axum_cookie::CookieLayer;
use clap::Parser;
use tokio::{
    net::TcpListener,
    signal::unix::{SignalKind, signal},
    task::JoinHandle,
};
use tower_http::catch_panic::CatchPanicLayer;
use utoipa::openapi::OpenApi;

#[derive(Debug)]
pub struct RestServer {
    command: ServiceCommand,
    config: RestServiceConfig,
    router: Router,
}

impl RestServer {
    pub fn new(openapi: OpenApi) -> Result<Self, crate::error::Error> {
        // HookBuilder::default()
        //     .capture_backtrace_by_default(true)
        //     .install()?;
        let cli = ServiceCli::parse();
        match &cli.command {
            ServiceCommand::Serve {
                config_file,
                secret_file: _,
            } => {
                let config = RestServiceConfig::load(config_file)?;
                Ok(Self {
                    config,
                    command: cli.command.clone(),
                    router: Router::new(),
                })
            }
            ServiceCommand::GenerateOpenapi { output } => {
                std::fs::write(output, serde_yaml::to_string(&openapi)?)?;
                println!("OpenAPI spec written to {output}");
                std::process::exit(0);
            }
        }
    }

    pub fn add_routes(mut self, routes: impl Into<Router>) -> Self {
        self.router = self.router.merge(routes);
        self
    }

    pub fn config(&self) -> &RestServiceConfig {
        &self.config
    }

    pub async fn serve(self) -> Result<JoinHandle<Result<(), std::io::Error>>, std::io::Error> {
        let router = self
            .router
            .layer(get_cors())
            .layer(CookieLayer::strict())
            .route("/healthz", get(healthcheck))
            // .route("/metrics", get(routes::prometheus_metrics));
            .layer(CatchPanicLayer::custom(CatchPanicHandler));

        let addr = format!("{}:{}", self.config.server.host, self.config.server.port);
        let listener = TcpListener::bind(&addr).await?;

        let server_handle = tokio::spawn(async move {
            println!("App running on {}", &addr);
            axum::serve(listener, router)
                .with_graceful_shutdown(shutdown_handler())
                .await
        });

        Ok(server_handle)
    }
}

async fn shutdown_handler() {
    if tokio::signal::ctrl_c().await.is_err() {
        std::process::exit(1);
    }
    match signal(SignalKind::terminate()) {
        Ok(mut signal) => signal.recv().await,
        Err(_) => {
            std::process::exit(1);
        }
    };
}
