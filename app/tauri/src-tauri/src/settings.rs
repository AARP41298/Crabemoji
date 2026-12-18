//! Persistent settings (replaces electron-store). Saved as JSON in the app config dir.
//! On first run, settings are imported from the Electron app's electron-store file.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub const MAX_RECENTS: usize = 10;
pub const EMOJI_STYLES: [&str; 3] = ["system", "twemoji", "openmoji"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TextShortcut {
    pub trigger: String,
    pub value: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub language: String,
    pub view_style: String,
    pub emoji_style: String,
    pub text_shortcuts: Vec<TextShortcut>,
    pub pause_in_fullscreen: bool,
    /// Recently used emojis, oldest first (same order as lru_map's toJSON()).
    pub recents: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "en".into(),
            view_style: "list".into(),
            emoji_style: "system".into(),
            text_shortcuts: Vec::new(),
            pause_in_fullscreen: true,
            recents: Vec::new(),
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Self {
        let mut settings = fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<Settings>(&text).ok())
            .or_else(import_from_electron)
            .unwrap_or_default();
        settings.normalize();
        settings
    }

    pub fn save(&self, path: &Path) {
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        match serde_json::to_string_pretty(self) {
            Ok(text) => {
                if let Err(err) = fs::write(path, text) {
                    eprintln!("Could not save settings: {err}");
                }
            }
            Err(err) => eprintln!("Could not serialize settings: {err}"),
        }
    }

    fn normalize(&mut self) {
        if self.language != "es" {
            self.language = "en".into();
        }
        if self.view_style != "grid" {
            self.view_style = "list".into();
        }
        if !EMOJI_STYLES.contains(&self.emoji_style.as_str()) {
            self.emoji_style = "system".into();
        }
        self.text_shortcuts = normalize_text_shortcuts(std::mem::take(&mut self.text_shortcuts));
        let skip = self.recents.len().saturating_sub(MAX_RECENTS);
        self.recents.drain(..skip);
    }

    /// Mark an emoji as most recently used (lru_map.set semantics).
    pub fn touch_recent(&mut self, emoji: &str) {
        self.recents.retain(|e| e != emoji);
        self.recents.push(emoji.to_string());
        let skip = self.recents.len().saturating_sub(MAX_RECENTS);
        self.recents.drain(..skip);
    }
}

/// Built-in shortcuts: always offered in search and never saved, edited, removed,
/// exported or replaced by a user shortcut with the same trigger.
pub fn builtin_text_shortcuts() -> Vec<TextShortcut> {
    vec![TextShortcut { trigger: "Oshe zy".into(), value: "( \u{361}\u{b0} \u{35c}\u{296} \u{361}\u{b0})".into() }]
}

/// Built-in shortcuts followed by the user's.
pub fn with_builtin_text_shortcuts(user: &[TextShortcut]) -> Vec<TextShortcut> {
    let mut all = builtin_text_shortcuts();
    all.extend_from_slice(user);
    all
}

/// Trim triggers, drop empty/duplicate (case-insensitive) entries and entries that
/// would shadow a built-in shortcut, sort by trigger.
pub fn normalize_text_shortcuts(list: Vec<TextShortcut>) -> Vec<TextShortcut> {
    let mut seen: std::collections::HashSet<String> =
        builtin_text_shortcuts().into_iter().map(|b| b.trigger.to_lowercase()).collect();
    let mut out: Vec<TextShortcut> = list
        .into_iter()
        .filter_map(|item| {
            let trigger = item.trigger.trim().to_string();
            if trigger.is_empty() || item.value.trim().is_empty() {
                return None;
            }
            seen.insert(trigger.to_lowercase())
                .then_some(TextShortcut { trigger, value: item.value })
        })
        .collect();
    out.sort_by_key(|s| crate::search::fold(&s.trigger));
    out
}

