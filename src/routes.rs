use crate::config::get_default_dir;
use crate::models::{
    BrowseFolderPayload, Bundle, CreateBundlePayload, FsDirsResponse, LaunchPayload, LiveTerm,
    NotifyPayload, ProjectItem, RenamePayload, StateResponse, StatusPayload,
};
use crate::notify::trigger_desktop_popup;
use crate::pty_manager::PtyManager;
use crate::session_manager::{
    read_aliases, read_bundles, read_status, save_alias, save_bundles, update_session_status,
};
use axum::{
    extract::{Path as AxumPath, Query, State},
    http::StatusCode,
    response::Json,
};
use serde::Deserialize;
use serde_json::json;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
pub struct FsDirsQuery {
    pub path: Option<String>,
}

pub async fn get_projects() -> Json<Vec<ProjectItem>> {
    let base_dir = get_default_dir();
    let mut list = Vec::new();
    if base_dir.exists() && base_dir.is_dir() {
        if let Ok(entries) = fs::read_dir(base_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if !name.starts_with('.') {
                        list.push(ProjectItem {
                            name,
                            path: p.to_string_lossy().to_string(),
                        });
                    }
                }
            }
        }
    }
    list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Json(list)
}

pub async fn get_state(State(pty_manager): State<PtyManager>) -> Json<StateResponse> {
    let all = read_status();
    let aliases = read_aliases();
    let bundles = read_bundles();
    let default_dir = get_default_dir().to_string_lossy().to_string();

    let live_terms_raw = pty_manager.get_live_terms().await;
    let live_ids: HashSet<String> = live_terms_raw.iter().map(|(id, _, _)| id.clone()).collect();

    let mut live_terms = Vec::new();
    for (id, cwd, alive) in live_terms_raw {
        let matched = all.iter().find(|x| x.manager_id.as_deref() == Some(&id));
        let status = if alive {
            matched
                .and_then(|x| x.status.clone())
                .unwrap_or_else(|| "idle".to_string())
        } else {
            "exited".to_string()
        };
        let prompt = matched
            .and_then(|x| x.prompt.clone())
            .unwrap_or_default();
        let session_id = matched.and_then(|x| x.session_id.clone());

        live_terms.push(LiveTerm {
            id,
            cwd,
            alive,
            status,
            prompt,
            session_id,
        });
    }

    let history: Vec<_> = all
        .into_iter()
        .filter(|s| match s.manager_id.as_deref() {
            Some(mid) => !live_ids.contains(mid),
            None => true,
        })
        .take(50)
        .collect();

    Json(StateResponse {
        default_dir,
        terms: live_terms,
        history,
        aliases,
        bundles,
    })
}

pub async fn get_fs_dirs(Query(query): Query<FsDirsQuery>) -> Json<FsDirsResponse> {
    let default_dir = get_default_dir();
    let target_dir = match query.path {
        Some(p) if !p.is_empty() && Path::new(&p).exists() => PathBuf::from(p),
        _ => default_dir,
    };

    let canonical_target = if target_dir.is_file() {
        target_dir.parent().unwrap_or(&target_dir).to_path_buf()
    } else {
        target_dir
    };

    let drives = ["C:\\", "D:\\", "E:\\", "F:\\"]
        .iter()
        .filter(|d| Path::new(d).exists())
        .map(|d| d.to_string())
        .collect();

    let mut subdirs = Vec::new();
    if let Ok(entries) = fs::read_dir(&canonical_target) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                let name = entry.file_name().to_string_lossy().to_string();
                if !name.starts_with('.') && !name.starts_with('$') {
                    subdirs.push(ProjectItem {
                        name,
                        path: p.to_string_lossy().to_string(),
                    });
                }
            }
        }
    }
    subdirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    if subdirs.len() > 100 {
        subdirs.truncate(100);
    }

    let parent = canonical_target
        .parent()
        .map(|p| p.to_string_lossy().to_string());

    Json(FsDirsResponse {
        current: canonical_target.to_string_lossy().to_string(),
        parent,
        drives,
        subdirs,
    })
}

