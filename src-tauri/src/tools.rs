// Ferramentas de jogos e de sistema. Lista fixa: a interface só envia o id.
use crate::apps::{cmd, in_path};
use std::{fs, path::{Path, PathBuf}, time::Duration};

#[derive(serde::Serialize)]
pub struct Tool { id: &'static str, group: &'static str, name: &'static str, desc: &'static str }

fn t(id: &'static str, group: &'static str, name: &'static str, desc: &'static str) -> Tool { Tool { id, group, name, desc } }

pub fn list() -> Vec<Tool> {
    // Os itens "setup" só aparecem na tela "Configurar meu PC".
    let linux = !cfg!(windows);
    let mut v = vec![
        t("steam", "game", "Espaço da Steam", "Mostra quanto cada jogo ocupa."),
        t("backup", "game", "Backup de saves", "Copia os saves da Steam para um arquivo. Alguns jogos salvam em outro lugar."),
        t("clean", "system", "Limpar temporários", if linux { "Apaga as miniaturas em cache." } else { "Apaga temporários com mais de 1 dia." }),
        t("reboot", "system", "Reiniciar o computador", "Salve seu trabalho antes."),
    ];
    if linux {
        v.push(t("decky", "game", "Decky Loader", "Abre o site oficial com o instalador."));
        v.push(t("protonge", "game", "Instalar Proton-GE", "Baixa a última versão, confere e instala. Reinicie a Steam depois."));
        v.push(t("gamemode", "game", "Adicionar ao Modo Jogo", "Coloca o Setup Assistant na biblioteca da Steam."));
        if in_path("rpm-ostree") { v.push(t("rollback", "system", "Voltar versão anterior", "Volta ao sistema anterior no próximo início.")); }
    } else {
        v.push(t("restore", "system", "Ponto de restauração", "Pede permissão de administrador. A Proteção do Sistema precisa estar ativada."));
    }
    let mut setup = vec!["power", "undo-power"];
    if linux { setup.extend(["dark", "undo-dark"]); }
    else { setup.extend(["gameon", "undo-gameon", "privacy", "undo-privacy", "undo-ext", "undo-dark"]); }
    v.extend(setup.into_iter().map(|id| t(id, "setup", id, "")));
    if !linux {
        v.push(t("ext", "tweak", "Mostrar extensões", "Exibe .exe, .txt etc. Vale ao reabrir o Explorador."));
        v.push(t("dark", "tweak", "Tema escuro", "Ativa o modo escuro no Windows e nos apps."));
        v.extend(BLOAT.iter().map(|&(id, name, _)| t(id, "bloat", name, "App que vem com o Windows.")));
    }
    v
}

const BLOAT: &[(&str, &str, &str)] = &[
    ("rm-news", "Notícias", "Microsoft.BingNews"), ("rm-weather", "Clima", "Microsoft.BingWeather"),
    ("rm-clipchamp", "Clipchamp", "Clipchamp.Clipchamp"), ("rm-solitaire", "Paciência", "Microsoft.MicrosoftSolitaireCollection"),
    ("rm-help", "Obter Ajuda", "Microsoft.GetHelp"), ("rm-feedback", "Hub de Comentários", "Microsoft.WindowsFeedbackHub"),
];

/// Versão mais nova publicada no GitHub, se houver.
pub fn new_version() -> Option<String> {
    let out = cmd("curl").args(["-sfL", "--max-time", "8", "https://api.github.com/repos/eronkg/Setup-Assistant/releases/latest"]).output().ok()?;
    let json = String::from_utf8_lossy(&out.stdout).into_owned();
    let tag = json.split("\"tag_name\"").nth(1)?.split('"').nth(1)?.to_string();
    let parse = |v: &str| v.trim_start_matches('v').split('.').map(|n| n.parse().unwrap_or(0)).collect::<Vec<u32>>();
    (parse(&tag) > parse(env!("CARGO_PKG_VERSION"))).then_some(tag)
}

fn home() -> PathBuf { std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).unwrap_or_default() }

fn steam() -> Result<PathBuf, String> {
    let options = if cfg!(windows) { vec![PathBuf::from("C:\\Program Files (x86)\\Steam")] }
        else { vec![home().join(".local/share/Steam"), home().join(".var/app/com.valvesoftware.Steam/.local/share/Steam")] };
    options.into_iter().find(|p| p.join("steamapps").is_dir()).ok_or("Não encontrei a Steam.".into())
}

fn value<'a>(text: &'a str, key: &'a str) -> impl Iterator<Item = &'a str> {
    text.lines().filter_map(move |l| { let p: Vec<&str> = l.split('"').collect(); (p.len() > 3 && p[1] == key).then(|| p[3]) })
}

fn libraries(root: &Path) -> Vec<PathBuf> {
    let text = fs::read_to_string(root.join("steamapps/libraryfolders.vdf")).unwrap_or_default();
    let v: Vec<PathBuf> = value(&text, "path").map(|p| PathBuf::from(p.replace("\\\\", "\\"))).collect();
    if v.is_empty() { vec![root.to_path_buf()] } else { v }
}

