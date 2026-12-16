import { useEffect, useState } from "react";
import { fetchCached, last } from "./cache";
import Health from "./Health";

type Hw = {
  cpu: string; cpu_use: number; mem_total: number; mem_used: number;
  gpu: string | null; gpu_use: number | null; battery: number | null;
  disks: { mount: string; total: number; free: number }[];
  temps: { label: string; celsius: number }[];
};
const NA = "Não disponível";
const gb = (b: number) => `${(b / 1024 ** 3).toFixed(1).replace(".", ",")} GB`;

function Graph({ title, points }: { title: string; points: number[] }) {
  const path = points.map((v, i) => `${((i + 60 - points.length) / 59) * 300},${80 - (v / 100) * 76}`).join(" ");
  return (
    <div className="card">
      <div className="muted">{title} · últimos 2 minutos</div>
      <svg className="graph" viewBox="0 0 300 80" preserveAspectRatio="none" role="img" aria-label={`Gráfico de ${title}`}>
        <polyline points={path} fill="none" stroke="#5C8BD9" strokeWidth="2" vectorEffect="non-scaling-stroke" />
      </svg>
    </div>
  );
}

function specs(h: Hw) {
  return [`Processador: ${h.cpu || NA}`, `Placa de vídeo: ${h.gpu ?? NA}`, `Memória: ${gb(h.mem_total)}`,
    ...h.disks.map((d) => `Disco ${d.mount}: ${gb(d.total)} (${gb(d.free)} livres)`)].join("\n");
}

function Meter({ title, detail, value }: { title: string; detail: string; value: number | null }) {
  return (
    <div className="card">
      <div className="muted">{title}</div>
      <strong>{value === null ? NA : `${Math.round(value)}%`}</strong>
      <div className="bar"><i style={{ width: `${value ?? 0}%` }} /></div>
      <div className="muted">{detail}</div>
    </div>
  );
}

export default function Computer() {
  const [hw, setHw] = useState<Hw | null>(() => last<Hw>("hardware"));
  const [error, setError] = useState("");
  const [history, setHistory] = useState<[number, number][]>([]);
  const [copied, setCopied] = useState("");

  useEffect(() => {
    let alive = true;
    let timer = 0;
    const load = () =>
      fetchCached<Hw>("hardware")
        .then((h) => { if (alive) { setHw(h); setError("");
          setHistory((p) => [...p.slice(-59), [h.cpu_use, h.mem_total ? (h.mem_used / h.mem_total) * 100 : 0]]); } })
        .catch((e) => alive && setError(`Não foi possível ler o hardware: ${e}`))
        .finally(() => { if (alive) timer = window.setTimeout(load, 2000); });
    load();
    return () => { alive = false; clearTimeout(timer); };
  }, []);

  if (!hw) return <p role="status">{error || "Analisando o hardware…"}</p>;

  return (
    <>
      {error && <p className="warn">{error}</p>}
      <div className="cards">
        <Meter title="Processador" detail={hw.cpu || NA} value={hw.cpu_use} />
        <Meter title="Placa de vídeo" detail={hw.gpu ?? NA} value={hw.gpu_use} />
        <Meter title="Memória" detail={`${gb(hw.mem_used)} de ${gb(hw.mem_total)}`} value={hw.mem_total ? (hw.mem_used / hw.mem_total) * 100 : null} />
        {hw.battery !== null && <Meter title="Bateria" detail="Carga atual" value={hw.battery} />}
        {hw.disks.map((d) => (
          <Meter key={d.mount} title={`Disco ${d.mount}`} detail={`${gb(d.free)} livres de ${gb(d.total)}`} value={((d.total - d.free) / d.total) * 100} />
        ))}
      </div>
      <h3>Uso ao longo do tempo</h3>
      <div className="cards">
        <Graph title="Processador" points={history.map((p) => p[0])} />
        <Graph title="Memória" points={history.map((p) => p[1])} />
      </div>
      <h3>Saúde</h3>
      <Health />
      <h3>Especificações</h3>
      <p><button onClick={() => navigator.clipboard.writeText(specs(hw)).then(() => setCopied("Copiado!")).catch(() => setCopied("Não consegui copiar. Selecione o texto abaixo."))}>Copiar especificações</button> <span role="status">{copied}</span></p>
      <pre className="specs">{specs(hw)}</pre>
      <h3>Temperaturas</h3>
      {hw.temps.length === 0 ? <p>{NA}</p> : (
        <dl>{hw.temps.map((t, i) => <div key={i}><dt>{t.label}</dt><dd>{Math.round(t.celsius)} °C</dd></div>)}</dl>
      )}
    </>
  );
}
