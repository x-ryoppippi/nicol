use serde::Deserialize;
use std::path::{Path, PathBuf};

pub const APP_BUNDLE_ID: &str = "com.ryoppippi.linkmux";

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    #[serde(default = "default_browser_id", alias = "default_browser")]
    pub default_browser: String,

    #[serde(default = "default_picker_modifier", alias = "picker_modifier")]
    pub picker_modifier: ModifierKey,

    /// Seconds to stay alive after handling the last URL before exiting.
    /// Set to 0 to stay resident indefinitely.
    #[serde(default = "default_idle_exit_seconds", alias = "idle_exit_seconds")]
    pub idle_exit_seconds: u64,

    /// Strip common tracking query parameters (utm_*, fbclid, gclid, etc.).
    #[serde(default = "default_true", alias = "strip_tracking_params")]
    pub strip_tracking_params: bool,

    /// Browsers shown in the picker menu. If empty, installed HTTP handlers are auto-discovered.
    #[serde(default)]
    pub browsers: Vec<BrowserEntry>,

    /// Routing rules evaluated in order; first match wins.
    #[serde(default)]
    pub rules: Vec<Rule>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserEntry {
    pub name: String,
    /// Bundle ID (e.g. "com.apple.Safari") or absolute path to .app bundle.
    #[serde(alias = "bundle_id")]
    pub bundle_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rule {
    /// Target browser bundle ID, .app path, or "picker" to show the picker menu.
    pub browser: String,

    /// Single host glob pattern (e.g. "github.com", "*.figma.com").
    pub host: Option<String>,

    /// Multiple host glob patterns (matches if any matches).
    #[serde(default)]
    pub hosts: Vec<String>,

    /// Path prefix or glob pattern (e.g. "/org/*" or "/docs").
    pub path: Option<String>,

    /// Regex matched against the full URL string.
    #[serde(alias = "url_regex")]
    pub url_regex: Option<String>,

    /// Source application bundle ID or glob pattern (e.g. "com.tinyspeck.slackmacgap").
    #[serde(alias = "source_app")]
    pub source_app: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModifierKey {
    Option,
    Command,
    Shift,
    Control,
    None,
}

fn default_browser_id() -> String {
    "com.apple.Safari".to_string()
}

fn default_picker_modifier() -> ModifierKey {
    ModifierKey::Option
}

fn default_idle_exit_seconds() -> u64 {
    3
}

fn default_true() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        Self {
            default_browser: default_browser_id(),
            picker_modifier: default_picker_modifier(),
            idle_exit_seconds: default_idle_exit_seconds(),
            strip_tracking_params: true,
            browsers: Vec::new(),
            rules: Vec::new(),
        }
    }
}

pub fn config_path() -> PathBuf {
    if let Ok(custom) = std::env::var("LINKMUX_CONFIG") {
        return PathBuf::from(custom);
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        return PathBuf::from(xdg).join("linkmux").join("config.pkl");
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
        .join(".config")
        .join("linkmux")
        .join("config.pkl")
}

pub fn load_config() -> Result<Config, String> {
    let path = config_path();
    load_config_from(&path)
}

pub fn load_config_from(path: &Path) -> Result<Config, String> {
    if !path.exists() {
        return Ok(Config::default());
    }
    let json = pklr::eval_to_json(path)
        .map_err(|e| format!("Failed to evaluate Pkl config {}: {e}", path.display()))?;
    serde_json::from_value(json).map_err(|e| format!("Failed to decode config {}: {e}", path.display()))
}

pub fn sample_config(detected_browsers: &[(String, String)]) -> String {
    let default_id = detected_browsers
        .first()
        .map(|(_, id)| id.as_str())
        .unwrap_or("com.apple.Safari");

    let mut out = String::new();
    out.push_str("// Linkmux configuration (Pkl)\n");
    out.push_str(&format!("defaultBrowser = \"{default_id}\"\n"));
    out.push_str("pickerModifier = \"option\" // option | command | shift | control | none\n");
    out.push_str("idleExitSeconds = 3       // 0 = stay resident, >0 = exit after idle (0 MB when unused)\n");
    out.push_str("stripTrackingParams = true\n\n");

    out.push_str("// Browsers shown in the picker menu (leave empty to auto-detect)\n");
    if detected_browsers.is_empty() {
        out.push_str("browsers = new Listing {}\n\n");
    } else {
        out.push_str("browsers = new Listing {\n");
        for (name, id) in detected_browsers {
            out.push_str("  new {\n");
            out.push_str(&format!("    name = \"{name}\"\n"));
            out.push_str(&format!("    bundleId = \"{id}\"\n"));
            out.push_str("  }\n");
        }
        out.push_str("}\n\n");
    }

    out.push_str("// Routing rules (evaluated top-to-bottom, first match wins)\n");
    out.push_str("rules = new Listing {\n");
    out.push_str("  // new {\n");
    out.push_str("  //   host = \"*.figma.com\"\n");
    out.push_str("  //   browser = \"com.google.Chrome\"\n");
    out.push_str("  // }\n");
    out.push_str("  // new {\n");
    out.push_str("  //   hosts = new Listing { \"meet.google.com\"; \"zoom.us\" }\n");
    out.push_str("  //   browser = \"picker\"\n");
    out.push_str("  // }\n");
    out.push_str("  // new {\n");
    out.push_str("  //   sourceApp = \"com.tinyspeck.slackmacgap\"\n");
    out.push_str("  //   urlRegex = \"^https://github\\\\.com/\"\n");
    out.push_str("  //   browser = \"com.ardia.browser\"\n");
    out.push_str("  // }\n");
    out.push_str("}\n");
    out
}
