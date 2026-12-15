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

/// Linux: lê a placa de vídeo em /sys. Em outros sistemas retorna vazio.
fn gpu() -> (Option<String>, Option<f32>) {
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
        battery: (0..3).find_map(|i| read(format!("/sys/class/power_supply/BAT{i}/capacity"))).and_then(|v| v.parse().ok()),
        disks, temps,
    }
}
