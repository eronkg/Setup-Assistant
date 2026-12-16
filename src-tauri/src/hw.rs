use std::{fs, thread};
use sysinfo::{Components, Disks, System, MINIMUM_CPU_UPDATE_INTERVAL};

#[derive(serde::Serialize)]
pub struct Disk { mount: String, total: u64, free: u64 }
#[derive(serde::Serialize)]
pub struct Temp { label: String, celsius: f32 }
#[derive(serde::Serialize)]
pub struct Hw {
    cpu: String, cpu_use: f32, mem_total: u64, mem_used: u64,
    gpu: Option<String>, gpu_use: Option<f32>, battery: Option<f32>,
    disks: Vec<Disk>, temps: Vec<Temp>,
}

fn read(path: impl AsRef<std::path::Path>) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

fn powershell(script: &str) -> Option<String> {
    let out = crate::apps::cmd("powershell").args(["-NoProfile", "-Command", script]).output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string()).filter(|s| !s.is_empty())
}

fn battery() -> Option<f32> {
    if !cfg!(windows) {
        return (0..3).find_map(|i| read(format!("/sys/class/power_supply/BAT{i}/capacity"))).and_then(|v| v.parse().ok());
    }
    // Consultar o PowerShell é caro: guarda o valor por 60 s.
    static CACHE: std::sync::Mutex<Option<(std::time::Instant, Option<f32>)>> = std::sync::Mutex::new(None);
    let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, v)) = *c { if at.elapsed().as_secs() < 60 { return v; } }
    let v = powershell("(Get-CimInstance Win32_Battery | Select-Object -First 1).EstimatedChargeRemaining").and_then(|s| s.parse().ok());
    *c = Some((std::time::Instant::now(), v));
    v
}

/// Nome da placa de vídeo (no Linux, também o uso, quando o driver informa).
fn gpu() -> (Option<String>, Option<f32>) {
    if cfg!(windows) {
        static NAME: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
        let name = NAME.get_or_init(|| powershell("(Get-CimInstance Win32_VideoController).Name -join ' + '"));
        return (name.clone(), None);
    }
    for i in 0..8 {
        let dir = format!("/sys/class/drm/card{i}/device");
        let Some(vendor) = read(format!("{dir}/vendor")) else { continue };
        let brand = match vendor.as_str() { "0x1002" => "AMD", "0x10de" => "NVIDIA", "0x8086" => "Intel", _ => "Placa de vídeo" };
        let slot = fs::canonicalize(&dir).ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()));
        let name = slot.and_then(|s| std::process::Command::new("lspci").args(["-mm", "-s", &s]).output().ok())
            .and_then(|o| String::from_utf8_lossy(&o.stdout).split('"').nth(5).map(String::from));
        let usage = read(format!("{dir}/gpu_busy_percent")).and_then(|v| v.parse().ok());
        return (Some(match name { Some(n) => format!("{brand} {n}"), None => brand.into() }), usage);
    }
    (None, None)
}

/// Somente leitura.
pub fn collect() -> Hw {
    let mut sys = System::new();
    sys.refresh_cpu_all();
    thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL);
    sys.refresh_cpu_all();
    sys.refresh_memory();

    let mut seen = Vec::new();
    let mut disks = Vec::new();
    for d in Disks::new_with_refreshed_list().list() {
        let fs_name = d.file_system().to_string_lossy();
        let key = (d.name().to_os_string(), d.total_space());
        if ["overlay", "composefs", "tmpfs", "squashfs"].iter().any(|f| fs_name.contains(f))
            || d.total_space() < 2_000_000_000 || seen.contains(&key) { continue; }
        seen.push(key);
        disks.push(Disk { mount: d.mount_point().display().to_string(), total: d.total_space(), free: d.available_space() });
    }

    let temps = Components::new_with_refreshed_list().list().iter()
        .filter_map(|c| c.temperature().filter(|t| t.is_finite() && *t > 0.0)
            .map(|celsius| Temp { label: c.label().to_string(), celsius }))
        .collect();
    let (gpu, gpu_use) = gpu();

    Hw {
        cpu: sys.cpus().first().map(|c| c.brand().to_string()).unwrap_or_default(),
        cpu_use: sys.global_cpu_usage(),
        mem_total: sys.total_memory(), mem_used: sys.used_memory(),
        gpu, gpu_use,
        battery: battery(),
        disks, temps,
    }
}
