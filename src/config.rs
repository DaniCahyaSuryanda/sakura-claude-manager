use std::path::PathBuf;

pub const DEFAULT_PORT: u16 = 4788;

pub fn get_port() -> u16 {
    std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(DEFAULT_PORT)
}

pub fn get_default_dir() -> PathBuf {
    let p = PathBuf::from("F:\\Work Tools\\Project");
    if p.exists() && p.is_dir() {
        p
    } else {
        dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
    }
}

pub fn get_sessions_dir() -> PathBuf {
    dirs::home_dir()
        .map(|h| h.join(".claude-sessions"))
        .unwrap_or_else(|| PathBuf::from(".claude-sessions"))
}

pub fn get_claude_projects_dir() -> PathBuf {
    dirs::home_dir()
        .map(|h| h.join(".claude").join("projects"))
        .unwrap_or_else(|| PathBuf::from(".claude").join("projects"))
}

pub fn get_aliases_file() -> PathBuf {
    get_sessions_dir().join("aliases.json")
}

pub fn get_bundles_file() -> PathBuf {
    get_sessions_dir().join("bundles.json")
}
