use crate::model::PlayerData;
use std::fs;

const SAVE_PATH: &str = "palzzzyy_save.json";

pub fn save(data: &PlayerData) -> Result<(), String> {
    let encoded = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
    fs::write(SAVE_PATH, encoded).map_err(|e| e.to_string())
}
pub fn load() -> Result<PlayerData, String> {
    let raw = fs::read_to_string(SAVE_PATH).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}
