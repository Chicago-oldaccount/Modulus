use crate::config;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const PATH: &str = "data.json";

#[derive(Serialize, Deserialize, Clone)]
pub struct WarnEntry {
    pub moderator: u64,
    pub reason: String,
    pub time: i64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ActivityCheck {
    pub channel_id: u64,
    pub message_id: u64,
    pub deadline: i64,
    pub staff: Vec<u64>,
    pub checked: Vec<u64>,
}

#[derive(Serialize, Deserialize, Default)]
pub struct Store {
    #[serde(default)]
    pub warns: HashMap<u64, Vec<WarnEntry>>,
    #[serde(default)]
    pub strikes: HashMap<u64, u32>,
    #[serde(default)]
    pub activity: Option<ActivityCheck>,
    #[serde(default)]
    pub bad_words: Vec<String>,
    #[serde(default)]
    pub status_message: Option<(u64, u64)>,
}

impl Store {
    pub fn load() -> Self {
        match std::fs::read_to_string(PATH) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => {
                let store = Store {
                    bad_words: config::DEFAULT_BAD_WORDS.iter().map(|w| w.to_string()).collect(),
                    ..Store::default()
                };
                store.save();
                store
            }
        }
    }

    pub fn save(&self) {
        if let Ok(raw) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(PATH, raw);
        }
    }
}
