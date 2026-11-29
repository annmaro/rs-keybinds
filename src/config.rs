use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

const DEFAULT_CONFIG_TOML: &str = include_str!("../default-config.toml");

#[derive(Debug, Clone, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub icon: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BindEntry {
    pub key: String,
    pub desc: String,
    pub cat: String,
    #[serde(default)]
    pub subcat: String,
}

impl BindEntry {
    pub fn matches(&self, category_id: &str, query_lower: &str) -> bool {
        if category_id != "All" && self.cat != category_id {
            return false;
        }
        if query_lower.is_empty() {
            return true;
        }
        self.key.to_lowercase().contains(query_lower)
            || self.desc.to_lowercase().contains(query_lower)
            || self.cat.to_lowercase().contains(query_lower)
            || self.subcat.to_lowercase().contains(query_lower)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub categories: Vec<Category>,
    #[serde(default)]
    pub binds: Vec<BindEntry>,
}

pub fn config_dir() -> Option<PathBuf> {
    std::env::var("XDG_CONFIG_HOME")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var("HOME").ok().map(|h| PathBuf::from(h).join(".config")))
        .map(|base| base.join("rs-keybinds"))
}

impl Config {
    pub fn load() -> Self {
        if let Some(dir) = config_dir() {
            let path = dir.join("config.toml");
            if path.is_file() {
                match fs::read_to_string(&path) {
                    Ok(content) => match toml::from_str::<Config>(&content) {
                        Ok(mut cfg) => {
                            cfg.normalize();
                            return cfg;
                        }
                        Err(err) => {
                            eprintln!(
                                "rs-keybinds: failed to parse {}: {err}; falling back to defaults",
                                path.display()
                            );
                        }
                    },
                    Err(err) => {
                        eprintln!(
                            "rs-keybinds: failed to read {}: {err}; falling back to defaults",
                            path.display()
                        );
                    }
                }
            }
        }

        let mut cfg: Config =
            toml::from_str(DEFAULT_CONFIG_TOML).expect("bundled default-config.toml must be valid");
        cfg.normalize();
        cfg
    }

    fn normalize(&mut self) {
        if self.categories.is_empty() {
            self.categories.push(Category {
                id: "All".to_string(),
                name: "All Binds".to_string(),
                icon: "󰄲".to_string(),
            });
            let mut seen = Vec::new();
            for bind in &self.binds {
                if !bind.cat.is_empty() && !seen.contains(&bind.cat) {
                    seen.push(bind.cat.clone());
                    self.categories.push(Category {
                        id: bind.cat.clone(),
                        name: bind.cat.clone(),
                        icon: String::new(),
                    });
                }
            }
        } else if !self.categories.iter().any(|c| c.id == "All") {
            self.categories.insert(
                0,
                Category {
                    id: "All".to_string(),
                    name: "All Binds".to_string(),
                    icon: "󰄲".to_string(),
                },
            );
        }
    }
}
