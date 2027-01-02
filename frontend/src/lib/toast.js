// Toasts do painel: feedback curto e visível (ex.: link copiado). Um só lugar,
// para copiar nunca ser silencioso. A fila é pura e testada em toast.test.js.
// [VL-144] Toast pode nomear o objeto e oferecer Desfazer quando a ação é
// reversível de verdade (quem chama decide; apagar não ganha undo inventado).
import { get, writable } from 'svelte/store';

export const TOAST_MS = 3200;
export const TOAST_ACTION_MS = 8000;
let nextId = 1;
export const toasts = writable([]);

// action: { label, run } opcional. Com ação, o toast fica mais tempo na tela.
export function showToast(text, tone = 'ok', ms = TOAST_MS, action = null) {
  if (!text) return null;
  const id = nextId++;
  const cleanAction = action?.label && typeof action.run === 'function' ? action : null;
  toasts.update((list) => [...list.slice(-2), { id, text, tone, action: cleanAction }]);
  const wait = ms === TOAST_MS && cleanAction ? TOAST_ACTION_MS : ms;
  if (wait > 0 && typeof setTimeout === 'function') {
    setTimeout(() => dismissToast(id), wait);
  }
  return id;
}

export function dismissToast(id) {
  toasts.update((list) => list.filter((toast) => toast.id !== id));
}

// Desfazer: roda a ação uma vez e tira o toast da frente, dê certo ou não
// (a falha do desfazer aparece no feedback de quem executa a ação inversa).
export async function runToastAction(id) {
  const toast = get(toasts).find((item) => item.id === id);
  if (!toast?.action) return false;
  dismissToast(id);
  await toast.action.run();
  return true;
}
