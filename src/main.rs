mod chrome;
mod cli;
mod config;
mod host_manager;

use anyhow::Result;
use clap::Parser;

use chrome::ChromeExtensionGenerator;
use cli::{Cli, Commands};
use config::load_config;
use host_manager::HostManager;

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command.unwrap_or(Commands::Show) {
        Commands::ExtensionConfig { header_value } => {
            let config = load_config(cli.host, cli.proxy, cli.output)?;

            if config.hosts.is_empty() {
                return Err(anyhow::anyhow!(
                    "No hosts provided. Please specify hosts to generate extension config."
                ));
            }
            let generator = ChromeExtensionGenerator::new();
            generator.generate_config(&config.hosts, &header_value)?;
        }
        Commands::Enable => {
            let config = load_config(cli.host, cli.proxy, cli.output)?;
            let manager = HostManager::new(config);
            manager.enable()?;
        }
        Commands::Disable => {
            let config = load_config(cli.host, cli.proxy, cli.output)?;
            let manager = HostManager::new(config);
            manager.disable()?;
        }
        Commands::Show => {
            let config = load_config(cli.host, cli.proxy, cli.output)?;
            let manager = HostManager::new(config);
            manager.show()?;
        }
    }

    Ok(())
}
