use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use dns_lookup::lookup_host;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::fs;
use std::net::IpAddr;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "hostctl")]
#[command(about = "A CLI tool for managing proxy entries in host files")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    Enable,
    Disable,
    Show,
}

#[derive(Deserialize, Serialize)]
struct Config {
    hosts: Vec<String>,
    #[serde(rename = "proxy-address")]
    proxy_address: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            hosts: vec!["a.klaviyo.com".to_string(), "www.klaviyo.com".to_string()],
            proxy_address: "webserver-test-routing-proxy-830865956.us-east-1.elb.amazonaws.com"
                .to_string(),
        }
    }
}

fn get_config_path() -> Result<PathBuf> {
    let home = std::env::var("HOME").context("HOME environment variable not set")?;
    Ok(PathBuf::from(home).join(".config/hostctl/config.toml"))
}

fn load_config() -> Result<Config> {
    let config_path = get_config_path()?;

    if !config_path.exists() {
        fs::create_dir_all(config_path.parent().unwrap())?;
        let default_config = Config::default();
        let toml_content = toml::to_string_pretty(&default_config)?;
        fs::write(&config_path, toml_content)?;
        println!("Created default config at: {}", config_path.display());
        return Ok(default_config);
    }

    let content = fs::read_to_string(&config_path)
        .with_context(|| format!("Failed to read config file: {}", config_path.display()))?;

    toml::from_str(&content)
        .with_context(|| format!("Failed to parse config file: {}", config_path.display()))
}

fn resolve_proxy_ip(proxy_address: &str) -> Result<IpAddr> {
    let ips = lookup_host(proxy_address)
        .with_context(|| format!("Failed to resolve proxy address: {}", proxy_address))?;

    ips.into_iter()
        .find(|ip| ip.is_ipv4())
        .ok_or_else(|| anyhow::anyhow!("No IPv4 address found for proxy: {}", proxy_address))
}

fn read_hosts_file() -> Result<String> {
    let hosts_path = PathBuf::from("/etc/hosts");
    fs::read_to_string(&hosts_path)
        .with_context(|| format!("Failed to read hosts file: {}", hosts_path.display()))
}

fn write_hosts_file(content: &str) -> Result<()> {
    let hosts_path = PathBuf::from("/etc/hosts");
    fs::write(&hosts_path, content)
        .with_context(|| format!("Failed to write hosts file: {}", hosts_path.display()))
}

fn enable_proxy(config: &Config) -> Result<()> {
    let proxy_ip = resolve_proxy_ip(&config.proxy_address)?;
    let content = read_hosts_file()?;

    let mut lines: Vec<String> = content.lines().map(String::from).collect();

    for domain in &config.hosts {
        let domain_regex = Regex::new(&format!(r"^.*\s+{}\s*$", regex::escape(domain)))?;
        lines.retain(|line| !domain_regex.is_match(line));
        lines.push(format!("{}\t{}", proxy_ip, domain));
    }

    write_hosts_file(&(lines.join("\n") + "\n"))?;

    println!("Proxy enabled:");
    for domain in &config.hosts {
        println!("  {} -> {}", domain, proxy_ip);
    }

    Ok(())
}

fn disable_proxy(config: &Config) -> Result<()> {
    let content = read_hosts_file()?;
    let mut lines: Vec<String> = content.lines().map(String::from).collect();

    for domain in &config.hosts {
        let domain_regex = Regex::new(&format!(r"^.*\s+{}\s*$", regex::escape(domain)))?;
        lines.retain(|line| !domain_regex.is_match(line));
    }

    write_hosts_file(&(lines.join("\n") + "\n"))?;

    println!("Proxy disabled - removed entries for:");
    for domain in &config.hosts {
        println!("  {}", domain);
    }

    Ok(())
}

fn show_status(config: &Config) -> Result<()> {
    let content = read_hosts_file()?;
    let mut found_entries = Vec::new();

    for domain in &config.hosts {
        let domain_regex = Regex::new(&format!(r"^([^\s#]+)\s+{}\s*$", regex::escape(domain)))?;

        for line in content.lines() {
            if let Some(captures) = domain_regex.captures(line.trim()) {
                let ip = captures.get(1).unwrap().as_str();
                found_entries.push((domain.clone(), ip.to_string()));
                break;
            }
        }
    }

    if found_entries.is_empty() {
        println!("Proxy is not enabled");
    } else {
        println!("Current proxy entries:");
        for (domain, ip) in found_entries {
            println!("  {} -> {}", domain, ip);
        }
    }

    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let config = load_config()?;

    match cli.command.unwrap_or(Commands::Show) {
        Commands::Enable => enable_proxy(&config)?,
        Commands::Disable => disable_proxy(&config)?,
        Commands::Show => show_status(&config)?,
    }

    Ok(())
}
