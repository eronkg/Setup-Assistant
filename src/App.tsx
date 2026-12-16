import { useEffect, useState, type CSSProperties } from "react";
import { invoke } from "@tauri-apps/api/core";
import Computer from "./Computer";
import Apps from "./Apps";
import Gaming from "./Gaming";
import Maintenance from "./Maintenance";
import Tools from "./Tools";
import Setup from "./Setup";
import DiskAlert from "./DiskAlert";
import { startGamepad } from "./gamepad";
import logo from "./assets/logo.png";

type Dev = { kind: string; model: string };
type Sys = { name: string; version: string; arch: string; desktop: string; detected: string };
const ICONS: Record<string, string> = { "Visão geral": "🏠", "Configurar meu PC": "🚀", "Meu computador": "💻", "Aplicativos": "📦", "Gaming": "🎮", "Manutenção": "🔧", "Preferências": "⚙️" };
const PAGES = ["Visão geral", "Configurar meu PC", "Meu computador", "Aplicativos", "Gaming", "Manutenção", "Preferências"];

export default function App() {
  const [stage, setStage] = useState<"splash" | "welcome" | "app">("splash");
  const [sys, setSys] = useState<Sys | null>(null);
  const [error, setError] = useState("");
  const [dev, setDev] = useState<Dev | null>(null);
  const [page, setPage] = useState(PAGES[0]);
  const [open, setOpen] = useState(true);
  const [motion, setMotion] = useState(() => localStorage.getItem("motion") !== "off");
  const [glass, setGlass] = useState(() => localStorage.getItem("blur") === "on");
  const [theme, setTheme] = useState(() => localStorage.getItem("theme") ?? "dark");
  const [transp, setTransp] = useState(() => Number(localStorage.getItem("transp") ?? 0));

  const [color, setColor] = useState(() => localStorage.getItem("color") ?? "");
  const [newer, setNewer] = useState("");
  useEffect(() => startGamepad(), []);
  useEffect(() => { invoke<string | null>("new_version").then((v) => setNewer(v ?? "")).catch((e) => console.warn("Versão nova:", e)); }, []);
  useEffect(() => {
    const style = document.documentElement.style;
    ["--accent", "--blue", "--btn-bg"].forEach((k) => (color ? style.setProperty(k, color) : style.removeProperty(k)));
    localStorage.setItem("color", color);
  }, [color]);

  useEffect(() => {
    document.documentElement.dataset.motion = motion ? "on" : "off";
    localStorage.setItem("motion", motion ? "on" : "off");
  }, [motion]);

  useEffect(() => {
    document.documentElement.dataset.glass = glass ? "on" : "off";
    localStorage.setItem("blur", glass ? "on" : "off");
  }, [glass]);

  useEffect(() => {
    const mq = window.matchMedia("(prefers-color-scheme: light)");
    const apply = () => (document.documentElement.dataset.theme = theme === "auto" ? (mq.matches ? "light" : "dark") : theme);
    apply();
    localStorage.setItem("theme", theme);
    mq.addEventListener("change", apply);
    return () => mq.removeEventListener("change", apply);
  }, [theme]);

  useEffect(() => {
    document.documentElement.style.setProperty("--veil", String(1 - transp / 100));
    localStorage.setItem("transp", String(transp));
  }, [transp]);

  useEffect(() => {
    const wait = new Promise((r) => setTimeout(r, 400));
    Promise.all([
      invoke<Sys>("system_info")
        .then((s) => { setSys(s); })
        .catch((e) => setError(`Não foi possível identificar o sistema: ${e}`)),
      invoke<Dev>("device_info")
        .then((d) => {
          setDev(d);
          document.documentElement.dataset.device = d.kind;
          if (d.kind === "handheld" && localStorage.getItem("menu") === null) setOpen(false);
        })
        .catch(() => {}),
      wait,
    ]).then(() => setStage("welcome"));
  }, []);

  if (stage === "splash")
    return (<main className="center"><img className="logo pulse" src={logo} alt="" /><h1>Setup Assistant</h1><p role="status">Identificando o sistema…</p></main>);

  if (stage === "welcome")
    return (
      <main className="center enter">
        <img className="logo" src={logo} alt="" /><h1>Boas-vindas</h1>
        <p>{error || `Detectamos ${sys?.name} (${sys?.arch}).`}</p>
        <button className="primary" onClick={() => setStage("app")}>Entrar no programa</button>
      </main>
    );

  const facts = sys ? [["Sistema", sys.name], ["Versão", sys.version], ["Arquitetura", sys.arch], ["Ambiente", sys.desktop], ...(dev ? [["Dispositivo", dev.model]] : [])] : [];
  return (
    <div className={open ? "shell" : "shell closed"}>
      <nav>
        <img className="navlogo" src={logo} alt="Setup Assistant" />
        <button className="ghost" aria-expanded={open} aria-label="Abrir ou fechar menu" onClick={() => { localStorage.setItem("menu", "x"); setOpen(!open); }}>☰</button>
        <div className="menu" style={{ "--idx": PAGES.indexOf(page) } as CSSProperties}>
          <i className="pill" />
          {PAGES.map((p) => (
            <button key={p} title={p} className={p === page ? "item active" : "item"} aria-current={p === page ? "page" : undefined} onClick={() => setPage(p)}>
              <span className="ico">{ICONS[p]}</span><span className="lbl">{p}</span>
            </button>
          ))}
        </div>
      </nav>
      <section key={page} className="enter page">
        <DiskAlert />
        {newer && <p className="alert">Há uma versão nova do Setup Assistant: {newer}</p>}
        <h2>{page}</h2>
        {page === "Visão geral" ? (
          <>
            {error && <p className="warn">{error}</p>}
            <div className="cards">{facts.map(([k, v]) => <div className="card fact" key={k}><div className="muted">{k}</div><strong>{v}</strong></div>)}</div>
          </>
        ) : page === "Configurar meu PC" ? (
          <Setup />
        ) : page === "Gaming" ? (
          <Gaming />
        ) : page === "Aplicativos" ? (
          <Apps />
        ) : page === "Meu computador" ? (
          <Computer />
        ) : page === "Preferências" ? (
          <>
            <label className="field">Tema
              <select value={theme} onChange={(e) => setTheme(e.target.value)}>
                <option value="dark">Escuro</option><option value="light">Claro</option><option value="auto">Automático (segue o sistema)</option>
              </select>
            </label>
            <label className="field">Cor de destaque
              <select value={color} onChange={(e) => setColor(e.target.value)}>
                <option value="">Padrão</option><option value="#4f9d69">Verde</option><option value="#9b6fd4">Roxo</option>
                <option value="#d9773f">Laranja</option><option value="#d45d79">Rosa</option>
              </select>
            </label>
            <label className="field">Transparência da janela: {transp}%
              <input type="range" min={0} max={80} value={transp} onChange={(e) => setTransp(Number(e.target.value))} />
            </label>
            <label className="check"><input type="checkbox" checked={motion} onChange={(e) => setMotion(e.target.checked)} /> Animações</label>
            <label className="check"><input type="checkbox" checked={glass} onChange={(e) => setGlass(e.target.checked)} /> Desfoque de vidro (pode deixar o programa pesado)</label>
          </>
        ) : (
          <>
            <Maintenance />
            <Tools group="tweak" />
            <Tools group="bloat" />
            <Tools group="system" />
          </>
        )}
      </section>
    </div>
  );
}
