import { useSyncExternalStore } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Item = { id: string; name: string; command: string; logo: string | null };
export type Action = "install" | "uninstall" | "update";
type State = { phase: "pick" | "confirm" | "run" | "done"; items: Item[]; current: string; line: string; action: Action; results: Record<string, string> };

const empty: State = { phase: "pick", items: [], current: "", line: "", action: "install", results: {} };
let state = empty;
let cancel = false;
const subs = new Set<() => void>();
const set = (p: Partial<State>) => { state = { ...state, ...p }; subs.forEach((f) => f()); };

export const useQueue = () => useSyncExternalStore((f) => { subs.add(f); return () => subs.delete(f); }, () => state);
export const confirm = (items: Item[], action: Action = "install") => set({ ...empty, phase: "confirm", items, action });
export const reset = () => set(empty);
export const stop = () => { cancel = true; };

listen<string>("progress", (e) => set({ line: e.payload }));

export async function run() {
  if (state.phase !== "confirm") return;
  cancel = false;
  set({ phase: "run" });
  for (const a of state.items) {
    let result = "Cancelado";
    if (!cancel) {
      set({ current: a.name, line: "" });
      try { await invoke("app_action", { id: a.id, action: state.action }); result = "Concluído"; }
      catch (e) { result = `Falhou: ${e}`; }
    }
    set({ results: { ...state.results, [a.id]: result } });
  }
  set({ phase: "done" });
}
