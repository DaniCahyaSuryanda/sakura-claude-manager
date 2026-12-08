use crate::config::{get_aliases_file, get_bundles_file, get_claude_projects_dir, get_sessions_dir};
use crate::models::{Bundle, SessionData};
use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::PathBuf;

pub fn is_observer_session(cwd: Option<&str>) -> bool {
    match cwd {
        Some(p) => {
            let lower = p.to_lowercase();
            lower.contains(".claude-mem") || lower.contains("observer-sessions")
        }
        None => true,
    }
}

pub fn has_session_jsonl(session_id: &str) -> bool {
    if session_id.is_empty() {
        return false;
    }
    let projects_dir = get_claude_projects_dir();
    if !projects_dir.exists() {
        return false;
    }
    if let Ok(entries) = fs::read_dir(projects_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let target = path.join(format!("{}.jsonl", session_id));
                if target.exists() {
                    return true;
                }
            }
        }
    }
    false
}

fn strip_bom(s: &str) -> &str {
    s.strip_prefix('\u{feff}').unwrap_or(s)
}

pub fn read_aliases() -> serde_json::Value {
    let file = get_aliases_file();
    if file.exists() {
        if let Ok(content) = fs::read_to_string(&file) {
            let clean = strip_bom(&content);
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(clean) {
                if val.is_object() {
                    return val;
                }
            }
        }
    }
    serde_json::json!({})
}

pub fn save_alias(
    id: Option<&str>,
    session_id: Option<&str>,
    cwd: Option<&str>,
    alias: Option<&str>,
) -> serde_json::Value {
    let dir = get_sessions_dir();
    let _ = fs::create_dir_all(&dir);

    let mut map = read_aliases();
    let obj = map.as_object_mut();

    let clean_alias = alias.map(|s| s.trim()).filter(|s| !s.is_empty());

    if let Some(obj) = obj {
        let set_or_del = |obj: &mut serde_json::Map<String, serde_json::Value>, key: &str| {
            if let Some(a) = clean_alias {
                obj.insert(key.to_string(), serde_json::Value::String(a.to_string()));
            } else {
                obj.remove(key);
            }
        };

        if let Some(k) = id.filter(|s| !s.is_empty()) {
            set_or_del(obj, k);
        }
        if let Some(k) = session_id.filter(|s| !s.is_empty()) {
            set_or_del(obj, k);
        }
        if let Some(k) = cwd.filter(|s| !s.is_empty()) {
            set_or_del(obj, k);
        }

        // Also check if any status file matches and update its custom_alias
        let all = read_status();
        let matched = all.iter().find(|x| {
            (id.is_some() && (x.manager_id.as_deref() == id || x.session_id.as_deref() == id))
                || (session_id.is_some() && x.session_id.as_deref() == session_id)
                || (cwd.is_some() && x.cwd.as_deref() == cwd)
        });

        if let Some(m) = matched {
            if let Some(sid) = m.session_id.as_deref() {
                set_or_del(obj, sid);
                let s_file = dir.join(format!("{}.json", sid));
                if s_file.exists() {
                    if let Ok(c) = fs::read_to_string(&s_file) {
                        if let Ok(mut data) = serde_json::from_str::<serde_json::Value>(strip_bom(&c)) {
                            if let Some(a) = clean_alias {
                                data["custom_alias"] = serde_json::Value::String(a.to_string());
                            } else if let Some(o) = data.as_object_mut() {
                                o.remove("custom_alias");
                            }
                            let _ = fs::write(&s_file, serde_json::to_string_pretty(&data).unwrap_or_default());
                        }
                    }
                }
            }
            if let Some(mid) = m.manager_id.as_deref() {
                set_or_del(obj, mid);
            }
            if let Some(c) = m.cwd.as_deref() {
                set_or_del(obj, c);
            }
        }
    }

    let file = get_aliases_file();
    let _ = fs::write(file, serde_json::to_string_pretty(&map).unwrap_or_default());
    map
}

pub fn read_bundles() -> Vec<Bundle> {
    let file = get_bundles_file();
    if file.exists() {
        if let Ok(content) = fs::read_to_string(file) {
            let clean = strip_bom(&content);
            if let Ok(bundles) = serde_json::from_str::<Vec<Bundle>>(clean) {
                return bundles;
            }
        }
    }
    Vec::new()
}

pub fn save_bundles(bundles: &[Bundle]) {
    let dir = get_sessions_dir();
    let _ = fs::create_dir_all(&dir);
    let file = get_bundles_file();
    let _ = fs::write(file, serde_json::to_string_pretty(bundles).unwrap_or_default());
}

