use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::language::tr;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// The server of the owner's own page, empty when they only share with rooms.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub server: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub token: String,
    pub away_after_minutes: u64,
}

impl Config {
    pub fn load() -> Result<Self> {
        let path = path()?;
        let contents = fs::read_to_string(&path)
            .with_context(|| tr!("could not read {}, run `kairos init` first", "tidak bisa membaca {}, jalankan `kairos init` dulu"; path.display()))?;

        toml::from_str(&contents).with_context(|| tr!("{} is not valid", "{} tidak valid"; path.display()))
    }

    pub fn exists() -> Result<bool> {
        Ok(path()?.exists())
    }

    pub fn has_page(&self) -> bool {
        !self.server.is_empty()
    }

    pub fn create() -> Result<PathBuf> {
        Self {
            server: "http://127.0.0.1:8000".into(),
            token: random_token()?,
            away_after_minutes: 5,
        }
        .write_new()
    }

    pub fn create_without_page() -> Result<PathBuf> {
        Self {
            server: String::new(),
            token: String::new(),
            away_after_minutes: 5,
        }
        .write_new()
    }

    fn write_new(&self) -> Result<PathBuf> {
        let path = path()?;

        fs::create_dir_all(directory()?)?;
        private_file()
            .create_new(true)
            .open(&path)
            .with_context(|| tr!("could not create {}", "tidak bisa membuat {}"; path.display()))?
            .write_all(toml::to_string(self)?.as_bytes())?;

        Ok(path)
    }
}

pub fn directory() -> Result<PathBuf> {
    let base = if cfg!(windows) {
        env::var_os("APPDATA").map(PathBuf::from)
    } else {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
    };

    Ok(base
        .with_context(|| {
            tr!(
                "the configuration folder was not found",
                "folder konfigurasi tidak ditemukan"
            )
        })?
        .join("kairos"))
}

/// Options for a file only its owner can read.
pub fn private_file() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.write(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);

    options
}

pub fn write_private(path: &Path, contents: &[u8]) -> Result<()> {
    private_file()
        .create(true)
        .truncate(true)
        .open(path)
        .and_then(|mut file| file.write_all(contents))
        .with_context(|| tr!("could not write {}", "tidak bisa menulis {}"; path.display()))
}

fn path() -> Result<PathBuf> {
    Ok(directory()?.join("config.toml"))
}

pub fn random_token() -> Result<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)
        .with_context(|| tr!("could not create a random token", "tidak bisa membuat token acak"))?;

    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}
