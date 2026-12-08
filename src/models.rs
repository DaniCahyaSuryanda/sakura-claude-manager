use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionData {
    #[serde(default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub manager_id: Option<String>,
    #[serde(default)]
    pub cwd: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub prompt: Option<String>,
    #[serde(default)]
    pub updated: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub custom_alias: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveTerm {
    pub id: String,
    pub cwd: String,
    pub alive: bool,
    pub status: String,
    pub prompt: String,
    pub session_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateResponse {
    #[serde(rename = "defaultDir")]
    pub default_dir: String,
    pub terms: Vec<LiveTerm>,
    pub history: Vec<SessionData>,
    pub aliases: serde_json::Value,
    pub bundles: Vec<Bundle>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectItem {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FsDirsResponse {
    pub current: String,
    pub parent: Option<String>,
    pub drives: Vec<String>,
    pub subdirs: Vec<ProjectItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleItem {
    pub name: String,
    pub cwd: String,
    pub session_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bundle {
    pub id: String,
    pub name: String,
    pub items: Vec<BundleItem>,
    pub updated: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LaunchPayload {
    pub cwd: Option<String>,
    pub resume: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RenamePayload {
    pub id: Option<String>,
    #[serde(alias = "sessionId")]
    pub session_id: Option<String>,
    pub cwd: Option<String>,
    pub alias: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StatusPayload {
    pub status: Option<String>,
    pub session_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NotifyPayload {
    pub title: Option<String>,
    pub body: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BrowseFolderPayload {
    pub initial: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateBundlePayload {
    pub id: Option<String>,
    pub name: String,
    pub items: Vec<BundleItem>,
}
