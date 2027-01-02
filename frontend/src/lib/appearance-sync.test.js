import test from 'node:test';
import assert from 'node:assert/strict';

// Store mínima com a mesma cara da do Svelte, sem depender do pacote.
function writable(initial) {
  let value = initial;
  const subs = new Set();
  return {
    subscribe(fn) { subs.add(fn); fn(value); return () => subs.delete(fn); },
    update(fn) { value = fn(value); for (const sub of subs) sub(value); },
    get current() { return value; },
  };
}
const get = (store) => store.current;
import { appearancePayload, planAppearanceSync, syncAppearance } from './appearance-sync.js';
import { THEME_DEFAULTS, LAYOUT_VERSION } from './theme-state.js';

const local = { ...THEME_DEFAULTS, mode: 'light', accent: '#2563EB', mobilePreview: true };

test('payload leva só a aparência, sem estado de tela', () => {
  const payload = appearancePayload(local);
  assert.equal(payload.mode, 'light');
  assert.equal('mobilePreview' in payload, false);
  assert.equal(payload.layout, LAYOUT_VERSION);
});

test('conta com aparência manda; conta vazia recebe a local uma vez', () => {
  const server = { ...THEME_DEFAULTS, mode: 'dark', wallpaperId: 'red-ferrari' };
  assert.deepEqual(planAppearanceSync(local, server).apply, appearancePayload(server));
  assert.equal(planAppearanceSync(local, server).push, null);
  assert.equal(planAppearanceSync(local, null).apply, null);
  assert.deepEqual(planAppearanceSync(local, null).push, appearancePayload(local));
});

test('abertura aplica a conta sem ecoar de volta; troca grava com espera', async () => {
  const store = writable({ ...local });
  const saved = [];
  const timers = [];
  const sync = syncAppearance({
    store,
    load: async () => ({ ...THEME_DEFAULTS, mode: 'dark', accent: '#0D9488' }),
    save: async (p) => { saved.push(p); },
    setTimeoutFn: (fn) => { timers.push(fn); return timers.length; },
    clearTimeoutFn: () => {},
  });
  await sync.started;
  assert.equal(get(store).mode, 'dark');
  assert.equal(get(store).mobilePreview, true);
  assert.deepEqual(saved, []);
  store.update((s) => ({ ...s, mode: 'light' }));
  store.update((s) => ({ ...s, blur: 4 }));
  assert.equal(timers.length, 2);
  timers.at(-1)();
  await Promise.resolve();
  assert.equal(saved.length, 1);
  assert.equal(saved[0].mode, 'light');
  assert.equal(saved[0].blur, 4);
  sync.stop();
});

test('sem servidor na abertura, fica o cache e a troca tenta gravar', async () => {
  const store = writable({ ...local });
  const saved = [];
  const timers = [];
  const sync = syncAppearance({
    store,
    load: async () => { throw new Error('offline'); },
    save: async (p) => { saved.push(p); },
    setTimeoutFn: (fn) => { timers.push(fn); return timers.length; },
    clearTimeoutFn: () => {},
  });
  await sync.started;
  assert.equal(get(store).mode, 'light');
  store.update((s) => ({ ...s, accent: '#7C3AED' }));
  timers.at(-1)();
  await Promise.resolve();
  assert.equal(saved[0].accent, '#7C3AED');
  sync.stop();
});

test('escolha no login (pendente) sobe para a conta ao entrar e limpa a marca', async () => {
  const store = writable({ ...local, mode: 'light' });
  const saved = [];
  let cleared = 0;
  const sync = syncAppearance({
    store,
    load: async () => ({ ...THEME_DEFAULTS, mode: 'dark' }),
    save: async (p) => { saved.push(p); },
    pending: () => true,
    clearPending: () => { cleared += 1; },
  });
  await sync.started;
  await Promise.resolve();
  assert.equal(get(store).mode, 'light');
  assert.equal(saved.length, 1);
  assert.equal(saved[0].mode, 'light');
  assert.equal(cleared, 1);
  sync.stop();
});
