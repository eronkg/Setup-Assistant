// Controle: direcional move o foco, A confirma, B volta, LB/RB trocam de aba.
const SEL = "button:not(:disabled),input:not(:disabled),select:not(:disabled)";

export function startGamepad() {
  let last: boolean[] = [];
  let frame = 0;
  const move = (step: number) => {
    const all = Array.from(document.querySelectorAll<HTMLElement>(SEL)).filter((e) => e.offsetParent !== null);
    const i = all.indexOf(document.activeElement as HTMLElement);
    const next = all[i < 0 ? 0 : (i + step + all.length) % all.length];
    next?.focus();
    next?.scrollIntoView({ block: "center" });
  };
  const tab = (step: number) => {
    const items = Array.from(document.querySelectorAll<HTMLElement>("nav .item"));
    const i = items.findIndex((e) => e.classList.contains("active"));
    items[(i + step + items.length) % items.length]?.click();
  };
  const loop = () => {
    const pad = navigator.getGamepads?.().find(Boolean);
    if (pad && document.hasFocus()) {
      const now = pad.buttons.map((b) => b.pressed);
      const hit = (n: number) => now[n] && !last[n];
      const el = document.activeElement as HTMLElement | null;
      // Em listas e controles deslizantes, esquerda/direita mudam o valor.
      const adjust = (step: number) => {
        if (el instanceof HTMLSelectElement) { el.selectedIndex = Math.max(0, Math.min(el.length - 1, el.selectedIndex + step)); el.dispatchEvent(new Event("change", { bubbles: true })); }
        else move(step);
      };
      if (hit(12)) move(-1);
      if (hit(13)) move(1);
      if (hit(14)) adjust(-1);
      if (hit(15)) adjust(1);
      if (hit(0) && el && !(el instanceof HTMLSelectElement)) el.click();
      if (hit(1)) Array.from(document.querySelectorAll<HTMLElement>("section button")).find((b) => /^(←|Voltar)/.test(b.textContent ?? ""))?.click();
      if (hit(4)) tab(-1);
      if (hit(5)) tab(1);
      last = now;
    }
    // Sem controle ligado, o laço para e não gasta processador.
    frame = pad ? requestAnimationFrame(loop) : 0;
  };
  const wake = () => { if (!frame) loop(); };
  window.addEventListener("gamepadconnected", wake);
  loop();
  return () => { window.removeEventListener("gamepadconnected", wake); cancelAnimationFrame(frame); };
}