fn gb(b: u64) -> String { format!("{:.1} GB", b as f64 / 1073741824.0) }

fn steam_space() -> Result<String, String> {
    let mut out = String::new();
    for lib in libraries(&steam()?) {
        let mut games: Vec<(u64, String)> = fs::read_dir(lib.join("steamapps")).into_iter().flatten().flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("appmanifest_"))
            .filter_map(|e| {
                let s = fs::read_to_string(e.path()).ok()?;
                let size = value(&s, "SizeOnDisk").next()?.parse().ok()?;
                let name = value(&s, "name").next()?.to_string();
                Some((size, name))
            }).collect();
        games.sort_by(|a, b| b.cmp(a));
        out += &format!("{} — total {}\n", lib.display(), gb(games.iter().map(|g| g.0).sum()));
        for (size, name) in games { out += &format!("  {}  {name}\n", gb(size)); }
    }
    Ok(out)
}

fn backup() -> Result<String, String> {
    let root = steam()?;
    let mut paths = vec![root.join("userdata")];
    if cfg!(windows) {
        paths.extend([home().join("Saved Games"), home().join("Documents\\My Games")]);
    } else {
        for lib in libraries(&root) {
            for game in fs::read_dir(lib.join("steamapps/compatdata")).into_iter().flatten().flatten() {
                let user = game.path().join("pfx/drive_c/users/steamuser");
                paths.extend(["Documents", "Saved Games", "AppData/Roaming", "AppData/LocalLow"].map(|d| user.join(d)));
            }
        }
    }
    paths.retain(|p| p.is_dir() && !p.is_symlink());
    if paths.is_empty() { return Err("Não encontrei saves.".into()); }
    let dir = home().join("SetupAssistant-backups");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stamp = std::time::UNIX_EPOCH.elapsed().map(|d| d.as_secs()).unwrap_or(0);
    let file = dir.join(format!("saves-{stamp}.tar.gz"));
    let status = cmd("tar").arg("-czf").arg(&file).args(&paths).status().map_err(|e| e.to_string())?;
    if !status.success() { return Err(format!("O backup ficou incompleto: {}", file.display())); }
    Ok(format!("Backup salvo em {}", file.display()))
}

fn proton() -> Result<String, String> {
    let dir = steam()?.join("compatibilitytools.d");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let api = "https://api.github.com/repos/GloriousEggroll/proton-ge-custom/releases/latest";
    let out = cmd("curl").args(["-sfL", api]).output().map_err(|e| e.to_string())?;
    let json = String::from_utf8_lossy(&out.stdout).into_owned();
    // Só o pacote x86_64: o nome começa com GE-Proton e não indica ARM.
    let url = |end: &str| json.split('"').find(|p| p.starts_with("https://github.com/") && p.ends_with(end) && !p.contains("aarch64") && !p.contains("arm64"))
        .ok_or("Não consegui consultar o GitHub. Tente mais tarde.");
    let (pack, sum) = (url(".tar.gz")?, url(".sha512sum")?);
    let tmp = home().join(".cache/setup-assistant-proton");
    fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let ok = |c: &mut std::process::Command| c.status().map_or(false, |s| s.success());
    let name = pack.rsplit('/').next().unwrap_or_default();
    let result = if !ok(cmd("curl").current_dir(&tmp).args(["-sfL", "-O", pack, "-O", sum])) { Err("Falha no download.".to_string()) }
        else if !ok(cmd("sha512sum").current_dir(&tmp).args(["-c", sum.rsplit('/').next().unwrap_or_default()])) { Err("O arquivo não passou na verificação.".into()) }
        else if !ok(cmd("tar").arg("-xzf").arg(tmp.join(name)).arg("-C").arg(&dir)) { Err("Falha ao extrair.".into()) }
        else { Ok(format!("{} instalado. Reinicie a Steam.", name.trim_end_matches(".tar.gz"))) };
    let _ = fs::remove_dir_all(&tmp);
    result
}

/// Apaga arquivos antigos sem seguir links. Retorna os bytes liberados (ou que seriam).
fn sweep(dir: &Path, age: Duration, delete: bool) -> u64 {
    fs::read_dir(dir).into_iter().flatten().flatten().map(|e| {
        let Ok(m) = e.path().symlink_metadata() else { return 0 };
        if m.is_dir() { return sweep(&e.path(), age, delete); }
        let old = m.modified().ok().and_then(|t| t.elapsed().ok()).map_or(false, |a| a >= age);
        if m.is_file() && old && (!delete || fs::remove_file(e.path()).is_ok()) { m.len() } else { 0 }
    }).sum()
}

fn clean(delete: bool) -> u64 {
    if cfg!(windows) { sweep(&std::env::temp_dir(), Duration::from_secs(86400), delete) }
    else { sweep(&home().join(".cache/thumbnails"), Duration::ZERO, delete) }
}

