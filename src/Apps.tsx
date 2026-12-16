import { useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { LOGOS } from "./icons";

type App = { id: string; name: string; desc: string; category: string; available: boolean; installed: boolean; command: string; logo: string | null };
const CAT_ICON: Record<string, string> = {
  "Navegadores": "🌐", "Comunicação": "💬", "Produtividade": "📝", "Edição e criação": "🎨",
  "Multimídia": "🎬", "Desenvolvimento": "💻", "Segurança e rede": "🛡️", "Utilitários": "🧰",
};

function Logo({ app }: { app: App }) {
  const l = app.logo ? LOGOS[app.logo] : undefined;
  return (
    <span className="tile" aria-hidden="true">
      {l ? <svg viewBox="0 0 24 24"><path d={l[0]} fill={l[1]} /></svg> : app.name[0]}
    </span>
  );
}

function List({ items, sel, toggle }: { items: App[]; sel: string[]; toggle: (id: string) => void }) {
  return (
    <div className="panel list">
      {items.map((a) => (
        <label key={a.id} className={`row${a.installed || !a.available ? " off" : ""}`}>
          <Logo app={a} />
          <span className="txt"><strong>{a.name}</strong><small className="muted">{a.desc}</small></span>
          {a.installed ? <small className="warn">Instalado</small>
            : !a.available ? <small className="muted">Indisponível</small>
            : <input type="checkbox" checked={sel.includes(a.id)} onChange={() => toggle(a.id)} />}
        </label>
      ))}
    </div>
  );
}

export default function Apps({ only, recommended }: { only?: string; recommended?: string[] }) {
  const [apps, setApps] = useState<App[] | null>(null);
  const [error, setError] = useState("");
  const [q, setQ] = useState("");
  const [sel, setSel] = useState<string[]>([]);
  const [phase, setPhase] = useState<"pick" | "confirm" | "run" | "done">("pick");
  const [current, setCurrent] = useState("");
  const [results, setResults] = useState<Record<string, string>>({});
  const cancel = useRef(false);

  const load = () =>
    invoke<App[]>("apps_list").then(setApps).catch((e) => setError(`Não foi possível ler o catálogo: ${e}`));
  useEffect(() => { load(); }, []);

  const [open, setOpen] = useState<string | null>(null);
  const pool = useMemo(() => (apps ?? []).filter((a) => (only ? a.category === only : a.category !== "Gaming")), [apps, only]);
  const cats = useMemo(() => {
    const m = new Map<string, App[]>();
    pool.forEach((a) => m.set(a.category, [...(m.get(a.category) ?? []), a]));
    return [...m];
  }, [pool]);
  const found = pool.filter((a) => `${a.name} ${a.desc}`.toLowerCase().includes(q.toLowerCase()));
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
              <dt><Logo app={a} /> {a.name}<br /><small className="muted">{phase === "confirm" ? a.command : ""}</small></dt>
              <dd>{results[a.id] ?? (phase === "run" ? "Aguardando" : "")}</dd>
            </div>
          ))}
        </dl>
        {phase === "confirm" && (<>
          <button className="primary" onClick={run}>Confirmar e instalar</button>{" "}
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
        {recommended && <button onClick={() => setSel((apps ?? []).filter((a) => recommended.includes(a.id) && a.available && !a.installed).map((a) => a.id))}>Selecionar recomendados</button>}
        <button className="primary" disabled={!sel.length} onClick={() => setPhase("confirm")}>Instalar selecionados ({sel.length})</button>
      </div>
      {only || q ? <List items={found} sel={sel} toggle={toggle} />
        : open === null ? (
          <div className="cards">
            {cats.map(([cat, list]) => (
              <button key={cat} className="card cat" onClick={() => setOpen(cat)}>
                <span className="big">{CAT_ICON[cat] ?? "📦"}</span>
                <strong>{cat}</strong>
                <span className="muted">{list.length} aplicativos{list.some((a) => sel.includes(a.id)) ? ` · ${list.filter((a) => sel.includes(a.id)).length} selecionado(s)` : ""}</span>
              </button>
            ))}
          </div>
        ) : (
          <>
            <p><button className="ghost" onClick={() => setOpen(null)}>← Categorias</button> <strong>{CAT_ICON[open]} {open}</strong></p>
            <List items={cats.find(([c]) => c === open)?.[1] ?? []} sel={sel} toggle={toggle} />
          </>
        )}
      {q && !found.length && <p>Nenhum aplicativo encontrado.</p>}
    </>
  );
}
