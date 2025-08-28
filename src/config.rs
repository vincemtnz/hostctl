//! Configuration management for hostctl
//!
//! Provides configuration loading with multiple sources and priority:
//! 1. Command-line arguments (highest priority)
//! 2. Environment variables
//! 3. TOML config file (lowest priority)
//!
//! Each configuration value (hosts and proxy address) can be overridden independently.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Deserialize, Serialize)]
pub struct Config {
    /// List of host domains to manage in /etc/hosts
    pub hosts: Vec<String>,
    /// Proxy server address to resolve and route domains to
    #[serde(rename = "proxy-address")]
    pub proxy_address: String,
    /// Path to hosts file (defaults to /etc/hosts)
    #[serde(default = "default_output")]
    pub output: String,
}

fn default_output() -> String {
    "/etc/hosts".to_string()
}

fn get_config_path() -> Result<PathBuf> {
    let home = std::env::var("HOME").context("HOME environment variable not set")?;
    Ok(PathBuf::from(home).join(".config/hostctl/config.toml"))
}

pub fn load_config(cli_hosts: Vec<String>, cli_proxy: Option<String>, cli_output: Option<String>) -> Result<Config> {
    // Load hosts with priority: CLI -> env -> config file
    let hosts = if !cli_hosts.is_empty() {
        cli_hosts
    } else if let Some(env_hosts) = std::env::var("HOSTCTL_HOSTS").ok() {
        env_hosts.split(',').map(|s| s.trim().to_string()).collect()
    } else {
        load_config_file().unwrap().hosts
    };

    // Load proxy with priority: CLI -> env -> config file
    let proxy_address = if let Some(proxy) = cli_proxy {
        proxy
    } else if let Some(env_proxy) = std::env::var("HOSTCTL_PROXY").ok() {
        env_proxy
    } else {
        load_config_file().unwrap().proxy_address
    };

    // Load output with priority: CLI -> env -> config file -> default
    let output = if let Some(output) = cli_output {
        output
    } else if let Some(env_output) = std::env::var("HOSTCTL_OUTPUT").ok() {
        env_output
    } else if let Ok(config) = load_config_file() {
        config.output
    } else {
        "/etc/hosts".to_string()
    };

    Ok(Config {
        hosts,
        proxy_address,
        output,
    })
}

/// Loads and parses the TOML configuration file
///
/// # Panics
/// Panics if the config file doesn't exist and no other configuration sources are available.
fn load_config_file() -> Result<Config> {
    let config_path = get_config_path()?;

    if !config_path.exists() {
        panic!("No configuration found. Provide via CLI args (--host, --proxy), environment variables (HOSTCTL_HOSTS, HOSTCTL_PROXY), or config file at: {}", config_path.display());
    }

    let content = fs::read_to_string(&config_path)
        .with_context(|| format!("Failed to read config file: {}", config_path.display()))?;

    toml::from_str(&content)
        .with_context(|| format!("Failed to parse config file: {}", config_path.display()))
}
