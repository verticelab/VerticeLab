import { test } from 'node:test';
import assert from 'node:assert/strict';
import { get } from 'svelte/store';
import { dismissToast, runToastAction, showToast, toasts } from './toast.js';

test('toast entra na fila e sai ao dispensar', () => {
  const id = showToast('Link copiado', 'ok', 0);
  assert.equal(get(toasts).at(-1).text, 'Link copiado');
  dismissToast(id);
  assert.ok(!get(toasts).some((toast) => toast.id === id));
});

test('toast vazio não entra e a fila guarda no máximo três', () => {
  assert.equal(showToast('', 'ok', 0), null);
  const ids = ['a', 'b', 'c', 'd'].map((text) => showToast(text, 'ok', 0));
  assert.equal(get(toasts).length, 3);
  ids.forEach(dismissToast);
});

test('VL-144: toast com Desfazer roda a ação uma vez e sai da fila', async () => {
  let undone = 0;
  const id = showToast('jellyfin parado.', 'ok', 0, { label: 'Desfazer', run: () => { undone++; } });
  assert.equal(get(toasts).at(-1).action.label, 'Desfazer');
  assert.equal(await runToastAction(id), true);
  assert.equal(undone, 1);
  assert.ok(!get(toasts).some((toast) => toast.id === id));
  assert.equal(await runToastAction(id), false);
  assert.equal(undone, 1);
});

test('VL-144: ação inválida não vira botão de Desfazer', () => {
  const id = showToast('x', 'ok', 0, { label: 'Desfazer' });
  assert.equal(get(toasts).at(-1).action, null);
  dismissToast(id);
});
