// Somente leitura: saúde da bateria e dos discos.
use crate::apps::cmd;

#[derive(serde::Serialize)]
pub struct Drive { name: String, ok: Option<bool> }
#[derive(serde::Serialize)]
pub struct Health { battery: Option<f64>, drives: Vec<Drive> }

fn run(program: &str, args: &[&str]) -> String {
    cmd(program).args(args).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

/// Capacidade atual em relação à de fábrica, em %.
fn battery() -> Option<f64> {
    let (full, design) = if cfg!(windows) {
        let file = std::env::temp_dir().join(format!("sa-battery-{}.xml", std::process::id()));
        let _ = cmd("powercfg").args(["/batteryreport", "/xml", "/output"]).arg(&file).output();
        let xml = std::fs::read_to_string(&file).unwrap_or_default();
        let _ = std::fs::remove_file(&file);
        let tag = |t: &str| xml.split(&format!("<{t}>")).nth(1)?.split('<').next()?.trim().parse::<f64>().ok();
        (tag("FullChargeCapacity")?, tag("DesignCapacity")?)
    } else {
        std::fs::read_dir("/sys/class/power_supply").ok()?.flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("BAT"))
            .find_map(|e| ["energy", "charge"].iter().find_map(|k| {
                let num = |f: String| std::fs::read_to_string(e.path().join(f)).ok()?.trim().parse::<f64>().ok();
                Some((num(format!("{k}_full"))?, num(format!("{k}_full_design"))?))
            }))?
    };
    (design > 0.0).then(|| (full / design * 100.0).min(100.0))
}

fn drives() -> Vec<Drive> {
    if cfg!(windows) {
        return run("powershell", &["-NoProfile", "-Command", "Get-PhysicalDisk | ForEach-Object { \"$($_.FriendlyName)|$($_.HealthStatus)\" }"])
            .lines().filter_map(|l| l.trim().split_once('|'))
            .map(|(n, s)| Drive { name: n.into(), ok: match s { "Healthy" => Some(true), "Warning" | "Unhealthy" => Some(false), _ => None } })
            .collect();
    }
    // udisks entrega o estado SMART sem pedir senha.
    run("udisksctl", &["dump"]).split("\n\n").filter_map(|block| {
        let get = |key: &str| block.lines().find_map(|l| l.trim().strip_prefix(key).map(|v| v.trim().to_string()));
        if !block.starts_with("/org/freedesktop/UDisks2/drives/") { return None; }
        let name = get("Model:").filter(|m| !m.is_empty())?;
        let ok = get("SmartCriticalWarning:").map(|w| w.is_empty())
            .or_else(|| get("SmartFailing:").map(|f| f == "false"));
        Some(Drive { name, ok })
    }).collect()
}

pub fn collect() -> Health { Health { battery: battery(), drives: drives() } }
