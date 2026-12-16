import { useEffect, useState, useSyncExternalStore } from "react";
import { invoke } from "@tauri-apps/api/core";

type Step = { key: string; label: string; cmd: "tool_run" | "run_task" | "app_action"; id: string; on: boolean; undo?: string };
type App = { id: string; name: string; available: boolean; installed: boolean };

const GOALS: Record<string, { label: string; apps: string[] }> = {
  game: { label: "🎮 Jogar", apps: ["steam", "discord", "heroic", "protonupqt"] },
  edit: { label: "🎨 Editar", apps: ["obs", "kdenlive", "gimp", "krita", "audacity", "blender", "handbrake"] },
  base: { label: "🧰 Básico", apps: ["brave", "vlc", "7zip", "localsend"] },
};

// Estado fora do componente: a configuração continua se você trocar de aba.
let state = { running: false, results: {} as Record<string, string> };
const subs = new Set<() => void>();
const set = (p: Partial<typeof state>) => { state = { ...state, ...p }; subs.forEach((f) => f()); };
const mark = (key: string, v: string) => set({ results: { ...state.results, [key]: v } });

async function call(s: Step) {
  const args = s.cmd === "app_action" ? { id: s.id, action: "install" } : { id: s.id };
  const out = await invoke<string | null>(s.cmd, args);
  return out || "Concluído";
}

async function run(steps: Step[]) {
  if (state.running) return;
  set({ running: true, results: {} });
  for (const s of steps) {
    mark(s.key, "Executando…");
    try { mark(s.key, await call(s)); }
    catch (e) {
      mark(s.key, `Falhou: ${e}`);
      // Sem ponto de restauração, nada mais é alterado.
      if (s.id === "restore") break;
    }
  }
  set({ running: false });
}

export default function Setup() {
  const { running, results } = useSyncExternalStore((f) => { subs.add(f); return () => subs.delete(f); }, () => state);
  const [goals, setGoals] = useState<string[]>(["base"]);
  const [data, setData] = useState<{ tools: string[]; tasks: string[]; apps: App[] } | null>(null);
  const [off, setOff] = useState<Record<string, boolean>>({});
  const [ask, setAsk] = useState(false);
  const [error, setError] = useState("");

  useEffect(() => {
    Promise.all([invoke<{ id: string }[]>("tools_list"), invoke<{ id: string }[]>("tasks_list"), invoke<App[]>("apps_list")])
      .then(([t, k, apps]) => setData({ tools: t.map((x) => x.id), tasks: k.map((x) => x.id), apps }))
      .catch((e) => setError(`Não foi possível preparar a lista: ${e}`));
  }, [running]);

  if (!data) return <p role="status">{error || "Analisando o computador…"}</p>;

  const tool = (id: string, label: string, on = true, undo?: string): Step[] =>
    data.tools.includes(id) ? [{ key: id, id, label, on, undo, cmd: "tool_run" }] : [];
  const task = (id: string, label: string): Step[] =>
    data.tasks.includes(id) ? [{ key: `task-${id}`, id, label, on: true, cmd: "run_task" }] : [];
  const wanted = goals.flatMap((g) => GOALS[g].apps);
  const gaming = goals.includes("game");

  const steps: Step[] = [
    ...tool("restore", "Criar ponto de restauração"),
    ...task("system", "Atualizar o sistema"),
    ...task("winupdate", "Abrir o Windows Update (atualize por lá)"),
    ...task("sysflatpak", "Atualizar Flatpaks do sistema"),
    ...task("update", "Atualizar aplicativos"),
    ...task("drivers", "Abrir drivers opcionais (você escolhe lá)"),
    ...data.apps.filter((a) => wanted.includes(a.id) && a.available && !a.installed)
      .map((a): Step => ({ key: `app-${a.id}`, id: a.id, label: `Instalar ${a.name}`, on: true, cmd: "app_action" })),
    ...(gaming ? tool("protonge", "Instalar Proton-GE") : []),
    ...tool("power", "Plano de energia de desempenho (gasta mais bateria)", gaming, "undo-power"),
    ...(gaming ? tool("gameon", "Ativar o Modo de Jogo", true, "undo-gameon") : []),
    ...tool("privacy", "Desligar o ID de publicidade", true, "undo-privacy"),
    ...tool("ext", "Mostrar extensões de arquivo", true, "undo-ext"),
    ...tool("dark", "Tema escuro", false, "undo-dark"),
    ...["news", "weather", "clipchamp", "solitaire", "help", "feedback"].flatMap((n) => tool(`rm-${n}`, `Remover app de fábrica: ${n}`, false)),
    ...task("startup", "Abrir apps de inicialização (você escolhe lá)"),
  ];
  const checked = (s: Step) => !(off[s.key] ?? !s.on);
  const chosen = steps.filter(checked);
  const done = Object.keys(results).length > 0 && !running;

  return (
    <>
      <p>Escolha o que você vai fazer neste computador, revise a lista e clique uma vez.</p>
      <div className="tools">
        {Object.entries(GOALS).map(([k, g]) => (
          <button key={k} className={goals.includes(k) ? "primary" : ""} aria-pressed={goals.includes(k)} disabled={running}
            onClick={() => { setAsk(false); setGoals((v) => (v.includes(k) ? v.filter((x) => x !== k) : [...v, k])); }}>{g.label}</button>
        ))}
      </div>
      <div className="panel">
        {steps.map((s) => (
          <div className="step" key={s.key}>
            <label className="check"><input type="checkbox" checked={checked(s)} disabled={running}
              onChange={() => { setAsk(false); setOff((o) => ({ ...o, [s.key]: checked(s) })); }} /> {s.label}</label>
            <small className="muted" role="status">{results[s.key]}</small>
            {s.undo && <button className="ghost" disabled={running} onClick={() => invoke<string>("tool_run", { id: s.undo })
              .then((m) => mark(s.key, m)).catch((e) => mark(s.key, `Falhou: ${e}`))}>Desfazer</button>}
          </div>
        ))}
      </div>
      {ask && <p className="alert">Vou executar {chosen.length} passos. Alguns podem pedir senha ou permissão. Salve seu trabalho.</p>}
      <p>
        <button className="primary" disabled={running || !chosen.length}
          onClick={() => { if (!ask) return setAsk(true); setAsk(false); run(chosen); }}>
          {running ? "Configurando…" : ask ? "Confirmar e começar" : `Configurar meu PC (${chosen.length})`}
        </button>
      </p>
      {done && <p className="alert">Terminou. Confira os resultados e reinicie o computador para aplicar tudo.</p>}
    </>
  );
}
