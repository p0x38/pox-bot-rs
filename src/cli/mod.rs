use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing::info;

use crate::bot;
use crate::config::ConfigLoader;

#[derive(Debug, Parser)]
#[command(name = env!("CARGO_PKG_NAME"), version, about)]
pub(crate) struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Start the Discord bot.
    Bot,
    /// Inspect application configuration.
    Config {
        #[command(subcommand)]
        command: ConfigCommands,
    },
}

#[derive(Debug, Subcommand)]
enum ConfigCommands {
    /// Validate the required environment configuration.
    Check,
}

pub(crate) async fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Commands::Bot => {
            let config = ConfigLoader::new().load()?;

            crate::init_tracing(&config.log_level)?;

            bot::run(config).await
        }
        Commands::Config {
            command: ConfigCommands::Check,
        } => {
            let config = ConfigLoader::new().load()?;

            crate::init_tracing(&config.log_level)?;

            info!("Configuration is valid.");

            Ok(())
        }
    }
}
