use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    about = "Run or generate OpenApi spec for the service",
    long_about = "Run or generate OpenApi spec for the service. If you want to run this without passing any arguments, please run this within the service's directory."
)]
pub struct ServiceCli {
    #[command(subcommand)]
    pub command: ServiceCommand,
}

#[derive(Clone, Subcommand, Debug)]
pub enum ServiceCommand {
    Serve {
        #[arg(
            short,
            long,
            help = "The path to the service's config file",
            default_value = "./config/config.yaml"
        )]
        config_file: String,

        #[arg(short, long, help = "The path to the service's secret file")]
        secret_file: Option<String>,
    },
    GenerateOpenapi {
        #[arg(
            help = "The output path to generate the service's OpenApi spec",
            default_value = "../frontend/docs/openapi.yaml"
        )]
        output: String,
    },
}
