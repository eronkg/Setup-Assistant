use crate::apps::cmd;

#[derive(serde::Serialize)]
pub struct Task { id: &'static str, name: &'static str, desc: &'static str, command: String }

type Def = (&'static str, &'static str, &'static str, &'static str, &'static [&'static str]);

// Lista fixa: a interface só envia o id.
const WINDOWS: &[Def] = &[
    ("update", "Atualizar aplicativos", "Atualiza tudo que o winget reconhece.", "winget",
        &["upgrade", "--all", "--silent", "--accept-package-agreements", "--accept-source-agreements"]),
    ("winupdate", "Windows Update", "Abre a tela de atualizações do sistema.", "explorer", &["ms-settings:windowsupdate"]),
    ("cleanup", "Limpeza de Disco", "Abre a ferramenta do Windows para você escolher o que apagar.", "cleanmgr", &[]),
    ("storage", "Armazenamento", "Mostra o que está ocupando espaço.", "explorer", &["ms-settings:storagesense"]),
    ("startup", "Apps de inicialização", "Escolha o que abre junto com o Windows.", "explorer", &["ms-settings:startupapps"]),
];
const LINUX: &[Def] = &[
    ("update", "Atualizar Flatpaks", "Atualiza os apps Flatpak do seu usuário.", "flatpak", &["update", "--user", "-y", "--noninteractive"]),
    ("unused", "Remover sobras", "Remove runtimes Flatpak que nenhum app usa.", "flatpak", &["uninstall", "--user", "--unused", "-y", "--noninteractive"]),
    ("repair", "Reparar Flatpak", "Verifica e conserta a instalação do seu usuário.", "flatpak", &["repair", "--user"]),
];

fn defs() -> &'static [Def] { if cfg!(windows) { WINDOWS } else { LINUX } }

pub fn list() -> Vec<Task> {
    defs().iter().map(|&(id, name, desc, p, args)| Task { id, name, desc, command: format!("{p} {}", args.join(" ")) }).collect()
}

pub fn run(id: &str) -> Result<(), String> {
    let &(_, _, _, program, args) = defs().iter().find(|d| d.0 == id).ok_or("Tarefa desconhecida")?;
    let mut c = cmd(program);
    c.args(args);
    // explorer e cleanmgr só abrem uma janela; não esperamos por eles.
    if program == "explorer" || program == "cleanmgr" {
        return c.spawn().map(|_| ()).map_err(|e| e.to_string());
    }
    let out = c.output().map_err(|e| format!("Não foi possível executar {program}: {e}"))?;
    if out.status.success() { return Ok(()); }
    let msg = String::from_utf8_lossy(if out.stderr.is_empty() { &out.stdout } else { &out.stderr });
    let tail: Vec<&str> = msg.lines().rev().take(3).collect();
    Err(tail.into_iter().rev().collect::<Vec<_>>().join(" "))
}
