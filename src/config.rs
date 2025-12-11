use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Directories to monitor
    pub watched_directories: Vec<PathBuf>,
    /// File extensions to index (e.g., ["txt", "pdf", "docx"])
    pub file_extensions: Vec<String>,
    /// Path to store the index
    pub index_path: PathBuf,
    /// API server port
    pub api_port: u16,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            watched_directories: vec![
                dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")),
            ],
            file_extensions: vec![
                "txt".to_string(),
                "md".to_string(),
                "pdf".to_string(),
                "docx".to_string(),
                "doc".to_string(),
            ],
            index_path: PathBuf::from("index_data"),
            api_port: 8080,
        }
    }
}

impl Config {
    const CONFIG_FILE: &'static str = "config.json";

    /// Load configuration from file or create default
    pub fn load() -> Result<Self> {
        let config_path = PathBuf::from(Self::CONFIG_FILE);
        
        if config_path.exists() {
            let contents = fs::read_to_string(&config_path)?;
            let config: Config = serde_json::from_str(&contents)?;
            Ok(config)
        } else {
            let config = Self::default();
            config.save()?;
            Ok(config)
        }
    }

    /// Save configuration to file
    pub fn save(&self) -> Result<()> {
        let config_path = PathBuf::from(Self::CONFIG_FILE);
        let contents = serde_json::to_string_pretty(self)?;
        fs::write(&config_path, contents)?;
        Ok(())
    }

    /// Check if a file should be indexed based on extension
    pub fn should_index(&self, path: &PathBuf) -> bool {
        if let Some(extension) = path.extension() {
            if let Some(ext_str) = extension.to_str() {
                return self.file_extensions.iter()
                    .any(|e| e.eq_ignore_ascii_case(ext_str));
            }
        }
        false
    }
}

mod dirs {
    use std::path::PathBuf;
    use std::env;

    pub fn home_dir() -> Option<PathBuf> {
        env::var_os("HOME")
            .or_else(|| env::var_os("USERPROFILE"))
            .map(PathBuf::from)
    }
}
