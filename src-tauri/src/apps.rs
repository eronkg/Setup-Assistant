use std::io::Read;
use std::process::{Command, Stdio};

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
                     available: bool, installed: bool, managed: bool, command: String, logo: Option<String> }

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

type Log<'a> = &'a dyn Fn(&str);

/// Executa e repassa cada linha (ou atualização de barra) para a interface.
fn stream(mut c: Command, log: Log) -> Result<(), String> {
    let mut child = c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
        .map_err(|e| format!("Não foi possível executar: {e}"))?;
    let mut err = child.stderr.take().ok_or("sem saída de erro")?;
    let errors = std::thread::spawn(move || { let mut v = Vec::new(); let _ = err.read_to_end(&mut v); String::from_utf8_lossy(&v).into_owned() });
    let mut tail: Vec<String> = Vec::new();
    let mut line = Vec::new();
    for byte in std::io::BufReader::new(child.stdout.take().ok_or("sem saída")?).bytes() {
        let Ok(b) = byte else { break };
        if b != b'\r' && b != b'\n' { line.push(b); continue; }
        let text = String::from_utf8_lossy(&line).trim().to_string();
        line.clear();
        if text.len() < 3 { continue; }
        log(&text);
        tail.push(text);
        if tail.len() > 3 { tail.remove(0); }
    }
    let ok = child.wait().map_err(|e| e.to_string())?.success();
    let errors = errors.join().unwrap_or_default();
    if ok { Ok(()) } else if errors.trim().is_empty() { Err(tail.join(" ")) } else { Err(errors.trim().to_string()) }
}

/// Baixa o pacote Flatpak da última versão publicada no GitHub e instala.
fn install_release(repo: &str, log: Log) -> Result<(), String> {
    let api = format!("https://api.github.com/repos/{repo}/releases/latest");
    let json = cmd("curl").args(["-sfL", &api]).output().map_err(|e| format!("Falta o curl: {e}"))?;
    let json = String::from_utf8_lossy(&json.stdout).into_owned();
    let suffix = format!("linux-{}.flatpak", std::env::consts::ARCH);
    let url = json.split('"').find(|p| p.starts_with("https://github.com/") && p.ends_with(&suffix))
        .ok_or("Não encontrei o pacote no GitHub (sem internet ou limite de consultas). Tente mais tarde.")?;
    let file = std::env::temp_dir().join(format!("setup-assistant-{}.flatpak", std::process::id()));
    log("Baixando do GitHub…");
    let ok = cmd("curl").args(["-sfL", "-o"]).arg(&file).arg(url).status().map_or(false, |s| s.success());
    if !ok { return Err("Falha ao baixar o pacote.".into()); }
    let mut c = cmd("flatpak");
    c.args(["install", "--user", "-y"]).arg(&file);
    let result = stream(c, log);
    let _ = std::fs::remove_file(&file);
    result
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
            managed: t.as_deref().map_or(false, |t| { let t = github(t).map_or(t, |g| g.1); text.iter().any(|i| i.eq_ignore_ascii_case(t)) }),
            installed: t.as_deref().map_or(false, |t| { let t = github(t).map_or(t, |g| g.1); text.iter().any(|i| i.eq_ignore_ascii_case(t)) })
                || (!cfg!(windows) && d.bin.as_deref().map_or(false, in_path)),
            command: t.as_deref().map(command_text).unwrap_or_default(),
        }
    }).collect()
}

fn find(id: &str) -> Result<(Def, String), String> {
    let d = catalog().into_iter().find(|d| d.id == id).ok_or("Aplicativo desconhecido")?;
    let t = target(&d).ok_or("Indisponível neste sistema")?;
    Ok((d, t))
}

/// install, uninstall ou update. O id só vale se existir no catálogo.
pub fn action(id: &str, action: &str, log: Log) -> Result<(), String> {
    let (_, t) = find(id)?;
    let manager = if cfg!(windows) { "winget" } else { "flatpak" };
    if cmd(manager).arg("--version").output().is_err() {
        return Err(format!("O {manager} não está instalado. Instale-o e tente de novo."));
    }
    let mut c = cmd(manager);
    if cfg!(windows) {
        let verb = match action { "install" => "install", "uninstall" => "uninstall", "update" => "upgrade", _ => return Err("Ação desconhecida".into()) };
        c.args([verb, "--id", &t, "-e", "--silent", "--accept-source-agreements"]);
        if verb != "uninstall" { c.arg("--accept-package-agreements"); }
        return stream(c, log);
    }
    let app = github(&t).map_or(t.as_str(), |g| g.1);
    match action {
        "install" => {
            let _ = cmd("flatpak").args(["remote-add", "--user", "--if-not-exists", "flathub",
                "https://dl.flathub.org/repo/flathub.flatpakrepo"]).output();
            if let Some((repo, _)) = github(&t) { return install_release(repo, log); }
            c.args(["install", "--user", "-y", "flathub", app]);
        }
        "uninstall" => { c.args(["uninstall", "-y", app]); }
        "update" => { c.args(["update", "-y", app]); }
        _ => return Err("Ação desconhecida".into()),
    }
    stream(c, log)
}

/// Ids do catálogo com versão nova.
pub fn updates() -> Vec<String> {
    let out = if cfg!(windows) { cmd("winget").args(["upgrade", "--accept-source-agreements"]).output() }
        else { cmd("flatpak").args(["remote-ls", "--updates", "--app", "--columns=application"]).output() };
    let text = out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    let words: Vec<&str> = text.split_whitespace().collect();
    catalog().into_iter().filter(|d| target(d).map_or(false, |t| {
        let t = github(&t).map_or(t.as_str(), |g| g.1);
        words.iter().any(|w| w.eq_ignore_ascii_case(t))
    })).map(|d| d.id).collect()
}

pub fn open(id: &str) -> Result<(), String> {
    let (d, t) = find(id)?;
    if cfg!(windows) {
        // O nome vai por variável de ambiente, nunca dentro do script.
        let script = "$a = Get-StartApps | Where-Object { $_.Name -like \"*$env:SA_NAME*\" } | Select-Object -First 1; if ($a) { Start-Process \"shell:AppsFolder\\$($a.AppID)\" } else { exit 1 }";
        let ok = cmd("powershell").env("SA_NAME", &d.name).args(["-NoProfile", "-Command", script]).status().map_or(false, |s| s.success());
        return if ok { Ok(()) } else { Err("Não achei o atalho no menu Iniciar.".into()) };
    }
    let app = github(&t).map_or(t.as_str(), |g| g.1);
    let mut c = match d.bin.as_deref().filter(|b| in_path(b)) {
        Some(bin) => cmd(bin),
        None => { let mut c = cmd("flatpak"); c.args(["run", app]); c }
    };
    c.spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Tamanho do download. O winget não informa esse dado.
pub fn size(id: &str) -> Option<String> {
    let (_, t) = find(id).ok()?;
    if cfg!(windows) || github(&t).is_some() { return None; }
    let out = cmd("flatpak").env("LC_ALL", "C.UTF-8").args(["remote-info", "--user", "flathub", &t]).output().ok()?;
    String::from_utf8_lossy(&out.stdout).lines().find_map(|l| l.trim().strip_prefix("Download").map(|v| v.trim_start_matches([' ', ':']).to_string()))
}
