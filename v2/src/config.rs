// SPDX-License-Identifier: GPL-3.0-or-later
//
// TrelloFS - A FUSE filesystem for Trello
// Copyright (C) 2026 Joao Eduardo Luis <joao@abysmo.tech>
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Configuration module for `TrelloFS`
//!
//! Handles loading and parsing YAML configuration files.

use anyhow::{Context, Result};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use std::path::Path;

/// Main configuration structure for `TrelloFS`
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Config {
    /// Configuration version
    #[serde(default = "Config::default_version")]
    pub version: u32,

    /// Authentication configuration
    pub auth: AuthConfig,

    /// Cache configuration
    #[serde(default)]
    pub cache: CacheConfig,

    /// Filesystem configuration
    #[serde(default)]
    pub filesystem: FilesystemConfig,
}

impl Config {
    fn default_version() -> u32 {
        2
    }
}

/// Authentication configuration for Trello API
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AuthConfig {
    ///Trello's application API key
    pub api_key: SecretString,

    /// Trello API token
    pub token: SecretString,
}

/// Cache configuration
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct CacheConfig {
    /// Time-to-live for cached items in seconds
    #[serde(default = "CacheConfig::default_cache_ttl")]
    pub ttl_seconds: u64,

    /// Maximum number of items in the cache
    #[serde(default = "CacheConfig::default_cache_max_items")]
    pub max_items: u64,
}

impl CacheConfig {
    fn default_cache_ttl() -> u64 {
        300 // 5 minutes
    }

    fn default_cache_max_items() -> u64 {
        10000
    }
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            ttl_seconds: CacheConfig::default_cache_ttl(),
            max_items: CacheConfig::default_cache_max_items(),
        }
    }
}

/// Filesystem-related configuration
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct FilesystemConfig {
    /// Show hidden metadata files (e.g., .metadata)
    #[serde(default = "FilesystemConfig::default_show_metadata")]
    pub show_metadata_files: bool,

    /// File extension for card description files
    #[serde(default = "FilesystemConfig::default_description_extension")]
    pub description_extension: String,

    /// Whether to allow write operations
    #[serde(default = "FilesystemConfig::default_read_only")]
    pub read_only: bool,
}

impl FilesystemConfig {
    fn default_show_metadata() -> bool {
        true
    }

    fn default_description_extension() -> String {
        "md".to_string()
    }

    fn default_read_only() -> bool {
        true
    }
}

impl Default for FilesystemConfig {
    fn default() -> Self {
        Self {
            show_metadata_files: FilesystemConfig::default_show_metadata(),
            description_extension: FilesystemConfig::default_description_extension(),
            read_only: FilesystemConfig::default_read_only(),
        }
    }
}

impl Config {
    /// load configuration from a YAML file.
    pub fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read config file: {}", path.display()))?;

        let config: Config = serde_yaml::from_str(&content)
            .with_context(|| format!("failed to parse config file: {}", path.display()))?;

        config.validate()?;

        Ok(config)
    }

    /// validate the configuration.
    fn validate(&self) -> Result<()> {
        if self.auth.api_key.expose_secret().is_empty() {
            anyhow::bail!("auth.api-key is required");
        }

        if self.auth.token.expose_secret().is_empty() {
            anyhow::bail!("auth.token is required");
        }

        Ok(())
    }

    /// create a sample configuration, used mainly for testing.
    pub fn sample() -> Self {
        Self {
            version: 2,
            auth: AuthConfig {
                api_key: SecretString::from("your_api_key_here"),
                token: SecretString::from("your_token_here"),
            },
            cache: CacheConfig::default(),
            filesystem: FilesystemConfig::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_parse_minimal_config() {
        let yaml = r#"
auth:
  api-key: "test_api_key"
  token: "test_token"
"#;
        let config: Config = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(config.auth.api_key.expose_secret(), "test_api_key");
        assert_eq!(config.auth.token.expose_secret(), "test_token");
        assert_eq!(config.version, 2); // default
    }

    #[test]
    fn test_parse_full_config() {
        let yaml = r#"
version: 2
auth:
  api-key: "api_key"
  token: "test_token"
cache:
  ttl-seconds: 600
  max-items: 5000
filesystem:
  show-metadata-files: false
  description-extension: "txt"
  read-only: true
"#;
        let config: Config = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(config.version, 2);
        assert_eq!(config.auth.api_key.expose_secret(), "api_key");
        assert_eq!(config.auth.token.expose_secret(), "test_token");
        assert_eq!(config.cache.ttl_seconds, 600);
        assert_eq!(config.cache.max_items, 5000);
        assert!(!config.filesystem.show_metadata_files);
        assert_eq!(config.filesystem.description_extension, "txt");
        assert!(config.filesystem.read_only);
    }

    #[test]
    fn test_load_from_file() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, "auth:").unwrap();
        writeln!(file, "  api-key: file_test_api_key").unwrap();
        writeln!(file, "  token: file_test_token").unwrap();

        let config = Config::load(file.path()).unwrap();
        assert_eq!(config.auth.api_key.expose_secret(), "file_test_api_key");
        assert_eq!(config.auth.token.expose_secret(), "file_test_token");
    }

    #[test]
    fn test_validation_fails_without_token() {
        let yaml = r#"
auth:
  api-key: "test_key"
  token: ""
"#;
        let config: Config = serde_yaml::from_str(yaml).unwrap();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_validation_fails_without_api_key() {
        let yaml = r#"
auth:
  api-key: ""
  token: "test_token"
"#;
        let config: Config = serde_yaml::from_str(yaml).unwrap();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_validation_fails_without_auth_keys() {
        let yaml = r#"
auth:
  api-key: ""
  token: ""
"#;
        let config: Config = serde_yaml::from_str(yaml).unwrap();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_sample_config() {
        let sample = Config::sample();
        assert_eq!(sample.auth.api_key.expose_secret(), "your_api_key_here");
        assert_eq!(sample.auth.token.expose_secret(), "your_token_here");
        assert_eq!(sample.version, 2);
    }
}
