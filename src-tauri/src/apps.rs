use std::process::Command;

struct Def { id: &'static str, name: &'static str, desc: &'static str, cat: &'static str,
             flatpak: Option<&'static str>, winget: Option<&'static str> }

const fn d(id: &'static str, name: &'static str, desc: &'static str, cat: &'static str,
           flatpak: Option<&'static str>, winget: Option<&'static str>) -> Def {
    Def { id, name, desc, cat, flatpak, winget }
}

// Catálogo fixo: o app só instala o que está nesta lista.
const CATALOG: &[Def] = &[
    d("firefox", "Firefox", "Navegador de código aberto", "Navegadores", Some("org.mozilla.firefox"), Some("Mozilla.Firefox")),
    d("brave", "Brave", "Navegador com bloqueio de anúncios", "Navegadores", Some("com.brave.Browser"), Some("Brave.Brave")),
    d("discord", "Discord", "Voz e texto para comunidades", "Comunicação", Some("com.discordapp.Discord"), Some("Discord.Discord")),
    d("telegram", "Telegram", "Mensagens rápidas", "Comunicação", Some("org.telegram.desktop"), Some("Telegram.TelegramDesktop")),
    d("libreoffice", "LibreOffice", "Suíte de escritório completa", "Produtividade", Some("org.libreoffice.LibreOffice"), Some("TheDocumentFoundation.LibreOffice")),
    d("obsidian", "Obsidian", "Notas em Markdown", "Produtividade", Some("md.obsidian.Obsidian"), Some("Obsidian.Obsidian")),
    d("vlc", "VLC", "Player de vídeo e áudio", "Multimídia", Some("org.videolan.VLC"), Some("VideoLAN.VLC")),
    d("obs", "OBS Studio", "Gravação e transmissão", "Multimídia", Some("com.obsproject.Studio"), Some("OBSProject.OBSStudio")),
    d("spotify", "Spotify", "Streaming de música", "Multimídia", Some("com.spotify.Client"), Some("Spotify.Spotify")),
    d("audacity", "Audacity", "Editor de áudio", "Multimídia", Some("org.audacityteam.Audacity"), Some("Audacity.Audacity")),
    d("vscode", "Visual Studio Code", "Editor de código", "Desenvolvimento", Some("com.visualstudio.code"), Some("Microsoft.VisualStudioCode")),
    d("bitwarden", "Bitwarden", "Gerenciador de senhas", "Segurança", Some("com.bitwarden.desktop"), Some("Bitwarden.Bitwarden")),
    d("keepassxc", "KeePassXC", "Cofre de senhas local", "Segurança", Some("org.keepassxc.KeePassXC"), Some("KeePassXCTeam.KeePassXC")),
    d("7zip", "7-Zip", "Compactador de arquivos", "Compactação", None, Some("7zip.7zip")),
    d("qbittorrent", "qBittorrent", "Cliente de torrent", "Utilitários", Some("org.qbittorrent.qBittorrent"), Some("qBittorrent.qBittorrent")),
    d("flatseal", "Flatseal", "Permissões dos apps Flatpak", "Utilitários", Some("com.github.tchx84.Flatseal"), None),
];

#[derive(serde::Serialize)]
pub struct AppInfo { id: String, name: String, desc: String, category: String,
                     available: bool, installed: bool, command: String }

fn target(d: &Def) -> Option<&'static str> { if cfg!(windows) { d.winget } else { d.flatpak } }

fn cmd(program: &str) -> Command {
    let mut c = Command::new(program);
    c.env_remove("LD_LIBRARY_PATH"); // o AppImage não deve interferir no flatpak
    #[cfg(windows)]
    { use std::os::windows::process::CommandExt; c.creation_flags(0x08000000); }
    c
}

fn command_text(t: &str) -> String {
    if cfg!(windows) { format!("winget install --id {t} -e --silent") }
    else { format!("flatpak install --user -y flathub {t}") }
}

/// Somente leitura: lista o catálogo e o que já está instalado.
pub fn list() -> Vec<AppInfo> {
    let out = if cfg!(windows) { cmd("winget").arg("list").output() }
              else { cmd("flatpak").args(["list", "--app", "--columns=application"]).output() };
    let text = out.map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    CATALOG.iter().map(|d| {
        let t = target(d);
        AppInfo {
            id: d.id.into(), name: d.name.into(), desc: d.desc.into(), category: d.cat.into(),
            available: t.is_some(),
            installed: t.map_or(false, |t| text.lines().any(|l| if cfg!(windows) { l.contains(t) } else { l.trim() == t })),
            command: t.map(command_text).unwrap_or_default(),
        }
    }).collect()
}

/// Instala um item do catálogo. O id vem da interface, mas só vale se existir na lista acima.
pub fn install(id: &str) -> Result<(), String> {
    let d = CATALOG.iter().find(|d| d.id == id).ok_or("Aplicativo desconhecido")?;
    let t = target(d).ok_or("Indisponível neste sistema")?;
    let out = if cfg!(windows) {
        cmd("winget").args(["install", "--id", t, "-e", "--silent",
            "--accept-package-agreements", "--accept-source-agreements"]).output()
    } else {
        let _ = cmd("flatpak").args(["remote-add", "--user", "--if-not-exists", "flathub",
            "https://dl.flathub.org/repo/flathub.flatpakrepo"]).output();
        cmd("flatpak").args(["install", "--user", "-y", "--noninteractive", "flathub", t]).output()
    }.map_err(|e| format!("Não foi possível executar o instalador: {e}"))?;
    if out.status.success() { return Ok(()); }
    let msg = String::from_utf8_lossy(if out.stderr.is_empty() { &out.stdout } else { &out.stderr });
    Err(msg.lines().rev().take(3).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" "))
}
