import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { LOGOS } from "./icons";
import { fetchCached, last } from "./cache";
import * as queue from "./queue";

type App = { id: string; name: string; desc: string; category: string; available: boolean; installed: boolean; managed: boolean; command: string; logo: string | null };
const CAT_ICON: Record<string, string> = {
  "Navegadores": "🌐", "Comunicação": "💬", "Produtividade": "📝", "Edição e criação": "🎨",
  "Multimídia": "🎬", "Desenvolvimento": "💻", "Segurança e rede": "🛡️", "Utilitários": "🧰",
};

function Logo({ app }: { app: { name: string; logo: string | null } }) {
  const l = app.logo ? LOGOS[app.logo] : undefined;
  return (
    <span className="tile" aria-hidden="true">
      {l ? <svg viewBox="0 0 24 24"><path d={l[0]} fill={l[1]} /></svg> : app.name[0]}
    </span>
  );
}

type ListProps = { items: App[]; sel: string[]; toggle: (id: string) => void; updates: string[]; onOpen: (a: App) => void };

function List({ items, sel, toggle, updates, onOpen }: ListProps) {
  return (
    <div className="panel list">
      {items.map((a) => {
        const Row = a.installed || !a.available ? "div" : "label";
        return (
          <Row key={a.id} className={`row${!a.available ? " off" : ""}`}>
            <Logo app={a} />
            <span className="txt"><strong>{a.name}</strong><small className="muted">{a.desc}</small></span>
            {a.installed ? (
              <span className="actions">
                <button onClick={() => onOpen(a)}>Abrir</button>
                {updates.includes(a.id) && <button className="primary" onClick={() => queue.confirm([a], "update")}>Atualizar</button>}
                {a.managed && <button className="ghost" onClick={() => queue.confirm([a], "uninstall")}>Desinstalar</button>}
              </span>
            ) : !a.available ? <small className="muted">Indisponível</small>
              : <input type="checkbox" checked={sel.includes(a.id)} onChange={() => toggle(a.id)} />}
          </Row>
        );
      })}
    </div>
  );
}

const VERB = { install: ["instalar", "Instalando"], uninstall: ["desinstalar", "Desinstalando"], update: ["atualizar", "Atualizando"] };

