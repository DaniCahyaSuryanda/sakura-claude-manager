use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon, TrayIcon, TrayIconBuilder, TrayIconEvent,
};

pub fn generate_sakura_icon() -> Icon {
    let width = 32u32;
    let height = 32u32;
    let mut rgba = vec![0u8; (width * height * 4) as usize];

    for y in 0..height {
        for x in 0..width {
            let dx = x as f32 - 16.0;
            let dy = y as f32 - 16.0;
            let dist = (dx * dx + dy * dy).sqrt();
            let idx = ((y * width + x) * 4) as usize;

            if dist <= 13.0 {
                let angle = dy.atan2(dx);
                let petal = (angle * 5.0).cos();
                if dist <= 8.0 + 4.5 * petal.abs() {
                    if dist <= 3.5 {
                        rgba[idx] = 245;     // R
                        rgba[idx + 1] = 158; // G
                        rgba[idx + 2] = 11;  // B
                        rgba[idx + 3] = 255; // A
                    } else {
                        rgba[idx] = 255;     // R
                        rgba[idx + 1] = 107; // G
                        rgba[idx + 2] = 135; // B
                        rgba[idx + 3] = 255; // A
                    }
                }
            }
        }
    }

    Icon::from_rgba(rgba, width, height).unwrap()
}

pub struct TrayHandle {
    _tray: TrayIcon,
}

pub fn setup_tray(port: u16) -> (TrayHandle, Arc<AtomicBool>) {
    let icon = generate_sakura_icon();
    let menu = Menu::new();

    let item_open = MenuItem::new("Buka Dashboard SCM", true, None);
    let item_status = MenuItem::new(format!("Status: Aktif (Port {})", port), false, None);
    let item_exit = MenuItem::new("Keluar (Stop SCM)", true, None);

    let _ = menu.append(&item_open);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&item_status);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&item_exit);

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip(format!("Sakura Claude Manager (Rust)\nhttp://127.0.0.1:{}", port))
        .with_icon(icon)
        .build()
        .expect("Gagal membuat System Tray Icon");

    let running = Arc::new(AtomicBool::new(true));

    let open_id = item_open.id().clone();
    let exit_id = item_exit.id().clone();
    let url = format!("http://127.0.0.1:{}", port);

    // Event listener thread for tray interactions
    std::thread::spawn(move || {
        let menu_channel = MenuEvent::receiver();
        let tray_channel = TrayIconEvent::receiver();

        loop {
            // Check tray icon events (e.g. left click on tray)
            if let Ok(event) = tray_channel.try_recv() {
                if let TrayIconEvent::Click { button, .. } = event {
                    if button == tray_icon::MouseButton::Left {
                        let _ = open::that(&url);
                    }
                }
            }

            // Check context menu events
            if let Ok(event) = menu_channel.try_recv() {
                if event.id == open_id {
                    let _ = open::that(&url);
                } else if event.id == exit_id {
                    std::process::exit(0);
                }
            }

            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    });

    (TrayHandle { _tray: tray }, running)
}
