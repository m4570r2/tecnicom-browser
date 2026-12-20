use serde::{Deserialize, Serialize};
use std::{fs, path::Path};
pub const HOME_DEFAULT: &str = "https://www.google.com/";

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub home: String,
    pub new_tab_home: bool,
    pub enabled: bool,
    pub ads: bool,
    pub trackers: bool,
    pub annoyances: bool,
    pub cosmetic: bool,
    pub popups: bool,
    pub notifications: bool,
    pub allowlist: String,
    pub custom_domains: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self { home: HOME_DEFAULT.into(), new_tab_home: true, enabled: true, ads: true,
            trackers: true, annoyances: true, cosmetic: true, popups: true,
            notifications: true, allowlist: String::new(), custom_domains: String::new() }
    }
}
pub fn load(path: &Path, old_domains: &Path) -> Settings {
    if let Ok(raw) = fs::read_to_string(path) {
        if let Ok(mut settings) = serde_json::from_str::<Settings>(&raw) {
            if !valid_url(&settings.home) { settings.home = HOME_DEFAULT.into(); }
            return settings;
        }
    }
    let mut settings = Settings::default();
    settings.custom_domains = fs::read_to_string(old_domains).unwrap_or_default();
    settings
}
pub fn valid_url(value: &str) -> bool {
    url::Url::parse(value).map(|u| matches!(u.scheme(), "http" | "https") && u.host_str().is_some()).unwrap_or(false)
}
pub fn validate(settings: &Settings) -> Result<(), String> {
    if !valid_url(&settings.home) { return Err("Introduce una dirección HTTP o HTTPS válida para Inicio.".into()); }
    if settings.allowlist.len() > 100_000 || settings.custom_domains.len() > 100_000 { return Err("La lista personalizada es demasiado extensa.".into()); }
    Ok(())
}
pub fn save(path: &Path, settings: &Settings) -> Result<(), String> {
    validate(settings)?;
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    // Preserve a recovery copy of the last readable configuration.
    if path.is_file() { let _ = fs::copy(path, path.with_extension("json.bak")); }
    fs::write(path, json).map_err(|e| e.to_string())
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn reject_unsafe_home() {
        let mut s = Settings::default();
        assert!(validate(&s).is_ok());
        s.home = "javascript:alert(1)".into();
        assert!(validate(&s).is_err());
    }
}
