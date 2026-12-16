import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import Apps from "./Apps";
import Tools from "./Tools";
import DeviceArt from "./DeviceArt";

type Prof = {
  device: { kind: string; model: string };
  recommended: string[]; tips: string[];
  tools: { name: string; ok: boolean }[];
};
const KIND: Record<string, [string, string]> = { handheld: ["🎮", "Portátil"], laptop: ["💻", "Notebook"], desktop: ["🖥️", "Desktop"] };

export default function Gaming() {
  const [p, setP] = useState<Prof | null>(null);
  const [error, setError] = useState("");
  useEffect(() => {
    invoke<Prof>("gaming_profile").then(setP).catch((e) => setError(`Não foi possível analisar o aparelho: ${e}`));
  }, []);

  if (!p) return <p role="status">{error || "Analisando o aparelho…"}</p>;
  const [icon, label] = KIND[p.device.kind] ?? KIND.desktop;

  return (
    <>
      <div className="hero">
        <div className="card fact"><div className="muted">Aparelho detectado</div><strong>{icon} {p.device.model}</strong><span className="muted">{label}</span></div>
        {p.tools.length > 0 && (
          <div className="card fact">
            <div className="muted">Ferramentas do sistema</div>
            {p.tools.map((t) => <div className="tool" key={t.name}>{t.ok ? "✅" : "▫️"} {t.name} <span className="muted">{t.ok ? "encontrado" : "não encontrado"}</span></div>)}
          </div>
        )}
        <DeviceArt kind={p.device.kind} />
      </div>
      <Tools group="game" />
      <h3>Recomendações para o seu aparelho</h3>
      <ul className="tips">{p.tips.map((t) => <li key={t}>{t}</li>)}</ul>
      <h3>Launchers e ferramentas</h3>
      <Apps only="Gaming" recommended={p.recommended} />
    </>
  );
}
