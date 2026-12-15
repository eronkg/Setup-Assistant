import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import Computer from "./Computer";
import Apps from "./Apps";
import logo from "./assets/logo.png";

type Sys = { name: string; version: string; arch: string; desktop: string; detected: string };
const SYSTEMS = ["Windows 11", "Windows 10", "Bazzite", "Fedora", "Ubuntu", "Debian"];
const PAGES = ["Visão geral", "Meu computador", "Aplicativos", "Gaming", "Manutenção", "Preferências"];

export default function App() {
  const [stage, setStage] = useState<"splash" | "welcome" | "app">("splash");
  const [sys, setSys] = useState<Sys | null>(null);
  const [error, setError] = useState("");
  const [chosen, setChosen] = useState("");
  const [page, setPage] = useState(PAGES[0]);
  const [open, setOpen] = useState(true);
  const [motion, setMotion] = useState(() => localStorage.getItem("motion") !== "off");

  useEffect(() => {
    document.documentElement.dataset.motion = motion ? "on" : "off";
    localStorage.setItem("motion", motion ? "on" : "off");
  }, [motion]);

  useEffect(() => {
    const wait = new Promise((r) => setTimeout(r, 1400));
    Promise.all([
      invoke<Sys>("system_info")
        .then((s) => { setSys(s); setChosen(s.detected); })
        .catch((e) => setError(`Não foi possível identificar o sistema: ${e}`)),
      wait,
    ]).then(() => setStage("welcome"));
  }, []);

  if (stage === "splash")
    return (<main className="center"><img className="logo pulse" src={logo} alt="" /><h1>Setup Assistant</h1><p role="status">Identificando o sistema…</p></main>);

  const foreign = sys && chosen !== sys.detected;
  const picker = (
    <label className="field">Sistema a gerenciar
      <select value={chosen} onChange={(e) => setChosen(e.target.value)}>
        {!SYSTEMS.includes(chosen) && <option value={chosen}>{chosen || "Selecione"}</option>}
        {SYSTEMS.map((s) => <option key={s}>{s}</option>)}
      </select>
    </label>
  );
  const warning = foreign && <p className="warn">Este não é o sistema em execução ({sys.detected}). Use esta seleção só para consulta.</p>;

  if (stage === "welcome")
    return (
      <main className="center enter">
        <img className="logo" src={logo} alt="" /><h1>Boas-vindas</h1>
        <p>{error || `Detectamos ${sys?.name} (${sys?.arch}).`}</p>
        {picker}{warning}
        <button disabled={!chosen} onClick={() => setStage("app")}>Entrar no programa</button>
      </main>
    );

  const facts = sys ? [["Sistema", sys.name], ["Versão", sys.version], ["Arquitetura", sys.arch], ["Ambiente", sys.desktop]] : [];
  return (
    <div className={open ? "shell" : "shell closed"}>
      <nav>
        <img className="navlogo" src={logo} alt="Setup Assistant" />
        <button className="ghost" aria-expanded={open} aria-label="Abrir ou fechar menu" onClick={() => setOpen(!open)}>☰</button>
        {open && PAGES.map((p) => (
          <button key={p} className={p === page ? "item active" : "item"} aria-current={p === page ? "page" : undefined} onClick={() => setPage(p)}>{p}</button>
        ))}
      </nav>
      <section key={page} className="enter">
        <h2>{page}</h2>
        {page === "Visão geral" ? (
          <>
            {error && <p className="warn">{error}</p>}
            {warning}
            <dl>{facts.map(([k, v]) => <div key={k}><dt>{k}</dt><dd>{v}</dd></div>)}</dl>
          </>
        ) : page === "Aplicativos" ? (
          <Apps />
        ) : page === "Meu computador" ? (
          <Computer />
        ) : page === "Preferências" ? (
          <>
            {picker}{warning}
            <label className="check"><input type="checkbox" checked={motion} onChange={(e) => setMotion(e.target.checked)} /> Animações</label>
          </>
        ) : (
          <p>Este módulo ainda não foi construído. Ele chega em uma próxima etapa.</p>
        )}
      </section>
    </div>
  );
}