export default function Apps({ only, recommended }: { only?: string; recommended?: string[] }) {
  const [apps, setApps] = useState<App[] | null>(() => last<App[]>("apps_list"));
  const [error, setError] = useState("");
  const [q, setQ] = useState("");
  const [sel, setSel] = useState<string[]>([]);
  const { phase, items, current, results, line, action } = queue.useQueue();
  const [updates, setUpdates] = useState<string[]>(() => last<string[]>("app_updates") ?? []);
  const [sizes, setSizes] = useState<Record<string, string>>({});
  const [cat, setCat] = useState("");
  const [status, setStatus] = useState("");

  useEffect(() => { if (phase === "pick") fetchCached<string[]>("app_updates").then(setUpdates).catch(() => setError("Não foi possível procurar atualizações.")); }, [phase]);
  useEffect(() => {
    if (phase !== "confirm" || action !== "install") return;
    items.forEach((a) => invoke<string | null>("app_size", { id: a.id })
      .then((v) => setSizes((s) => ({ ...s, [a.id]: v ?? "tamanho não informado" })))
      .catch(() => setSizes((s) => ({ ...s, [a.id]: "tamanho não informado" }))));
  }, [phase, items, action]);

  const onOpen = (a: App) => { setError(""); invoke("open_app", { id: a.id }).catch((e) => setError(`${a.name}: ${e}`)); };
  const pct = line.match(/(\d{1,3})\s?%/)?.[1];

  const load = () =>
    fetchCached<App[]>("apps_list").then(setApps).catch((e) => setError(`Não foi possível ler o catálogo: ${e}`));
  useEffect(() => { if (phase === "pick" || phase === "done") load(); }, [phase]);

  const [open, setOpen] = useState<string | null>(null);
  const pool = useMemo(() => (apps ?? []).filter((a) => (only ? a.category === only : a.category !== "Gaming")), [apps, only]);
  const cats = useMemo(() => {
    const m = new Map<string, App[]>();
    pool.forEach((a) => m.set(a.category, [...(m.get(a.category) ?? []), a]));
    return [...m];
  }, [pool]);
  const found = pool.filter((a) => `${a.name} ${a.desc}`.toLowerCase().includes(q.toLowerCase())
    && (!cat || a.category === cat)
    && (!status || (status === "new" ? a.available && !a.installed : status === "installed" ? a.installed : updates.includes(a.id))));
  const filtering = Boolean(q || cat || status);
  const chosen = (apps ?? []).filter((a) => sel.includes(a.id));
  const toggle = (id: string) => setSel((s) => (s.includes(id) ? s.filter((x) => x !== id) : [...s, id]));

  if (phase !== "pick")
    return (
      <>
        <h3>{phase === "confirm" ? `Confirme: ${VERB[action][0]}` : phase === "run" ? `${VERB[action][1]} ${current}…` : "Resultado"}</h3>
        {phase === "run" && <div className="bar"><i style={{ width: `${(Object.keys(results).length / items.length) * 100}%` }} /></div>}
        {phase === "run" && (<>
          <progress max={100} value={pct ? Number(pct) : undefined} />
          <p><small className="muted">{line || "Iniciando…"}</small></p>
        </>)}
        <dl>
          {items.map((a) => (
            <div key={a.id}>
              <dt><Logo app={a} /> {a.name}<br /><small className="muted">{phase === "confirm" && action === "install" ? `${a.command} · ${sizes[a.id] ?? "calculando tamanho…"}` : ""}</small></dt>
              <dd>{results[a.id] ?? (phase === "run" ? "Aguardando" : "")}</dd>
            </div>
          ))}
        </dl>
        {phase === "confirm" && (<>
          <button className="primary" onClick={() => { setSel([]); queue.run(); }}>Confirmar</button>{" "}
          <button className="ghost" onClick={queue.reset}>Voltar</button>
        </>)}
        {phase === "run" && <button className="ghost" onClick={queue.stop}>Cancelar após o atual</button>}
        {phase === "done" && <button onClick={queue.reset}>Voltar ao catálogo</button>}
      </>
    );

  if (!apps) return <p role="status">{error || "Carregando o catálogo…"}</p>;

  return (
    <>
      {error && <p className="warn">{error}</p>}
      <div className="tools">
        <input type="search" placeholder="Buscar aplicativos" value={q} onChange={(e) => setQ(e.target.value)} />
        {!only && <select className="field" value={cat} onChange={(e) => setCat(e.target.value)}>
          <option value="">Todas as categorias</option>
          {cats.map(([c]) => <option key={c}>{c}</option>)}
        </select>}
        <select className="field" value={status} onChange={(e) => setStatus(e.target.value)}>
          <option value="">Todos</option><option value="new">Não instalados</option>
          <option value="installed">Instalados</option><option value="update">Com atualização</option>
        </select>
        {recommended && <button onClick={() => setSel((apps ?? []).filter((a) => recommended.includes(a.id) && a.available && !a.installed).map((a) => a.id))}>Selecionar recomendados</button>}
        <button className="primary" disabled={!sel.length} onClick={() => queue.confirm(chosen)}>Instalar selecionados ({sel.length})</button>
      </div>
      {only || filtering ? <List items={found} {...{ sel, toggle, updates, onOpen }} />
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
            <List items={cats.find(([c]) => c === open)?.[1] ?? []} {...{ sel, toggle, updates, onOpen }} />
          </>
        )}
      {filtering && !found.length && <p>Nenhum aplicativo encontrado.</p>}
    </>
  );
}
