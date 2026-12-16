#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod apps;
mod gaming;
mod hw;
use sysinfo::System;

#[derive(serde::Serialize)]
struct Sys { name: String, version: String, arch: String, desktop: String, detected: String }

/// Somente leitura: identifica o sistema em execução.
#[tauri::command]
fn system_info() -> Sys {
    let unknown = || "Não disponível".to_string();
    let name = System::long_os_version().unwrap_or_else(unknown);
    let release = std::fs::read_to_string("/etc/os-release").unwrap_or_default().to_lowercase();
    let detected = if cfg!(windows) {
        if name.contains("Windows 11") { "Windows 11".into() }
        else if name.contains("Windows 10") { "Windows 10".into() }
        else { name.clone() }
    } else if release.contains("bazzite") {
        "Bazzite".into()
    } else {
        match System::distribution_id().as_str() {
            "fedora" => "Fedora".into(),
            "ubuntu" => "Ubuntu".into(),
            "debian" => "Debian".into(),
            other => other.to_string(),
        }
    };
    Sys {
        name,
        version: System::os_version().unwrap_or_else(unknown),
        arch: std::env::consts::ARCH.into(),
        desktop: if cfg!(windows) { "Área de trabalho do Windows".into() }
                 else { std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| unknown()) },
        detected,
    }
}

#[tauri::command]
async fn hardware() -> hw::Hw {
    hw::collect()
}

#[tauri::command]
async fn apps_list() -> Vec<apps::AppInfo> {
    apps::list()
}

#[tauri::command]
async fn install_app(id: String) -> Result<(), String> {
    apps::install(&id)
}

#[tauri::command]
async fn device_info() -> gaming::Device {
    gaming::device()
}

#[tauri::command]
async fn gaming_profile() -> gaming::Profile {
    gaming::profile()
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            // Windows: fundo desfocado real (Mica no 11, acrílico no 10).
            #[cfg(windows)]
            {
                use tauri::Manager;
                use window_vibrancy::{apply_acrylic, apply_mica};
                if let Some(w) = app.get_webview_window("main") {
                    let _ = apply_mica(&w, None).or_else(|_| apply_acrylic(&w, Some((20, 22, 21, 90))));
                }
            }
            let _ = app;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![system_info, hardware, apps_list, install_app, device_info, gaming_profile])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Setup Assistant");
}
