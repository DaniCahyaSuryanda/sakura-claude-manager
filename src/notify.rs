use crate::config::get_port;
use crate::session_manager::{read_aliases, read_status};
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicI64, Ordering};

static LAST_POPUP_TIME: AtomicI64 = AtomicI64::new(0);

pub fn trigger_desktop_popup(title: &str, message: &str) {
    let now = chrono::Utc::now().timestamp_millis();
    let prev = LAST_POPUP_TIME.load(Ordering::SeqCst);
    if now - prev < 2500 {
        return;
    }
    LAST_POPUP_TIME.store(now, Ordering::SeqCst);

    let clean_title = title.replace('"', "\\\"").replace('`', "\\`");
    let clean_msg = message.replace('"', "\\\"").replace('`', "\\`");
    let port = get_port();
    let url = format!("http://127.0.0.1:{}", port);

    // Run powershell toast / popup in background detached thread
    std::thread::spawn(move || {
        let ps_cmd = format!(
            "$t = \"{}\"; $m = \"{}\"; $u = \"{}\"; \
             try {{ \
                 [Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null; \
                 $tmpl = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02); \
                 $txt = $tmpl.GetElementsByTagName('text'); \
                 $txt.Item(0).AppendChild($tmpl.CreateTextNode($t)) | Out-Null; \
                 $txt.Item(1).AppendChild($tmpl.CreateTextNode($m)) | Out-Null; \
                 $toast = [Windows.UI.Notifications.ToastNotification]::new($tmpl); \
                 $appId = \"{{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}}\\WindowsPowerShell\\v1.0\\powershell.exe\"; \
                 [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($appId).Show($toast); \
             }} catch {{}}",
            clean_title, clean_msg, url
        );

        let _ = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_cmd])
            .creation_flags(0x08000000) // CREATE_NO_WINDOW
            .spawn();
    });
}

// Windows creation flags trait for std::process::Command on windows
use std::os::windows::process::CommandExt;

pub fn start_status_monitor() {
    tokio::spawn(async move {
        let mut prev_statuses: HashMap<String, String> = HashMap::new();
        let mut interval = tokio::time::interval(std::time::Duration::from_millis(2000));

        loop {
            interval.tick().await;

            let all = read_status();
            let aliases = read_aliases();

            for s in all {
                let id = match s.session_id.clone().or_else(|| s.manager_id.clone()) {
                    Some(id) => id,
                    None => continue,
                };

                let current_status = s.status.unwrap_or_else(|| "idle".to_string());
                let title = match aliases.get(&id).and_then(|v| v.as_str()) {
                    Some(a) => a.to_string(),
                    None => match s.cwd.as_deref() {
                        Some(c) => Path::new(c)
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| id.clone()),
                        None => id.clone(),
                    },
                };

                if let Some(prev) = prev_statuses.get(&id) {
                    if prev == "working" && current_status == "idle" {
                        trigger_desktop_popup(
                            "Claude Selesai Bekerja!",
                            &format!("Sesi: {}\nTugas Anda telah selesai diproses.", title),
                        );
                    } else if prev != "needs_input" && current_status == "needs_input" {
                        trigger_desktop_popup(
                            "Claude Butuh Respon Anda!",
                            &format!("Sesi: {}\nClaude sedang menunggu respon Anda.", title),
                        );
                    }
                }

                prev_statuses.insert(id, current_status);
            }
        }
    });
}
