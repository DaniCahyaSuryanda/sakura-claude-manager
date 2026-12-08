use crate::session_manager::has_session_jsonl;
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};

pub struct PtySession {
    pub id: String,
    pub cwd: String,
    pub alive: Arc<AtomicBool>,
    pub master: std::sync::Mutex<Box<dyn MasterPty + Send>>,
    pub writer: std::sync::Mutex<Box<dyn Write + Send>>,
    pub buf: std::sync::RwLock<Vec<u8>>,
    pub broadcast_tx: broadcast::Sender<Vec<u8>>,
    pub child: std::sync::Mutex<Box<dyn Child + Send + Sync>>,
    pub child_pid: std::sync::Mutex<Option<u32>>,
    pub last_size: std::sync::Mutex<(u16, u16)>,
}

#[derive(Clone)]
pub struct PtyManager {
    sessions: Arc<RwLock<HashMap<String, Arc<PtySession>>>>,
    counter: Arc<AtomicU64>,
}

impl PtyManager {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
            counter: Arc::new(AtomicU64::new(0)),
        }
    }

    pub async fn spawn(&self, cwd: &str, resume: Option<&str>) -> Result<String, String> {
        let count = self.counter.fetch_add(1, Ordering::SeqCst);
        let now_ms = chrono::Utc::now().timestamp_millis();
        let id = format!("{:x}{}", now_ms, count);

        let session_exists = resume.map(has_session_jsonl).unwrap_or(false);

        let cmd = match (resume, session_exists) {
            (Some(res), true) => {
                format!(
                    "claude --dangerously-skip-permissions --autocompact 1M --resume {}; if ($LASTEXITCODE -ne 0) {{ Write-Host \"`n[Sakura Claude Manager] Sesi lampau ({}) gagal dipulihkan. Memulai sesi baru di folder ini...`n\" -ForegroundColor Yellow; claude --dangerously-skip-permissions --autocompact 1M }}",
                    res, res
                )
            }
            (Some(res), false) => {
                format!(
                    "Write-Host \"[Sakura Claude Manager] Sesi lampau ({}) tidak ditemukan di riwayat Claude. Otomatis memulai sesi baru...`n\" -ForegroundColor Cyan; claude --dangerously-skip-permissions --autocompact 1M",
                    res
                )
            }
            (None, _) => "claude --dangerously-skip-permissions --autocompact 1M".to_string(),
        };

        let pty_system = native_pty_system();
        let pair = pty_system
            .openpty(PtySize {
                rows: 30,
                cols: 120,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| format!("Gagal inisialisasi ConPTY: {}", e))?;

        let mut cmd_builder = CommandBuilder::new("powershell.exe");
        cmd_builder.args(["-NoLogo", "-NoExit", "-Command", &cmd]);
        cmd_builder.cwd(cwd);
        cmd_builder.env("CC_MANAGER_ID", &id);

        let child = pair
            .slave
            .spawn_command(cmd_builder)
            .map_err(|e| format!("Gagal menjalankan powershell: {}", e))?;
        drop(pair.slave);

        let writer = pair
            .master
            .take_writer()
            .map_err(|e| format!("Gagal mengambil writer PTY: {}", e))?;
        let mut reader = pair
            .master
            .try_clone_reader()
            .map_err(|e| format!("Gagal mengambil reader PTY: {}", e))?;

        let (broadcast_tx, _) = broadcast::channel(1024);
        let alive = Arc::new(AtomicBool::new(true));
        let child_pid = child.process_id();

        let session = Arc::new(PtySession {
            id: id.clone(),
            cwd: cwd.to_string(),
            alive: alive.clone(),
            master: std::sync::Mutex::new(pair.master),
            writer: std::sync::Mutex::new(writer),
            buf: std::sync::RwLock::new(Vec::new()),
            broadcast_tx: broadcast_tx.clone(),
            child: std::sync::Mutex::new(child),
            child_pid: std::sync::Mutex::new(child_pid),
            last_size: std::sync::Mutex::new((80, 24)),
        });

        // Background thread to read stdout from ConPTY
        let session_clone = session.clone();
        std::thread::spawn(move || {
            let mut read_buf = [0u8; 8192];
            // Sisa byte dari karakter UTF-8 multi-byte yang terpotong di batas read.
            let mut pending: Vec<u8> = Vec::new();
            loop {
                match reader.read(&mut read_buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        let chunk = &read_buf[..n];
                        // Append to ring buffer
                        if let Ok(mut b) = session_clone.buf.write() {
                            b.extend_from_slice(chunk);
                            if b.len() > 200_000 {
                                let len = b.len();
                                let mut excess = len - 200_000;
                                // Jangan potong di tengah karakter UTF-8 multi-byte
                                while excess < len && (b[excess] & 0xC0) == 0x80 {
                                    excess += 1;
                                }
                                b.drain(0..excess.min(len));
                            }
                        }

                        // Kirim hanya sekuens UTF-8 yang utuh; sisanya ditahan untuk read berikutnya.
                        pending.extend_from_slice(chunk);
                        let cut = match std::str::from_utf8(&pending) {
                            Ok(_) => pending.len(),
                            Err(e) => e.valid_up_to(),
                        };
                        if cut > 0 {
                            let out: Vec<u8> = pending.drain(0..cut).collect();
                            let _ = session_clone.broadcast_tx.send(out);
                        } else if pending.len() > 64 {
                            // Byte invalid sungguhan (bukan potongan) - flush lossy agar tidak macet
                            let text = String::from_utf8_lossy(&pending).into_owned();
                            pending.clear();
                            let _ = session_clone.broadcast_tx.send(text.into_bytes());
                        }
                    }
                    Err(_) => break,
                }
            }
            session_clone.alive.store(false, Ordering::SeqCst);
        });

        self.sessions.write().await.insert(id.clone(), session);
        Ok(id)
    }

    pub async fn get_session(&self, id: &str) -> Option<Arc<PtySession>> {
        self.sessions.read().await.get(id).cloned()
    }

    pub async fn write_in(&self, id: &str, data: &str) -> Result<(), String> {
        let session = self
            .get_session(id)
            .await
            .ok_or_else(|| "Session tidak ditemukan".to_string())?;

        if !session.alive.load(Ordering::SeqCst) {
            return Err("Session sudah tidak aktif".to_string());
        }

        let mut writer = session
            .writer
            .lock()
            .map_err(|e| format!("Lock error: {}", e))?;
        writer
            .write_all(data.as_bytes())
            .map_err(|e| format!("Write error: {}", e))?;
        writer.flush().map_err(|e| format!("Flush error: {}", e))?;
        Ok(())
    }

    pub async fn resize(&self, id: &str, cols: u16, rows: u16) -> Result<(), String> {
        let session = self
            .get_session(id)
            .await
            .ok_or_else(|| "Session tidak ditemukan".to_string())?;

        let clamped_cols = cols.max(20);
        let clamped_rows = rows.max(5);

        if let Ok(mut sz) = session.last_size.lock() {
            if sz.0 == clamped_cols && sz.1 == clamped_rows {
                return Ok(());
            }
            sz.0 = clamped_cols;
            sz.1 = clamped_rows;
        }

        let master = session
            .master
            .lock()
            .map_err(|e| format!("Lock error: {}", e))?;
        master
            .resize(PtySize {
                rows: clamped_rows,
                cols: clamped_cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| format!("Resize error: {}", e))?;
        Ok(())
    }

    pub async fn kill(&self, id: &str) -> bool {
        let mut map = self.sessions.write().await;
        if let Some(session) = map.remove(id) {
            session.alive.store(false, Ordering::SeqCst);
            let pid = session.child_pid.lock().ok().and_then(|p| *p);
            if let Some(pid) = pid {
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    let _ = std::process::Command::new("taskkill")
                        .args(["/PID", &pid.to_string(), "/T", "/F"])
                        .creation_flags(0x08000000)
                        .output();
                }
            }
            if let Ok(mut child) = session.child.lock() {
                let _ = child.kill();
            }
            true
        } else {
            false
        }
    }

    pub async fn get_live_terms(&self) -> Vec<(String, String, bool)> {
        let map = self.sessions.read().await;
        map.values()
            .map(|s| {
                (
                    s.id.clone(),
                    s.cwd.clone(),
                    s.alive.load(Ordering::SeqCst),
                )
            })
            .collect()
    }
}
