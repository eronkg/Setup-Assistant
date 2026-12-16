#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod apps;
mod gaming;
mod hw;
mod tools;
mod health;
mod maintenance;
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

// Chamadas demoradas vão para uma thread de bloqueio, sem travar os outros comandos.
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())
}

// Só uma instalação ou manutenção por vez.
static BUSY: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[tauri::command]
async fn hardware() -> Result<hw::Hw, String> { blocking(hw::collect).await }
#[tauri::command]
async fn apps_list() -> Result<Vec<apps::AppInfo>, String> { blocking(apps::list).await }
#[tauri::command]
async fn app_action(app: tauri::AppHandle, id: String, action: String) -> Result<(), String> {
    use tauri::Emitter;
    blocking(move || {
        let _g = BUSY.lock().unwrap_or_else(|e| e.into_inner());
        let r = apps::action(&id, &action, &|line| { let _ = app.emit("progress", line); });
        tools::record(&format!("{action} {id}"), r.as_ref().err().map(String::as_str));
        r
    }).await?
}
#[tauri::command]
async fn app_updates() -> Result<Vec<String>, String> { blocking(apps::updates).await }
#[tauri::command]
async fn open_app(id: String) -> Result<(), String> { blocking(move || apps::open(&id)).await? }
#[tauri::command]
async fn app_size(id: String) -> Result<Option<String>, String> { blocking(move || apps::size(&id)).await }
#[tauri::command]
async fn health() -> Result<health::Health, String> { blocking(health::collect).await }
#[tauri::command]
fn tools_list() -> Vec<tools::Tool> { tools::list() }
#[tauri::command]
fn history() -> Vec<String> { tools::history() }
#[tauri::command]
async fn tool_preview(id: String) -> Result<String, String> { blocking(move || tools::preview(&id)).await }
#[tauri::command]
async fn tool_run(id: String) -> Result<String, String> {
    blocking(move || {
        let _g = BUSY.lock().unwrap_or_else(|e| e.into_inner());
        let r = tools::run(&id);
        tools::record(&id, r.as_ref().err().map(String::as_str));
        r
    }).await?
}
#[tauri::command]
async fn new_version() -> Result<Option<String>, String> { blocking(tools::new_version).await }
#[tauri::command]
fn tasks_list() -> Vec<maintenance::Task> { maintenance::list() }
#[tauri::command]
async fn run_task(id: String) -> Result<String, String> {
    blocking(move || { let _g = BUSY.lock().unwrap_or_else(|e| e.into_inner()); let r = maintenance::run(&id);
        tools::record(&id, r.as_ref().err().map(String::as_str));
        r
    }).await?
}
#[tauri::command]
async fn device_info() -> Result<gaming::Device, String> { blocking(gaming::device).await }
#[tauri::command]
async fn gaming_profile() -> Result<gaming::Profile, String> { blocking(gaming::profile).await }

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
        .invoke_handler(tauri::generate_handler![system_info, hardware, apps_list, new_version, tools_list, history, tool_preview, tool_run, health, app_action, app_updates, open_app, app_size, tasks_list, run_task, device_info, gaming_profile])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Setup Assistant");
}
