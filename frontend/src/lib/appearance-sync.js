// Aparência da conta no servidor [VL-139]: o servidor manda, o
// localStorage é só cache para a primeira pintura. Sem nada salvo na
// conta, a escolha local sobe uma vez (como os widgets fizeram).
import { sanitizeTheme } from './theme-state.js';

export const PENDING_KEY = 'vl-appearance-pending';

/** Escolha feita sem sessao (login): ao entrar, ela sobe para a conta. */
export function markAppearancePending() {
  try { localStorage.setItem(PENDING_KEY, '1'); } catch { /* sem armazenamento: vale nesta aba */ }
}
export function appearancePending() {
  try { return localStorage.getItem(PENDING_KEY) === '1'; } catch { return false; }
}
export function clearAppearancePending() {
  try { localStorage.removeItem(PENDING_KEY); } catch { /* idem */ }
}

const FIELDS = ['layout', 'shell', 'shellChosen', 'mode', 'accent', 'textColor', 'wallpaperId', 'blur', 'transparency', 'iconStyle'];

/** Só os campos da aparência, sanitizados: mobilePreview e afins ficam fora. */
export function appearancePayload(state) {
  const clean = sanitizeTheme(state);
  return Object.fromEntries(FIELDS.map((f) => [f, clean[f]]));
}

export function sameAppearance(a, b) {
  return JSON.stringify(appearancePayload(a)) === JSON.stringify(appearancePayload(b));
}

/**
 * Decide a abertura: com aparência na conta, ela vale (cache atualizado);
 * sem, a local sobe. Devolve { apply, push } — um dos dois, nunca os dois.
 */
export function planAppearanceSync(local, server, pending = false) {
  if (pending) return { apply: null, push: appearancePayload(local) };
  if (server && typeof server === 'object') {
    return { apply: appearancePayload(server), push: null };
  }
  return { apply: null, push: appearancePayload(local) };
}

/**
 * Liga a store ao servidor: busca uma vez, aplica ou sobe, e depois grava
 * cada troca com espera curta (arrastar o slider não vira uma rajada).
 * Falha de rede não trava a tela: o cache local continua valendo e a
 * próxima troca tenta de novo.
 */
export function syncAppearance({ store, load, save, delay = 600, setTimeoutFn = setTimeout, clearTimeoutFn = clearTimeout, pending = appearancePending, clearPending = clearAppearancePending }) {
  let ready = false;
  let applying = false;
  let timer = null;
  let lastSent = null;

  const push = (state) => {
    const payload = appearancePayload(state);
    if (lastSent && sameAppearance(payload, lastSent)) return;
    lastSent = payload;
    Promise.resolve(save(payload)).then(() => clearPending()).catch(() => { lastSent = null; });
  };

  const unsubscribe = store.subscribe((state) => {
    if (!ready || applying) return;
    if (timer) clearTimeoutFn(timer);
    timer = setTimeoutFn(() => { timer = null; push(state); }, delay);
  });

  const started = (async () => {
    try {
      const server = await load();
      const plan = planAppearanceSync(currentOf(store), server, pending());
      if (plan.apply) {
        applying = true;
        store.update((s) => ({ ...s, ...plan.apply }));
        applying = false;
        lastSent = plan.apply;
      } else if (plan.push) {
        push(plan.push);
      }
    } catch {
      // Sem servidor agora: fica o cache; a próxima troca grava.
    }
    ready = true;
  })();

  return { started, stop: () => { if (timer) clearTimeoutFn(timer); unsubscribe(); } };
}

function currentOf(store) {
  let value;
  const off = store.subscribe((v) => { value = v; });
  off();
  return value;
}
