//! Chrome extension integration for Simple Modify Headers
//! 
//! Provides functionality to read and update the Chrome extension's storage
//! to synchronize header values with hostctl proxy configuration.

use anyhow::{Context, Result};
use rusty_leveldb::{DB, Options};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Simple Modify Headers extension ID
const EXTENSION_ID: &str = "gjgiipmpldkpbdfjkgofildhapegmmic";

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

/// Chrome extension manager for Simple Modify Headers
pub struct ChromeExtensionManager {
    storage_path: PathBuf,
}

impl ChromeExtensionManager {
    /// Creates a new Chrome extension manager
    pub fn new() -> Result<Self> {
        let home = std::env::var("HOME").context("HOME environment variable not set")?;
        let storage_path = PathBuf::from(home)
            .join("Library/Application Support/Google/Chrome/Default")
            .join("Local Extension Settings")
            .join(EXTENSION_ID);

        Ok(Self { storage_path })
    }

    /// Updates the header field value in the Chrome extension
    /// 
    /// Finds the first header with name "x-webserver-test-id" and updates its value.
    /// If no configuration exists, creates a default one using provided hosts.
    pub fn update_header_value(&self, new_value: &str) -> Result<()> {
        let mut config = self.read_config_or_default(&[])?;
        
        // Find and update the x-webserver-test-id header
        let mut updated = false;
        for header in &mut config.headers {
            if header.header_name == "x-webserver-test-id" {
                header.header_value = new_value.to_string();
                updated = true;
                break;
            }
        }

        if !updated {
            return Err(anyhow::anyhow!(
                "No x-webserver-test-id header found in Chrome extension configuration"
            ));
        }

        self.write_config(&config)?;
        println!("Updated Chrome extension header x-webserver-test-id to: {}", new_value);
        
        Ok(())
    }

    /// Updates the header field value with host configuration for default creation
    /// 
    /// If no configuration exists, creates a default one using the provided hosts.
    pub fn update_header_value_with_hosts(&self, new_value: &str, hosts: &[String]) -> Result<()> {
        let mut config = self.read_config_or_default(hosts)?;
        
        // Find and update the x-webserver-test-id header
        let mut updated = false;
        for header in &mut config.headers {
            if header.header_name == "x-webserver-test-id" {
                header.header_value = new_value.to_string();
                updated = true;
                break;
            }
        }

        if !updated {
            return Err(anyhow::anyhow!(
                "No x-webserver-test-id header found in Chrome extension configuration"
            ));
        }

        self.write_config(&config)?;
        println!("Updated Chrome extension header x-webserver-test-id to: {}", new_value);
        
        Ok(())
    }

    /// Reads the current configuration from Chrome extension storage
    fn read_config(&self) -> Result<ExtensionConfig> {
        let mut options = Options::default();
        options.create_if_missing = false;
        
        let mut db = DB::open(&self.storage_path, options)
            .context("Failed to open Chrome extension LevelDB database")?;

        let config_data = db
            .get(b"config")
            .context("Failed to read config from Chrome extension storage")?;

        if config_data.is_empty() {
            return Err(anyhow::anyhow!("No config found in Chrome extension storage"));
        }

        let config_str = String::from_utf8(config_data.to_vec())
            .context("Invalid UTF-8 in Chrome extension config")?;

        serde_json::from_str(&config_str)
            .context("Failed to parse Chrome extension config JSON")
    }

    /// Reads configuration or creates default if missing/empty
    fn read_config_or_default(&self, hosts: &[String]) -> Result<ExtensionConfig> {
        match self.read_config() {
            Ok(config) => {
                // Check if config is empty (no headers)
                if config.headers.is_empty() {
                    println!("Chrome extension config exists but is empty, creating default configuration");
                    let default_config = self.create_default_config(hosts);
                    self.write_config(&default_config)?;
                    Ok(default_config)
                } else {
                    Ok(config)
                }
            }
            Err(e) => {
                // Config doesn't exist, create default
                println!("No Chrome extension config found ({}), creating default configuration", e);
                
                // Ensure the directory exists
                if !self.storage_path.exists() {
                    return Err(anyhow::anyhow!(
                        "Chrome extension storage directory does not exist: {}. \
                        Make sure the Simple Modify Headers extension is installed and has been opened at least once.",
                        self.storage_path.display()
                    ));
                }
                
                let default_config = self.create_default_config(hosts);
                self.write_config(&default_config)?;
                Ok(default_config)
            }
        }
    }

    /// Creates a default configuration with the given hosts
    fn create_default_config(&self, hosts: &[String]) -> ExtensionConfig {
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
                header_value: "default-instance".to_string(),
                comment: "Klaviyo Webserver Test Instance".to_string(),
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

    /// Writes the configuration to Chrome extension storage
    fn write_config(&self, config: &ExtensionConfig) -> Result<()> {
        let mut options = Options::default();
        options.create_if_missing = false;
        
        let mut db = DB::open(&self.storage_path, options)
            .context("Failed to open Chrome extension LevelDB database")?;

        let config_json = serde_json::to_string(config)
            .context("Failed to serialize Chrome extension config")?;

        db.put(b"config", config_json.as_bytes())
            .context("Failed to write config to Chrome extension storage")?;

        Ok(())
    }
}