import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Data = { battery: number | null; drives: { name: string; ok: boolean | null }[] };

export default function Health() {
  const [data, setData] = useState<Data | null>(null);
  const [error, setError] = useState("");
  useEffect(() => { invoke<Data>("health").then(setData).catch((e) => setError(`Não foi possível ler a saúde: ${e}`)); }, []);

  if (!data) return <p role="status">{error || "Verificando bateria e discos…"}</p>;
  return (
    <div className="cards">
      <div className="card">
        <div className="muted">Saúde da bateria</div>
        <strong>{data.battery === null ? "Não disponível" : `${Math.round(data.battery)}%`}</strong>
        <div className="muted">Capacidade em relação à de fábrica</div>
      </div>
      {data.drives.map((d, i) => (
        <div className="card" key={i}>
          <div className="muted">{d.name}</div>
          <strong className={d.ok === false ? "warn" : ""}>{d.ok === null ? "Não disponível" : d.ok ? "Saudável" : "Atenção"}</strong>
          <div className="muted">{d.ok === false ? "Faça backup dos seus arquivos." : "Estado informado pelo disco"}</div>
        </div>
      ))}
    </div>
  );
}
