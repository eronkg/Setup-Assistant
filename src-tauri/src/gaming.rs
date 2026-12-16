use crate::apps::{cmd, in_path};
use std::{fs, path::Path};

#[derive(serde::Serialize)]
pub struct Device { kind: String, model: String }
#[derive(serde::Serialize)]
pub struct Tool { name: String, ok: bool }
#[derive(serde::Serialize)]
pub struct Profile { device: Device, recommended: Vec<String>, tips: Vec<String>, tools: Vec<Tool> }

fn dmi(f: &str) -> String {
    fs::read_to_string(format!("/sys/class/dmi/id/{f}")).map(|s| s.trim().to_string()).unwrap_or_default()
}

fn clean(s: String) -> String {
    let l = s.to_lowercase();
    if ["none", "default string", "to be filled", "system product name", "not defined"].iter().any(|p| l.contains(p)) { String::new() } else { s }
}

/// (fabricante, modelo, versão, tipo de chassi, tem bateria). Somente leitura.
fn raw() -> (String, String, String, String, bool) {
    if cfg!(windows) {
        let out = cmd("powershell").args(["-NoProfile", "-Command",
            "$c=Get-CimInstance Win32_ComputerSystem; $e=(Get-CimInstance Win32_SystemEnclosure).ChassisTypes[0]; $b=@(Get-CimInstance Win32_Battery).Count; $c.Manufacturer+'|'+$c.Model+'||'+$e+'|'+$b"])
            .output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
        let f: Vec<&str> = out.split('|').collect();
        let g = |i: usize| f.get(i).map(|s| s.trim().to_string()).unwrap_or_default();
        (g(0), g(1), g(2), g(3), g(4).parse::<u32>().unwrap_or(0) > 0)
    } else {
        let bat = (0..3).any(|i| Path::new(&format!("/sys/class/power_supply/BAT{i}")).exists());
        (dmi("sys_vendor"), dmi("product_name"), dmi("product_version"), dmi("chassis_type"), bat)
    }
}

pub fn device() -> Device {
    let (vendor, name, version, chassis, battery) = raw();
    let all = format!("{vendor} {name} {version}").to_lowercase();
    let known = ["legion go", "83e1", "83l3", "83n6", "83q2", "83q3", "steam deck", "rog ally", "rc71l", "rc72la", "msi claw"];
    let handheld = known.iter().any(|k| all.contains(k)) || vendor.to_lowercase().contains("valve") || chassis == "11";
    let laptop = battery || ["8", "9", "10", "14", "30", "31", "32"].contains(&chassis.as_str());
    let kind = if handheld { "handheld" } else if laptop { "laptop" } else { "desktop" };
    let (ver, name) = (clean(version), clean(name));
    let model = if !ver.is_empty() && ver.len() < 40 { ver } else if !name.is_empty() { name } else { "Não disponível".into() };
    Device { kind: kind.into(), model }
}

pub fn profile() -> Profile {
    let device = device();
    let linux = !cfg!(windows);
    let handheld = device.kind == "handheld";
    let ids: &[&str] = if !linux { &["steam", "epic", "gog", "ubisoft", "ea", "discord"] }
        else if handheld { &["steam", "heroic", "protonupqt"] }
        else { &["steam", "heroic", "lutris", "bottles", "protonupqt", "discord"] };
    let release = fs::read_to_string("/etc/os-release").unwrap_or_default().to_lowercase();

    let mut tips = Vec::new();
    if handheld {
        tips.push("Portátil detectado: a interface usa botões maiores e o menu começa recolhido.".to_string());
        tips.push("Limitar o FPS e a potência (TDP) dos jogos aumenta bastante a duração da bateria.".into());
    } else if device.kind == "laptop" {
        tips.push("Notebook detectado: jogue na tomada e use o perfil de energia de alto desempenho para render mais.".into());
    } else {
        tips.push("O MangoHud mostra FPS e temperatura durante o jogo.".into());
    }
    if linux {
        tips.push("O Proton-GE (instalado pelo ProtonUp-Qt) costuma melhorar a compatibilidade de jogos do Windows.".into());
        if release.contains("bazzite") { tips.push("O Bazzite costuma já trazer Steam, Gamescope e MangoHud, por isso eles podem aparecer como encontrados.".into()); }
    } else {
        tips.push("Confira se o Modo de Jogo está ativado em Configurações > Jogos.".into());
        if device.model.to_lowercase().contains("legion") && handheld { tips.push("No Legion Go com Windows, o app Legion Space (site da Lenovo) gerencia controles e perfis de energia.".into()); }
    }

    let mut tools = Vec::new();
    if linux {
        tools.push(Tool { name: "Gamescope".into(), ok: in_path("gamescope") });
        tools.push(Tool { name: "MangoHud".into(), ok: in_path("mangohud") });
        let decky = std::env::var("HOME").map_or(false, |h| Path::new(&h).join("homebrew").exists());
        tools.push(Tool { name: "Decky Loader".into(), ok: decky });
    }
    Profile { device, recommended: ids.iter().map(|s| s.to_string()).collect(), tips, tools }
}