/// Texto mostrado antes de confirmar.
pub fn preview(id: &str) -> String {
    if id == "clean" { format!("Serão liberados cerca de {:.1} MB.", clean(false) as f64 / 1048576.0) } else { "Confirma?".into() }
}

fn simple(program: &str, args: &[&str], done: &str) -> Result<String, String> {
    let out = cmd(program).args(args).output().map_err(|e| format!("Não foi possível executar {program}: {e}"))?;
    if out.status.success() { Ok(done.into()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
}

pub fn run(id: &str) -> Result<String, String> {
    if !list().iter().any(|t| t.id == id) { return Err("Ferramenta indisponível".into()); }
    if let Some(&(_, name, package)) = BLOAT.iter().find(|b| b.0 == id) {
        let script = format!("$p = Get-AppxPackage {package}; if (-not $p) {{ exit 3 }}; $p | Remove-AppxPackage -ErrorAction Stop");
        return simple("powershell", &["-NoProfile", "-Command", &script], &format!("{name} removido."))
            .map_err(|e| if e.is_empty() { "Esse app não está instalado.".into() } else { e });
    }
    let reg = |key: &str, value: &str, data: &str| simple("reg", &["add", key, "/v", value, "/t", "REG_DWORD", "/d", data, "/f"], "Aplicado.");
    match id {
        "power" | "undo-power" => {
            let on = id == "power";
            if cfg!(windows) { simple("powercfg", &["/setactive", if on { "SCHEME_MIN" } else { "SCHEME_BALANCED" }], "Plano de energia aplicado.") }
            else { simple("powerprofilesctl", &["set", if on { "performance" } else { "balanced" }], "Perfil de energia aplicado.") }
        }
        "dark" | "undo-dark" => {
            if !cfg!(windows) {
                return simple("plasma-apply-colorscheme", &[if id == "dark" { "BreezeDark" } else { "BreezeLight" }], "Tema aplicado.");
            }
            let key = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";
            let light = if id == "dark" { "0" } else { "1" };
            reg(key, "AppsUseLightTheme", light)?;
            reg(key, "SystemUsesLightTheme", light)
        }
        "ext" | "undo-ext" => reg("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "HideFileExt", if id == "ext" { "0" } else { "1" }),
        "gameon" | "undo-gameon" => reg("HKCU\\Software\\Microsoft\\GameBar", "AutoGameModeEnabled", if id == "gameon" { "1" } else { "0" }),
        "privacy" | "undo-privacy" => reg("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\AdvertisingInfo", "Enabled", if id == "privacy" { "0" } else { "1" }),
        "steam" => steam_space(),
        "backup" => backup(),
        "protonge" => proton(),
        "clean" => Ok(format!("{:.1} MB liberados.", clean(true) as f64 / 1048576.0)),
        "decky" => simple("xdg-open", &["https://decky.xyz"], "Site aberto no navegador."),
        "gamemode" => {
            let app = std::env::var("APPIMAGE").map_err(|_| "Abra o app pelo arquivo .AppImage, num local definitivo.")?;
            simple("steamos-add-to-steam", &[&app], "Adicionado. Procure em jogos não Steam.")
        }
        "rollback" => simple("rpm-ostree", &["rollback"], "Pronto. Reinicie para voltar à versão anterior."),
        "restore" => simple("powershell", &["-NoProfile", "-Command",
            "$p = Start-Process powershell -Verb RunAs -Wait -PassThru -ArgumentList '-NoProfile -Command \"try { Checkpoint-Computer -Description SetupAssistant -ErrorAction Stop -WarningAction Stop } catch { exit 1 }\"'; exit $p.ExitCode"],
            "Ponto de restauração criado."),
        "reboot" => if cfg!(windows) { simple("shutdown", &["/r", "/t", "5"], "Reiniciando…") } else { simple("systemctl", &["reboot"], "Reiniciando…") },
        _ => Err("Ferramenta desconhecida".into()),
    }
}

fn history_file() -> PathBuf {
    let base = if cfg!(windows) { std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(home) } else { home().join(".local/share") };
    base.join("setup-assistant/historico.log")
}

pub fn record(what: &str, error: Option<&str>) {
    use std::io::Write;
    let file = history_file();
    let secs = std::time::UNIX_EPOCH.elapsed().map(|d| d.as_secs()).unwrap_or(0);
    let result = error.map_or("ok".to_string(), |e| format!("ERRO: {}", e.replace('\n', " ")));
    let written = file.parent().map_or(Ok(()), fs::create_dir_all)
        .and_then(|_| fs::OpenOptions::new().create(true).append(true).open(&file))
        .and_then(|mut f| writeln!(f, "{secs}|{what}|{result}"));
    if let Err(e) = written { eprintln!("histórico: {e}"); }
}

pub fn history() -> Vec<String> {
    fs::read_to_string(history_file()).unwrap_or_default().lines().rev().take(50).map(String::from).collect()
}
