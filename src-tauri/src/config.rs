//! Configuração persistida em JSON no diretório de config do sistema.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::dsp::VoiceParams;
use crate::myinstants::Instant;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Favorite {
    #[serde(flatten)]
    pub instant: Instant,
    pub hotkey: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub input: Option<String>,
    pub output: Option<String>,
    pub monitor: Option<String>,
    pub mic_gain: f32,
    pub sfx_gain: f32,
    pub monitor_gain: f32,
    pub monitor_sfx: bool,
    pub monitor_voice: bool,
    pub params: VoiceParams,
    pub favorites: Vec<Favorite>,
    /// Atalhos dos modos de voz: "robot" / "female" / "off".
    pub voice_hotkeys: std::collections::BTreeMap<String, String>,
    pub stop_all_hotkey: Option<String>,
    pub setup_done: bool,
}

impl Default for Config {
    fn default() -> Self {
        let mut voice_hotkeys = std::collections::BTreeMap::new();
        voice_hotkeys.insert("off".into(), "Alt+F1".into());
        voice_hotkeys.insert("robot".into(), "Alt+F2".into());
        voice_hotkeys.insert("female".into(), "Alt+F3".into());
        Self {
            input: None,
            output: None,
            monitor: None,
            mic_gain: 1.0,
            sfx_gain: 0.6,
            monitor_gain: 0.6,
            monitor_sfx: true,
            monitor_voice: false,
            params: VoiceParams::default(),
            favorites: Vec::new(),
            voice_hotkeys,
            stop_all_hotkey: Some("Control+Shift+Space".into()),
            setup_done: false,
        }
    }
}

fn dirs() -> Option<directories::ProjectDirs> {
    directories::ProjectDirs::from("dev", "sfxboard", "SFX Board")
}

pub fn config_path() -> PathBuf {
    dirs().map(|d| d.config_dir().join("config.json")).unwrap_or_else(|| PathBuf::from("sfx-board-config.json"))
}

pub fn cache_dir() -> PathBuf {
    dirs().map(|d| d.cache_dir().join("sounds")).unwrap_or_else(|| PathBuf::from("sfx-cache"))
}

impl Config {
    pub fn load() -> Self {
        std::fs::read_to_string(config_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = config_path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, s).is_ok() {
                let _ = std::fs::rename(tmp, path);
            }
        }
    }
}