pub async fn browse_folder(Json(payload): Json<BrowseFolderPayload>) -> Json<serde_json::Value> {
    let initial_dir = payload
        .initial
        .filter(|p| Path::new(p).exists())
        .map(PathBuf::from)
        .unwrap_or_else(get_default_dir);

    let picked = tokio::task::spawn_blocking(move || {
        rfd::FileDialog::new()
            .set_directory(&initial_dir)
            .pick_folder()
    })
    .await
    .ok()
    .flatten();

    Json(json!({
        "path": picked.map(|p| p.to_string_lossy().to_string())
    }))
}

pub async fn rename_session(Json(payload): Json<RenamePayload>) -> Json<serde_json::Value> {
    let updated_aliases = save_alias(
        payload.id.as_deref(),
        payload.session_id.as_deref(),
        payload.cwd.as_deref(),
        payload.alias.as_deref(),
    );
    Json(json!({ "ok": true, "aliases": updated_aliases }))
}

pub async fn get_bundles() -> Json<Vec<Bundle>> {
    Json(read_bundles())
}

pub async fn create_or_update_bundle(
    Json(payload): Json<CreateBundlePayload>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    if payload.name.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let mut bundles = read_bundles();
    let bundle_id = payload
        .id
        .filter(|id| !id.is_empty())
        .unwrap_or_else(|| format!("bundle-{}", chrono::Utc::now().timestamp_millis()));

    let new_bundle = Bundle {
        id: bundle_id.clone(),
        name: payload.name.trim().to_string(),
        items: payload.items,
        updated: chrono::Utc::now().to_rfc3339(),
    };

    if let Some(pos) = bundles.iter().position(|b| b.id == bundle_id) {
        bundles[pos] = new_bundle.clone();
    } else {
        bundles.insert(0, new_bundle.clone());
    }

    save_bundles(&bundles);
    Ok(Json(json!({
        "ok": true,
        "bundle": new_bundle,
        "bundles": bundles
    })))
}

pub async fn delete_bundle(AxumPath(id): AxumPath<String>) -> Json<serde_json::Value> {
    let mut bundles = read_bundles();
    bundles.retain(|b| b.id != id);
    save_bundles(&bundles);
    Json(json!({ "ok": true, "bundles": bundles }))
}

pub async fn notify_endpoint(Json(payload): Json<NotifyPayload>) -> Json<serde_json::Value> {
    trigger_desktop_popup(
        payload.title.as_deref().unwrap_or("Sakura Claude Manager"),
        payload.body.as_deref().unwrap_or("Notifikasi SCM"),
    );
    Json(json!({ "ok": true }))
}

pub async fn update_status_endpoint(
    AxumPath(target_id): AxumPath<String>,
    Json(payload): Json<StatusPayload>,
) -> Json<serde_json::Value> {
    if let Some(status) = payload.status {
        update_session_status(&target_id, payload.session_id.as_deref(), &status);
    }
    Json(json!({ "ok": true }))
}

pub async fn launch_session(
    State(pty_manager): State<PtyManager>,
    Json(payload): Json<LaunchPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let dir_path = payload
        .cwd
        .filter(|c| !c.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(get_default_dir);

    if !dir_path.exists() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": format!("Folder tidak ditemukan: {}", dir_path.display()) })),
        ));
    }

    let dir_str = dir_path.to_string_lossy().to_string();
    match pty_manager.spawn(&dir_str, payload.resume.as_deref()).await {
        Ok(id) => Ok(Json(json!({ "id": id }))),
        Err(err) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": err })),
        )),
    }
}

pub async fn delete_terminal(
    State(pty_manager): State<PtyManager>,
    AxumPath(id): AxumPath<String>,
) -> Json<serde_json::Value> {
    pty_manager.kill(&id).await;
    Json(json!({ "ok": true }))
}
