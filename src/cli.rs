use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "hostctl")]
#[command(about = "A CLI tool for managing proxy entries in host files")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// Host domains to manage (can be used multiple times)
    #[arg(long, action = clap::ArgAction::Append)]
    pub host: Vec<String>,

    /// Proxy address to use
    #[arg(long)]
    pub proxy: Option<String>,

    /// Output hosts file path (defaults to /etc/hosts)
    #[arg(long)]
    pub output: Option<String>,
}

#[derive(Subcommand)]
pub enum Commands {
    Enable,
    Disable,
    Show,
    #[command(name = "update-chrome-extension")]
    UpdateChromeExtension {
        /// Header field value to set in Chrome extension
        #[arg(long, required = true)]
        host_id: String,
    },
}
