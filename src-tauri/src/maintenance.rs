use crate::apps::cmd;

#[derive(serde::Serialize)]
pub struct Task { id: &'static str, name: &'static str, desc: &'static str, command: String }

type Def = (&'static str, &'static str, &'static str, &'static str, &'static [&'static str]);

// Lista fixa: a interface só envia o id.
const WINDOWS: &[Def] = &[
    ("drivers", "Atualizar drivers", "Abre as atualizações opcionais, onde ficam os drivers.", "explorer", &["ms-settings:windowsupdate-optionalupdates"]),
    ("update", "Atualizar aplicativos", "Atualiza tudo que o winget reconhece.", "winget",
        &["upgrade", "--all", "--silent", "--accept-package-agreements", "--accept-source-agreements"]),
    ("winupdate", "Windows Update", "Abre a tela de atualizações do sistema.", "explorer", &["ms-settings:windowsupdate"]),
    ("cleanup", "Limpeza de Disco", "Abre a ferramenta do Windows para você escolher o que apagar.", "cleanmgr", &[]),
    ("storage", "Armazenamento", "Mostra o que está ocupando espaço.", "explorer", &["ms-settings:storagesense"]),
    ("startup", "Apps de inicialização", "Escolha o que abre junto com o Windows.", "explorer", &["ms-settings:startupapps"]),
];
const BAZZITE: Def = ("system", "Atualizar o sistema", "Sistema e drivers de vídeo. Vale depois de reiniciar.", "rpm-ostree", &["upgrade"]);
const FEDORA: Def = ("system", "Atualizar o sistema", "Sistema e drivers. Pede sua senha.", "pkexec", &["dnf", "upgrade", "-y"]);
const DEBIAN: Def = ("system", "Atualizar o sistema", "Sistema e drivers. Pede sua senha.", "pkexec", &["sh", "-c", "apt-get update && apt-get upgrade -y"]);
const LINUX: &[Def] = &[
    ("sysflatpak", "Flatpaks do sistema", "Apps instalados para todos os usuários.", "flatpak", &["update", "--system", "-y", "--noninteractive"]),
    ("update", "Flatpaks do usuário", "Apps instalados só para você.", "flatpak", &["update", "--user", "-y", "--noninteractive"]),
    ("firmware", "Verificar firmware", "Só consulta se há firmware novo. Não instala.", "fwupdmgr", &["get-updates"]),
    ("unused", "Remover sobras", "Remove runtimes Flatpak que nenhum app usa.", "flatpak", &["uninstall", "--user", "--unused", "-y", "--noninteractive"]),
    ("repair", "Reparar Flatpak", "Verifica e conserta a instalação do seu usuário.", "flatpak", &["repair", "--user"]),
];

fn defs() -> Vec<Def> {
    if cfg!(windows) { return WINDOWS.to_vec(); }
    let os = std::fs::read_to_string("/etc/os-release").unwrap_or_default().to_lowercase();
    let id = sysinfo::System::distribution_id();
    let system = if os.contains("bazzite") { Some(BAZZITE) }
        else if id == "fedora" { Some(FEDORA) }
        else if id == "ubuntu" || id == "debian" { Some(DEBIAN) }
        else { None };
    system.into_iter().chain(LINUX.iter().copied()).collect()
}

pub fn list() -> Vec<Task> {
    defs().iter().map(|&(id, name, desc, p, args)| Task { id, name, desc, command: format!("{p} {}", args.join(" ")) }).collect()
}

pub fn run(id: &str) -> Result<String, String> {
    let (_, _, _, program, args) = defs().into_iter().find(|d| d.0 == id).ok_or("Tarefa desconhecida")?;
    let mut c = cmd(program);
    c.args(args);
    // explorer e cleanmgr só abrem uma janela; não esperamos por eles.
    if program == "explorer" || program == "cleanmgr" {
        return c.spawn().map(|_| "Janela aberta".into()).map_err(|e| e.to_string());
    }
    let out = c.output().map_err(|e| format!("Não foi possível executar {program}: {e}"))?;
    // fwupdmgr usa o código 2 para "nada a atualizar".
    if program == "fwupdmgr" && out.status.code() == Some(2) { return Ok("Nenhum firmware novo".into()); }
    let ok = out.status.success();
    let msg = String::from_utf8_lossy(if !ok && !out.stderr.is_empty() { &out.stderr } else { &out.stdout });
    let lines: Vec<&str> = msg.lines().filter(|l| !l.trim().is_empty()).collect();
    let tail = lines[lines.len().saturating_sub(3)..].join(" ");
    if ok { Ok(format!("Concluído. {tail}")) } else { Err(tail) }
}