pub fn scan_claude_projects_history() -> Vec<SessionData> {
    let mut results = Vec::new();
    let projects_dir = get_claude_projects_dir();
    if !projects_dir.exists() {
        return results;
    }

    let entries = match fs::read_dir(projects_dir) {
        Ok(e) => e,
        Err(_) => return results,
    };

    for entry in entries.flatten() {
        let proj_path = entry.path();
        if !proj_path.is_dir() {
            continue;
        }

        let files = match fs::read_dir(&proj_path) {
            Ok(f) => f,
            Err(_) => continue,
        };

        for f_entry in files.flatten() {
            let file_path = f_entry.path();
            let file_name = f_entry.file_name().to_string_lossy().to_string();

            if !file_name.ends_with(".jsonl") || file_name.contains(".meta.") {
                continue;
            }

            let session_id = file_name.trim_end_matches(".jsonl").to_string();
            let metadata = match fs::metadata(&file_path) {
                Ok(m) => m,
                Err(_) => continue,
            };

            let modified = metadata
                .modified()
                .ok()
                .and_then(|m| {
                    let dt: chrono::DateTime<chrono::Utc> = m.into();
                    Some(dt.to_rfc3339())
                })
                .unwrap_or_default();

            let mut cwd = String::new();
            let mut prompt = String::new();

            if let Ok(mut file) = fs::File::open(&file_path) {
                let mut buffer = [0u8; 4096];
                if let Ok(bytes_read) = file.read(&mut buffer) {
                    let chunk = String::from_utf8_lossy(&buffer[..bytes_read]);
                    for line in chunk.lines() {
                        let trimmed = line.trim();
                        if trimmed.is_empty() {
                            continue;
                        }
                        if let Ok(j) = serde_json::from_str::<serde_json::Value>(trimmed) {
                            if let Some(c) = j.get("cwd").and_then(|x| x.as_str()) {
                                if cwd.is_empty() {
                                    cwd = c.to_string();
                                }
                            }
                            if let Some(msg) = j.get("message") {
                                if msg.get("role").and_then(|r| r.as_str()) == Some("user") && prompt.is_empty() {
                                    if let Some(content) = msg.get("content").and_then(|x| x.as_str()) {
                                        prompt = content.to_string();
                                    }
                                }
                            }
                            if !cwd.is_empty() && !prompt.is_empty() {
                                break;
                            }
                        }
                    }
                }
            }

            if !cwd.is_empty() && !is_observer_session(Some(&cwd)) {
                let short_prompt = if prompt.len() > 80 {
                    prompt.chars().take(80).collect()
                } else {
                    prompt
                };

                results.push(SessionData {
                    session_id: Some(session_id),
                    manager_id: None,
                    cwd: Some(cwd),
                    status: Some("ended".to_string()),
                    prompt: Some(short_prompt),
                    updated: Some(modified),
                    source: Some("claude_history".to_string()),
                    custom_alias: None,
                });
            }
        }
    }

    results
}

pub fn read_status() -> Vec<SessionData> {
    let dir = get_sessions_dir();
    let _ = fs::create_dir_all(&dir);

    let mut hook_sessions = Vec::new();

    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.ends_with(".json") || name == "aliases.json" || name == "bundles.json" {
                continue;
            }

            if let Ok(content) = fs::read_to_string(entry.path()) {
                let clean = strip_bom(&content);
                if let Ok(session) = serde_json::from_str::<SessionData>(clean) {
                    if is_observer_session(session.cwd.as_deref()) {
                        continue;
                    }
                    if session.status.as_deref() == Some("ended")
                        && !has_session_jsonl(session.session_id.as_deref().unwrap_or_default())
                    {
                        continue;
                    }
                    hook_sessions.push(session);
                }
            }
        }
    }

    let known_ids: HashSet<String> = hook_sessions
        .iter()
        .filter_map(|s| s.session_id.clone())
        .collect();

    let past_history = scan_claude_projects_history();
    let filtered_past: Vec<SessionData> = past_history
        .into_iter()
        .filter(|s| match &s.session_id {
            Some(id) => !known_ids.contains(id),
            None => false,
        })
        .collect();

    let mut all = hook_sessions;
    all.extend(filtered_past);

    all.sort_by(|a, b| {
        let ub = b.updated.as_deref().unwrap_or("");
        let ua = a.updated.as_deref().unwrap_or("");
        ub.cmp(ua)
    });

    all
}

pub fn update_session_status(target_id: &str, session_id: Option<&str>, new_status: &str) {
    let dir = get_sessions_dir();
    let entries = match fs::read_dir(&dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    let mut matched_files: Vec<(PathBuf, SessionData)> = Vec::new();

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.ends_with(".json") || name == "aliases.json" || name == "bundles.json" {
            continue;
        }

        let p = entry.path();
        if let Ok(content) = fs::read_to_string(&p) {
            let clean = strip_bom(&content);
            if let Ok(data) = serde_json::from_str::<SessionData>(clean) {
                if is_observer_session(data.cwd.as_deref()) {
                    continue;
                }

                let matches_session = session_id
                    .map(|sid| data.session_id.as_deref() == Some(sid) || name == format!("{}.json", sid))
                    .unwrap_or(false);

                let matches_target = !target_id.is_empty()
                    && (data.manager_id.as_deref() == Some(target_id)
                        || data.session_id.as_deref() == Some(target_id)
                        || name == format!("{}.json", target_id));

                if matches_session || matches_target {
                    matched_files.push((p, data));
                }
            }
        }
    }

    if matched_files.is_empty() && !target_id.is_empty() {
        let direct_file = dir.join(format!("{}.json", target_id));
        if direct_file.exists() {
            if let Ok(content) = fs::read_to_string(&direct_file) {
                let clean = strip_bom(&content);
                if let Ok(data) = serde_json::from_str::<SessionData>(clean) {
                    matched_files.push((direct_file, data));
                }
            }
        }
    }

    let now_iso = chrono::Utc::now().to_rfc3339();
    for (p, mut data) in matched_files {
        data.status = Some(new_status.to_string());
        data.updated = Some(now_iso.clone());
        let _ = fs::write(p, serde_json::to_string_pretty(&data).unwrap_or_default());
    }
}
