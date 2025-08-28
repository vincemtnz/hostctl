//! Chrome extension configuration generation for Simple Modify Headers
//!
//! Provides functionality to generate configuration JSON that can be
//! manually imported into the Simple Modify Headers extension.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// Header configuration for Simple Modify Headers extension
#[derive(Serialize, Deserialize, Debug)]
pub struct HeaderConfig {
    pub url_contains: String,
    pub action: String,
    pub header_name: String,
    pub header_value: String,
    pub comment: String,
    pub apply_on: String,
    pub status: String,
}

/// Full configuration structure for Simple Modify Headers extension
#[derive(Serialize, Deserialize, Debug)]
pub struct ExtensionConfig {
    pub format_version: String,
    pub target_page: String,
    pub headers: Vec<HeaderConfig>,
    pub debug_mode: bool,
    pub show_comments: bool,
    pub use_url_contains: bool,
}

/// Chrome extension configuration generator
pub struct ChromeExtensionGenerator;

impl ChromeExtensionGenerator {
    /// Creates a new Chrome extension configuration generator
    pub fn new() -> Self {
        Self
    }

    /// Generates a Chrome extension configuration JSON for the given hosts and header value
    pub fn generate_config(&self, hosts: &[String], header_value: &str) -> Result<()> {
        let config = self.create_config(hosts, header_value);

        let json = serde_json::to_string_pretty(&config)
            .context("Failed to serialize Chrome extension config to JSON")?;

        println!("{}", json);
        println!();
        println!("Copy the above JSON and import it into Simple Modify Headers extension.");

        Ok(())
    }

    /// Creates a configuration with the given hosts and header value
    fn create_config(&self, hosts: &[String], header_value: &str) -> ExtensionConfig {
        let target_page = if hosts.is_empty() {
            "https://*.klaviyo.com/*;https://klaviyo.com/*".to_string()
        } else {
            self.generate_target_page(hosts)
        };

        ExtensionConfig {
            format_version: "1.2".to_string(),
            target_page,
            headers: vec![HeaderConfig {
                url_contains: "".to_string(),
                action: "add".to_string(),
                header_name: "x-webserver-test-id".to_string(),
                header_value: header_value.to_string(),
                comment: "Created by hostctl".to_string(),
                apply_on: "req".to_string(),
                status: "on".to_string(),
            }],
            debug_mode: false,
            show_comments: true,
            use_url_contains: false,
        }
    }

    /// Generates target_page string from hosts list
    /// Format: "https://{host}/*" joined by semicolons
    fn generate_target_page(&self, hosts: &[String]) -> String {
        hosts
            .iter()
            .map(|host| format!("https://{}/*", host))
            .collect::<Vec<_>>()
            .join(";")
    }
}
