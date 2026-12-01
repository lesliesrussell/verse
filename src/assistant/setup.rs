//! Device-local CLI discovery and configuration, separate from manuscript exports.
use super::Provider;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub preferred: Provider,
    pub codex_path: Option<PathBuf>,
    pub claude_path: Option<PathBuf>,
}
impl Config {
    pub fn custom(&self, provider: Provider) -> Option<&Path> {
        match provider {
            Provider::Codex => self.codex_path.as_deref(),
            Provider::Claude => self.claude_path.as_deref(),
        }
    }
    pub fn set_custom(&mut self, provider: Provider, path: Option<PathBuf>) {
        match provider {
            Provider::Codex => self.codex_path = path,
            Provider::Claude => self.claude_path = path,
        }
    }
    pub fn load(path: &Path) -> Result<Self> {
        match std::fs::metadata(path) {
            Ok(metadata) => {
                ensure!(
                    metadata.len() <= 8192,
                    "Assistant settings file is too large"
                );
                let bytes = std::fs::read(path)?;
                serde_json::from_slice(&bytes).context("Assistant settings could not be read. Choose your program again to save fresh settings.")
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        let parent = path.parent().context("No assistant settings folder")?;
        std::fs::create_dir_all(parent)?;
        crate::library::atomic_write(path, &serde_json::to_vec_pretty(self)?)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Detection {
    Found { path: PathBuf, custom: bool },
    Missing(String),
}
impl Detection {
    pub fn path(&self) -> Option<&Path> {
        if let Self::Found { path, .. } = self {
            Some(path)
        } else {
            None
        }
    }
}
pub fn validate_program(path: &Path) -> Result<()> {
    ensure!(path.is_absolute(), "Choose an absolute program path");
    ensure!(path.is_file(), "The selected program was not found");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        ensure!(
            std::fs::metadata(path)?.permissions().mode() & 0o111 != 0,
            "The selected file is not executable. Choose the CLI program, not its settings file."
        );
    }
    Ok(())
}
fn candidates(provider: Provider) -> Vec<PathBuf> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let mut dirs = vec![
        home.join(".local/bin"),
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"),
        home.join(".npm-global/bin"),
        home.join(".volta/bin"),
        home.join("Library/pnpm"),
    ];
    if let Some(path) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path).filter(|p| p.is_absolute()));
    }
    dirs.into_iter()
        .map(|d| d.join(provider.binary()))
        .collect()
}
fn detect_in(
    provider: Provider,
    custom: Option<&Path>,
    candidates: impl IntoIterator<Item = PathBuf>,
) -> Detection {
    if let Some(path) = custom {
        return match validate_program(path) {
            Ok(()) => Detection::Found {
                path: path.into(),
                custom: true,
            },
            Err(e) => Detection::Missing(format!(
                "{}: {e}. Choose the program again or use automatic detection.",
                provider.label()
            )),
        };
    }
    candidates
        .into_iter()
        .find(|p| validate_program(p).is_ok())
        .map(|path| Detection::Found {
            path,
            custom: false,
        })
        .unwrap_or_else(|| {
            Detection::Missing(format!(
                "{} was not found. Install its CLI, or choose an existing program below.",
                provider.label()
            ))
        })
}
pub fn detect(provider: Provider, config: &Config) -> Detection {
    detect_in(provider, config.custom(provider), candidates(provider))
}
pub fn config_path() -> PathBuf {
    crate::library::library_path()
        .parent()
        .unwrap_or(Path::new("."))
        .join("assistant-settings.json")
}
pub struct Setup {
    pub config: Config,
    pub detected: [Detection; 2],
    pub checks: [Option<Result<(), String>>; 2],
    pub warning: Option<String>,
}
impl Default for Setup {
    fn default() -> Self {
        let (config, warning) = match Config::load(&config_path()) {
            Ok(c) => (c, None),
            Err(e) => (Config::default(), Some(e.to_string())),
        };
        let detected = [
            detect(Provider::Codex, &config),
            detect(Provider::Claude, &config),
        ];
        Self {
            config,
            detected,
            checks: [None, None],
            warning,
        }
    }
}
impl Setup {
    pub fn refresh(&mut self) {
        let detected = [
            detect(Provider::Codex, &self.config),
            detect(Provider::Claude, &self.config),
        ];
        for (i, found) in detected.iter().enumerate() {
            if self.detected[i] != *found {
                self.checks[i] = None;
            }
        }
        self.detected = detected;
    }
    pub fn save(&mut self) {
        self.warning =
            self.config.save(&config_path()).err().map(|e| {
                format!("Settings are active for this session but could not be saved: {e}")
            });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    fn program(path: &Path) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::write(path, "#!/bin/sh\nexit 0\n").unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    #[test]
    #[cfg(unix)]
    fn discovery_skips_nonexecutables_and_honors_custom_path_without_fallback() {
        let dir = tempfile::tempdir().unwrap();
        let text = dir.path().join("text");
        std::fs::write(&text, "settings").unwrap();
        let valid = dir.path().join("custom CLI");
        program(&valid);
        let found = detect_in(Provider::Codex, None, vec![text.clone(), valid.clone()]);
        assert_eq!(
            found,
            Detection::Found {
                path: valid.clone(),
                custom: false
            }
        );
        assert_eq!(
            detect_in(Provider::Codex, Some(&valid), vec![]),
            Detection::Found {
                path: valid,
                custom: true
            }
        );
        assert!(matches!(
            detect_in(Provider::Codex, Some(&text), vec![PathBuf::from("/bin/sh")]),
            Detection::Missing(_)
        ));
        assert!(validate_program(Path::new("relative/path")).is_err());
    }
    #[test]
    fn configuration_round_trips_without_touching_a_manuscript() {
        let dir = tempfile::tempdir().unwrap();
        let manuscript = dir.path().join("library.json");
        std::fs::write(&manuscript, "original").unwrap();
        let path = dir.path().join("assistant-settings.json");
        assert_eq!(Config::load(&path).unwrap(), Config::default());
        let config = Config {
            preferred: Provider::Claude,
            codex_path: Some(PathBuf::from("/Programs/Codex CLI")),
            claude_path: None,
        };
        config.save(&path).unwrap();
        assert_eq!(Config::load(&path).unwrap(), config);
        assert_eq!(std::fs::read_to_string(manuscript).unwrap(), "original");
        std::fs::write(&path, "invalid").unwrap();
        assert!(Config::load(&path).is_err());
    }
}
