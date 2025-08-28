mod cli;
mod config;
mod host_manager;

use anyhow::Result;
use clap::Parser;

use cli::{Cli, Commands};
use config::load_config;
use host_manager::HostManager;

fn main() -> Result<()> {
    let cli = Cli::parse();
    let config = load_config(cli.host, cli.proxy, cli.output)?;
    let manager = HostManager::new(config);

    match cli.command.unwrap_or(Commands::Show) {
        Commands::Enable => manager.enable()?,
        Commands::Disable => manager.disable()?,
        Commands::Show => manager.show()?,
    }

    Ok(())
}