/// Shortcuts as a portable code: base64 of their JSON list, `[{"trigger","value"}]`.
pub fn export_text_shortcuts(list: &[TextShortcut]) -> Result<String, String> {
    use base64::Engine as _;
    let json = serde_json::to_string(list).map_err(|e| e.to_string())?;
    Ok(base64::engine::general_purpose::STANDARD.encode(json))
}

/// Parse a code from export_text_shortcuts. Whitespace (line breaks from chat apps)
/// is ignored; an empty or invalid code is an error.
pub fn import_text_shortcuts(code: &str) -> Result<Vec<TextShortcut>, String> {
    use base64::Engine as _;
    let compact: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.is_empty() {
        return Err("empty clipboard".into());
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(compact.as_bytes())
        .map_err(|e| format!("not base64: {e}"))?;
    let list: Vec<TextShortcut> =
        serde_json::from_slice(&bytes).map_err(|e| format!("not a shortcut list: {e}"))?;
    let list = normalize_text_shortcuts(list);
    if list.is_empty() {
        return Err("no shortcuts in the code".into());
    }
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_import_round_trip() {
        let list = vec![
            TextShortcut { trigger: "shrug".into(), value: "¯\\_(ツ)_/¯".into() },
            TextShortcut { trigger: "mail".into(), value: "line 1\nline 2 & more 🦀".into() },
        ];
        let code = export_text_shortcuts(&list).unwrap();
        let wrapped = format!("  {}\r\n{}  ", &code[..10], &code[10..]);
        assert_eq!(import_text_shortcuts(&wrapped).unwrap(), normalize_text_shortcuts(list));
    }

    #[test]
    fn builtin_cannot_be_replaced_or_stored() {
        let user = vec![
            TextShortcut { trigger: " OSHE ZY ".into(), value: "mine".into() },
            TextShortcut { trigger: "shrug".into(), value: "x".into() },
        ];
        let kept = normalize_text_shortcuts(user);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].trigger, "shrug");
        let all = with_builtin_text_shortcuts(&kept);
        assert_eq!(all[0].trigger, "Oshe zy");
        assert_eq!(all[0].value, "( ͡° ͜ʖ ͡°)");
    }

    #[test]
    fn import_rejects_garbage() {
        assert!(import_text_shortcuts("").is_err());
        assert!(import_text_shortcuts("hello world!").is_err());
        assert!(import_text_shortcuts("e30=").is_err()); // {}
        assert!(import_text_shortcuts("W10=").is_err()); // []
    }
}

/// electron-store keeps its data in <userData>/config.json, where userData is
/// %APPDATA%/geniemoji on Windows (named after package.json "name").
fn electron_store_path() -> Option<PathBuf> {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"));
    #[cfg(all(unix, not(target_os = "macos")))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
    base.map(|b| b.join("geniemoji").join("config.json"))
}

fn import_from_electron() -> Option<Settings> {
    let text = fs::read_to_string(electron_store_path()?).ok()?;
    let old: Value = serde_json::from_str(&text).ok()?;
    let mut settings = Settings::default();
    let str_of = |key: &str| old.get(key).and_then(Value::as_str).map(String::from);
    if let Some(v) = str_of("language") {
        settings.language = v;
    }
    if let Some(v) = str_of("viewStyle") {
        settings.view_style = v;
    }
    if let Some(v) = str_of("emojiStyle") {
        settings.emoji_style = v;
    }
    if let Some(v) = old.get("pauseInFullscreen").and_then(Value::as_bool) {
        settings.pause_in_fullscreen = v;
    }
    if let Some(list) = old.get("textShortcuts") {
        settings.text_shortcuts = serde_json::from_value(list.clone()).unwrap_or_default();
    }
    // lru_map's toJSON(): [{ key, value }] from oldest to newest
    if let Some(entries) = old.get("lruMap").and_then(Value::as_array) {
        settings.recents = entries
            .iter()
            .filter_map(|e| e.get("key").and_then(Value::as_str).map(String::from))
            .collect();
    }
    eprintln!("Imported settings from the Electron version of Geniemoji");
    Some(settings)
}
