use std::{env, fs, path::PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub base_url: String,
    pub token: String,
}

#[derive(Debug, Default, Deserialize)]
struct FileConfig {
    base_url: Option<String>,
    token: Option<String>,
}

impl Config {
    pub fn load() -> Result<Self> {
        let path = config_path()?;
        let file_config = if path.exists() {
            let raw = fs::read_to_string(&path)
                .with_context(|| format!("failed to read config file at {}", path.display()))?;
            toml::from_str::<FileConfig>(&raw).context("failed to parse config.toml")?
        } else {
            FileConfig::default()
        };

        let base_url = env::var("VIKUNJA_BASE_URL")
            .ok()
            .or(file_config.base_url)
            .context("missing Vikunja base URL; set VIKUNJA_BASE_URL or config.toml base_url")?;

        let token = env::var("VIKUNJA_TOKEN")
            .ok()
            .or(file_config.token)
            .context("missing Vikunja token; set VIKUNJA_TOKEN or config.toml token")?;

        Ok(Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            token,
        })
    }
}

pub fn config_path() -> Result<PathBuf> {
    let base = dirs::config_dir().context("could not resolve config directory")?;
    Ok(base.join("vikunja-cli").join("config.toml"))
}

pub fn init_config(base_url: Option<&str>, token: Option<&str>, force: bool) -> Result<PathBuf> {
    let path = config_path()?;
    let parent = path
        .parent()
        .context("config path did not contain a parent directory")?;

    fs::create_dir_all(parent)
        .with_context(|| format!("failed to create config directory at {}", parent.display()))?;

    if path.exists() && !force {
        anyhow::bail!(
            "config already exists at {}; rerun with --force to overwrite",
            path.display()
        );
    }

    let base_url = base_url
        .map(str::to_string)
        .or_else(|| env::var("VIKUNJA_BASE_URL").ok())
        .unwrap_or_else(|| "https://your-vikunja.example.com".to_string());

    let token = token
        .map(str::to_string)
        .or_else(|| env::var("VIKUNJA_TOKEN").ok())
        .unwrap_or_else(|| "your_api_token".to_string());

    let contents = format!("base_url = {:?}\ntoken = {:?}\n", base_url, token);

    fs::write(&path, contents)
        .with_context(|| format!("failed to write config file at {}", path.display()))?;

    Ok(path)
}
