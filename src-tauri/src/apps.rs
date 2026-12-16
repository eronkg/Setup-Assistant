use std::process::Command;

struct Def { id: String, name: String, desc: String, cat: String,
             flatpak: Option<String>, winget: Option<String>, logo: Option<String>, bin: Option<String> }

// Catálogo fixo (catalog.tsv): o app só instala o que está nessa lista.
fn catalog() -> Vec<Def> {
    let opt = |s: &str| if s.is_empty() || s == "-" { None } else { Some(s.to_string()) };
    include_str!("catalog.tsv").lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let f: Vec<&str> = l.split('|').map(str::trim).collect();
            (f.len() == 7 || f.len() == 8).then(|| Def { id: f[0].into(), name: f[1].into(), desc: f[2].into(), cat: f[3].into(),
                flatpak: opt(f[4]), winget: opt(f[5]), logo: opt(f[6]), bin: f.get(7).and_then(|b| opt(b)) })
        }).collect()
}

#[derive(serde::Serialize)]
pub struct AppInfo { id: String, name: String, desc: String, category: String,
                     available: bool, installed: bool, command: String, logo: Option<String> }

fn target(d: &Def) -> Option<String> { if cfg!(windows) { d.winget.clone() } else { d.flatpak.clone() } }

pub(crate) fn in_path(bin: &str) -> bool {
    std::env::var_os("PATH").map_or(false, |p| std::env::split_paths(&p).any(|d| d.join(bin).is_file()))
}

pub(crate) fn cmd(program: &str) -> Command {
    let mut c = Command::new(program);
    c.env_remove("LD_LIBRARY_PATH"); // o AppImage não deve interferir no flatpak
    #[cfg(windows)]
    { use std::os::windows::process::CommandExt; c.creation_flags(0x08000000); }
    c
}

/// "gh:dono/repo:app.id" -> (repo, app.id)
fn github(t: &str) -> Option<(&str, &str)> { t.strip_prefix("gh:")?.split_once(':') }

/// Baixa o pacote Flatpak da última versão publicada no GitHub e instala.
fn install_release(repo: &str) -> Result<std::process::Output, String> {
    let api = format!("https://api.github.com/repos/{repo}/releases/latest");
    let json = cmd("curl").args(["-sfL", &api]).output().map_err(|e| format!("Falta o curl: {e}"))?;
    let json = String::from_utf8_lossy(&json.stdout).into_owned();
    let suffix = format!("linux-{}.flatpak", std::env::consts::ARCH);
    let url = json.split('"').find(|p| p.starts_with("https://github.com/") && p.ends_with(&suffix))
        .ok_or("Não encontrei o pacote no GitHub (sem internet ou limite de consultas). Tente mais tarde.")?;
    let file = std::env::temp_dir().join(format!("setup-assistant-{}.flatpak", std::process::id()));
    let ok = cmd("curl").args(["-sfL", "-o"]).arg(&file).arg(url).status().map_or(false, |s| s.success());
    if !ok { return Err("Falha ao baixar o pacote.".into()); }
    let out = cmd("flatpak").args(["install", "--user", "-y", "--noninteractive"]).arg(&file).output();
    let _ = std::fs::remove_file(&file);
    out.map_err(|e| e.to_string())
}

fn command_text(t: &str) -> String {
    if let Some((repo, _)) = github(t) { return format!("Flatpak da última versão em github.com/{repo}"); }
    if cfg!(windows) { format!("winget install --id {t} -e --silent") }
    else { format!("flatpak install --user -y flathub {t}") }
}

/// IDs instalados. No Windows usa o JSON do `winget export`, que não corta nomes longos.
fn installed_ids() -> Vec<String> {
    if !cfg!(windows) {
        return cmd("flatpak").args(["list", "--app", "--columns=application"]).output()
            .map(|o| String::from_utf8_lossy(&o.stdout).lines().map(|l| l.trim().to_string()).collect())
            .unwrap_or_default();
    }
    let file = std::env::temp_dir().join(format!("setup-assistant-{}.json", std::process::id()));
    let _ = cmd("winget").arg("export").arg("-o").arg(&file).arg("--accept-source-agreements").output();
    let json = std::fs::read_to_string(&file).unwrap_or_default();
    let _ = std::fs::remove_file(&file);
    json.split("\"PackageIdentifier\"").skip(1)
        .filter_map(|p| p.split('"').nth(1).map(String::from)).collect()
}

/// Somente leitura: lista o catálogo e o que já está instalado.
pub fn list() -> Vec<AppInfo> {
    let text = installed_ids();
    catalog().iter().map(|d| {
        let t = target(d);
        AppInfo {
            id: d.id.clone(), name: d.name.clone(), desc: d.desc.clone(), category: d.cat.clone(), logo: d.logo.clone(),
            available: t.is_some(),
            installed: t.as_deref().map_or(false, |t| { let t = github(t).map_or(t, |g| g.1); text.iter().any(|i| i.eq_ignore_ascii_case(t)) })
                || (!cfg!(windows) && d.bin.as_deref().map_or(false, in_path)),
            command: t.as_deref().map(command_text).unwrap_or_default(),
        }
    }).collect()
}

/// Instala um item do catálogo. O id vem da interface, mas só vale se existir na lista acima.
pub fn install(id: &str) -> Result<(), String> {
    let all = catalog();
    let d = all.iter().find(|d| d.id == id).ok_or("Aplicativo desconhecido")?;
    let t = target(d).ok_or("Indisponível neste sistema")?;
    let t = t.as_str();
    let manager = if cfg!(windows) { "winget" } else { "flatpak" };
    if cmd(manager).arg("--version").output().is_err() {
        return Err(format!("O {manager} não está instalado. Instale-o e tente de novo."));
    }
    let out = if cfg!(windows) {
        cmd("winget").args(["install", "--id", t, "-e", "--silent",
            "--accept-package-agreements", "--accept-source-agreements"]).output()
    } else {
        let _ = cmd("flatpak").args(["remote-add", "--user", "--if-not-exists", "flathub",
            "https://dl.flathub.org/repo/flathub.flatpakrepo"]).output();
        match github(t) {
            Some((repo, _)) => return finish(install_release(repo)?),
            None => cmd("flatpak").args(["install", "--user", "-y", "--noninteractive", "flathub", t]).output(),
        }
    }.map_err(|e| format!("Não foi possível executar o instalador: {e}"))?;
    finish(out)
}

fn finish(out: std::process::Output) -> Result<(), String> {
    if out.status.success() { return Ok(()); }
    let msg = String::from_utf8_lossy(if out.stderr.is_empty() { &out.stdout } else { &out.stderr });
    Err(msg.lines().rev().take(3).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" "))
}
