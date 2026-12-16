import { invoke } from "@tauri-apps/api/core";

// Guarda a última resposta para a tela abrir na hora; a atualização vem depois.
const store = new Map<string, unknown>();
export const last = <T,>(cmd: string) => (store.get(cmd) as T | undefined) ?? null;
export const fetchCached = <T,>(cmd: string) => invoke<T>(cmd).then((v) => { store.set(cmd, v); return v; });
