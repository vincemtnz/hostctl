mod chrome;
mod cli;
mod config;
mod host_manager;

use anyhow::Result;
use clap::Parser;

use chrome::ChromeExtensionManager;
use cli::{Cli, Commands};
use config::load_config;
use host_manager::HostManager;

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command.unwrap_or(Commands::Show) {
        Commands::UpdateChromeExtension { host_id } => {
            let chrome_manager = ChromeExtensionManager::new()?;

            // If hosts are provided via CLI, use them for default config creation
            if !cli.host.is_empty() {
                chrome_manager.update_header_value_with_hosts(&host_id, &cli.host)?;
            } else {
                chrome_manager.update_header_value(&host_id)?;
            }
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
