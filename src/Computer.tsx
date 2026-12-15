import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Hw = {
  cpu: string; cpu_use: number; mem_total: number; mem_used: number;
  gpu: string | null; gpu_use: number | null; battery: number | null;
  disks: { mount: string; total: number; free: number }[];
  temps: { label: string; celsius: number }[];
};
const NA = "Não disponível";
const gb = (b: number) => `${(b / 1024 ** 3).toFixed(1).replace(".", ",")} GB`;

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
  const [hw, setHw] = useState<Hw | null>(null);
  const [error, setError] = useState("");

  useEffect(() => {
    let alive = true;
    let timer = 0;
    const load = () =>
      invoke<Hw>("hardware")
        .then((h) => { if (alive) { setHw(h); setError(""); } })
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
      <h3>Temperaturas</h3>
      {hw.temps.length === 0 ? <p>{NA}</p> : (
        <dl>{hw.temps.map((t, i) => <div key={i}><dt>{t.label}</dt><dd>{Math.round(t.celsius)} °C</dd></div>)}</dl>
      )}
    </>
  );
}
