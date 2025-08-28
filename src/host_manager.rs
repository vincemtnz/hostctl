use crate::config::Config;
use anyhow::{Context, Result};
use dns_lookup::lookup_host;
use regex::Regex;
use std::fs;
use std::net::IpAddr;

pub struct HostManager {
    config: Config,
}

impl HostManager {
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    pub fn enable(&self) -> Result<()> {
        let proxy_ip = self.resolve_proxy_address()?;
        self.update_hosts_file(&proxy_ip)?;
        println!("Enabled proxy routing to {}", proxy_ip);
        Ok(())
    }

    pub fn disable(&self) -> Result<()> {
        self.remove_proxy_entries()?;
        println!("Disabled proxy routing");
        Ok(())
    }

    pub fn show(&self) -> Result<()> {
        let hosts_content =
            fs::read_to_string(&self.config.output).context("Failed to read hosts file")?;

        let mut found_entries = Vec::new();

        for domain in &self.config.hosts {
            if let Some(ip) = self.find_host_entry(&hosts_content, domain) {
                found_entries.push((domain, ip));
            }
        }

        if found_entries.is_empty() {
            println!("Proxy routing is disabled");
        } else {
            println!("Proxy routing is enabled:");
            for (domain, ip) in found_entries {
                println!("  {} -> {}", domain, ip);
            }
        }

        Ok(())
    }

    fn resolve_proxy_address(&self) -> Result<IpAddr> {
        let ips = lookup_host(&self.config.proxy_address)
            .with_context(|| format!("Failed to resolve {}", self.config.proxy_address))?;

        let ips: Vec<IpAddr> = ips.collect();
        ips.iter()
            .find(|ip| ip.is_ipv4())
            .copied()
            .or_else(|| ips.first().copied())
            .ok_or_else(|| {
                anyhow::anyhow!("No IP addresses found for {}", self.config.proxy_address)
            })
    }

    fn update_hosts_file(&self, proxy_ip: &IpAddr) -> Result<()> {
        let content = fs::read_to_string(&self.config.output).context("Failed to read hosts file")?;

        let mut updated_content = content;

        for domain in &self.config.hosts {
            updated_content = self.remove_existing_entry(&updated_content, domain);
            updated_content.push_str(&format!("{}\t{}\n", proxy_ip, domain));
        }

        fs::write(&self.config.output, updated_content).context("Failed to write to hosts file")?;

        Ok(())
    }

    fn remove_proxy_entries(&self) -> Result<()> {
        let content = fs::read_to_string(&self.config.output).context("Failed to read hosts file")?;

        let mut updated_content = content;

        for domain in &self.config.hosts {
            updated_content = self.remove_existing_entry(&updated_content, domain);
        }

        fs::write(&self.config.output, updated_content).context("Failed to write to hosts file")?;

        Ok(())
    }

    fn remove_existing_entry(&self, content: &str, domain: &str) -> String {
        let pattern = format!(r"(?m)^.*\t{}\s*$\n?", regex::escape(domain));
        let re = Regex::new(&pattern).unwrap();
        re.replace_all(content, "").to_string()
    }

    fn find_host_entry(&self, content: &str, domain: &str) -> Option<String> {
        let pattern = format!(r"(?m)^(\S+)\s+{}\s*$", regex::escape(domain));
        let re = Regex::new(&pattern).ok()?;

        re.captures(content)
            .and_then(|caps| caps.get(1))
            .map(|m| m.as_str().to_string())
    }
}
