import { useEffect, useState, useSyncExternalStore } from "react";
import { invoke } from "@tauri-apps/api/core";

type Task = { id: string; name: string; desc: string; command: string };

// Estado fora do componente para não se perder ao trocar de tela.
let status: Record<string, string> = {};
const subs = new Set<() => void>();
const mark = (id: string, v: string) => { status = { ...status, [id]: v }; subs.forEach((f) => f()); };

async function run(id: string) {
  mark(id, "Executando…");
  try { await invoke("run_task", { id }); mark(id, "Concluído"); }
  catch (e) { mark(id, `Falhou: ${e}`); }
}

export default function Maintenance() {
  const [tasks, setTasks] = useState<Task[] | null>(null);
  const [error, setError] = useState("");
  const [asking, setAsking] = useState("");
  const st = useSyncExternalStore((f) => { subs.add(f); return () => subs.delete(f); }, () => status);
  useEffect(() => { invoke<Task[]>("tasks_list").then(setTasks).catch((e) => setError(`Não foi possível listar as tarefas: ${e}`)); }, []);

  if (!tasks) return <p role="status">{error || "Carregando…"}</p>;
  const busy = Object.values(st).includes("Executando…");

  return (
    <div className="cards">
      {tasks.map((t) => (
        <div className="card fact" key={t.id}>
          <strong>{t.name}</strong>
          <span className="muted">{t.desc}</span>
          {asking === t.id ? (
            <>
              <small className="muted">{t.command}</small>
              <button className="primary" disabled={busy} onClick={() => { setAsking(""); run(t.id); }}>Confirmar</button>
              <button className="ghost" onClick={() => setAsking("")}>Voltar</button>
            </>
          ) : (
            <button disabled={busy} onClick={() => setAsking(t.id)}>Executar</button>
          )}
          {st[t.id] && <small role="status">{st[t.id]}</small>}
        </div>
      ))}
    </div>
  );
}
