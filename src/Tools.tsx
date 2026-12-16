import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Tool = { id: string; group: string; name: string; desc: string };

function when(line: string) {
  const [secs, what, result] = line.split("|");
  return `${new Date(Number(secs) * 1000).toLocaleString("pt-BR")} — ${what}: ${result}`;
}

export default function Tools({ group }: { group: "game" | "system" | "tweak" | "bloat" }) {
  const [tools, setTools] = useState<Tool[]>([]);
  const [ask, setAsk] = useState<{ id: string; text: string } | null>(null);
  const [out, setOut] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState(false);
  const [log, setLog] = useState<string[]>([]);
  const [error, setError] = useState("");

  const loadLog = () => invoke<string[]>("history").then(setLog).catch((e) => setError(String(e)));
  useEffect(() => {
    invoke<Tool[]>("tools_list").then((l) => setTools(l.filter((t) => t.group === group))).catch((e) => setError(String(e)));
    if (group === "system") loadLog();
  }, [group]);

  async function run(id: string) {
    setAsk(null); setBusy(true); setOut((o) => ({ ...o, [id]: "Executando…" }));
    let text: string;
    try { text = await invoke<string>("tool_run", { id }); } catch (e) { text = `Falhou: ${e}`; }
    setOut((o) => ({ ...o, [id]: text })); setBusy(false);
    if (group === "system") loadLog();
  }

  if (!tools.length && !error) return null;
  const title = { game: "Ferramentas de jogos", system: "Sistema", tweak: "Ajustes pós-instalação", bloat: "Remover apps de fábrica" }[group];

  return (
    <>
      <h3>{title}</h3>
      {error && <p className="warn">{error}</p>}
      <div className="cards">
        {tools.map((t) => (
          <div className="card fact" key={t.id}>
            <strong>{t.name}</strong>
            <span className="muted">{t.desc}</span>
            {ask?.id === t.id ? (
              <>
                <small>{ask.text}</small>
                <button className="primary" disabled={busy} onClick={() => run(t.id)}>Confirmar</button>
                <button className="ghost" onClick={() => setAsk(null)}>Voltar</button>
              </>
            ) : (
              <button disabled={busy} onClick={() => invoke<string>("tool_preview", { id: t.id }).then((text) => setAsk({ id: t.id, text })).catch((e) => setError(String(e)))}>Executar</button>
            )}
            {out[t.id] && <pre className="specs" role="status">{out[t.id]}</pre>}
          </div>
        ))}
      </div>
      {group === "system" && (
        <>
          <h3>Histórico</h3>
          {log.length === 0 ? <p className="muted">Nada registrado ainda.</p> : <pre className="specs">{log.map(when).join("\n")}</pre>}
        </>
      )}
    </>
  );
}
