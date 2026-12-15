import { useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type App = { id: string; name: string; desc: string; category: string; available: boolean; installed: boolean; command: string };

export default function Apps() {
  const [apps, setApps] = useState<App[] | null>(null);
  const [error, setError] = useState("");
  const [q, setQ] = useState("");
  const [cat, setCat] = useState("Todas");
  const [sel, setSel] = useState<string[]>([]);
  const [phase, setPhase] = useState<"pick" | "confirm" | "run" | "done">("pick");
  const [current, setCurrent] = useState("");
  const [results, setResults] = useState<Record<string, string>>({});
  const cancel = useRef(false);

  const load = () =>
    invoke<App[]>("apps_list").then(setApps).catch((e) => setError(`Não foi possível ler o catálogo: ${e}`));
  useEffect(() => { load(); }, []);

  const cats = useMemo(() => ["Todas", ...new Set((apps ?? []).map((a) => a.category))], [apps]);
  const shown = (apps ?? []).filter((a) =>
    (cat === "Todas" || a.category === cat) && `${a.name} ${a.desc}`.toLowerCase().includes(q.toLowerCase()));
  const chosen = (apps ?? []).filter((a) => sel.includes(a.id));
  const toggle = (id: string) => setSel((s) => (s.includes(id) ? s.filter((x) => x !== id) : [...s, id]));

  async function run() {
    cancel.current = false;
    setResults({});
    setPhase("run");
    for (const a of chosen) {
      if (cancel.current) { setResults((r) => ({ ...r, [a.id]: "Cancelado" })); continue; }
      setCurrent(a.name);
      try {
        await invoke("install_app", { id: a.id });
        setResults((r) => ({ ...r, [a.id]: "Instalado" }));
      } catch (e) {
        setResults((r) => ({ ...r, [a.id]: `Falhou: ${e}` }));
      }
    }
    setSel([]);
    setPhase("done");
    load();
  }

  if (!apps) return <p role="status">{error || "Carregando o catálogo…"}</p>;

  if (phase !== "pick")
    return (
      <>
        <h3>{phase === "confirm" ? "Confirme as instalações" : phase === "run" ? `Instalando ${current}…` : "Resultado"}</h3>
        {phase === "run" && <div className="bar"><i style={{ width: `${(Object.keys(results).length / chosen.length) * 100}%` }} /></div>}
        <dl>
          {chosen.map((a) => (
            <div key={a.id}>
              <dt>{a.name}<br /><small className="muted">{phase === "confirm" ? a.command : ""}</small></dt>
              <dd>{results[a.id] ?? (phase === "run" ? "Aguardando" : "")}</dd>
            </div>
          ))}
        </dl>
        {phase === "confirm" && (<>
          <button onClick={run}>Confirmar e instalar</button>{" "}
          <button className="ghost" onClick={() => setPhase("pick")}>Voltar</button>
        </>)}
        {phase === "run" && <button className="ghost" onClick={() => (cancel.current = true)}>Cancelar após o atual</button>}
        {phase === "done" && <button onClick={() => { setResults({}); setPhase("pick"); }}>Voltar ao catálogo</button>}
      </>
    );

  return (
    <>
      {error && <p className="warn">{error}</p>}
      <div className="tools">
        <input type="search" placeholder="Buscar aplicativos" value={q} onChange={(e) => setQ(e.target.value)} />
        <select value={cat} onChange={(e) => setCat(e.target.value)}>{cats.map((c) => <option key={c}>{c}</option>)}</select>
        <button disabled={!sel.length} onClick={() => setPhase("confirm")}>Instalar selecionados ({sel.length})</button>
      </div>
      <div className="cards">
        {shown.map((a) => (
          <label key={a.id} className={`card pick${a.installed || !a.available ? " off" : ""}`}>
            <input type="checkbox" disabled={a.installed || !a.available} checked={sel.includes(a.id)} onChange={() => toggle(a.id)} />
            <strong>{a.name}</strong>
            <span className="muted">{a.desc}</span>
            <small className={a.installed ? "warn" : "muted"}>{a.installed ? "Instalado" : a.available ? a.category : "Indisponível neste sistema"}</small>
          </label>
        ))}
      </div>
      {!shown.length && <p>Nenhum aplicativo encontrado.</p>}
    </>
  );
}
