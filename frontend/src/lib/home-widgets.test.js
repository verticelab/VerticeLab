import { test } from 'node:test';
import assert from 'node:assert/strict';
import { hasSingletonWidget, visibleHomeWidgets } from './home-widgets.js';

test('VL-140: Pomodoro duplicado mostra um só, o primeiro', () => {
  const widgets = [
    { id: 1, kind: 'pomodoro', title: 'Pomodoro' },
    { id: 2, kind: 'notes', title: 'Nota' },
    { id: 3, kind: 'pomodoro', title: 'Pomodoro' },
  ];
  assert.deepEqual(visibleHomeWidgets(widgets).map((w) => w.id), [1, 2]);
  assert.equal(hasSingletonWidget(widgets, 'pomodoro'), true);
  assert.equal(hasSingletonWidget(widgets, 'notes'), false);
});

test('VL-140: status quebrado (alvo sumiu) sai da Home; sem leitura, fica', () => {
  const widgets = [
    { id: 1, kind: 'container', target: 'vertice', title: 'vertice' },
    { id: 2, kind: 'container', target: 'jellyfin', title: 'jellyfin' },
    { id: 3, kind: 'service', target: 'sumiu', title: 'sumiu' },
  ];
  const shown = visibleHomeWidgets(widgets, {
    containers: [{ name: 'jellyfin' }],
    routes: [{ name: 'painel' }],
  });
  assert.deepEqual(shown.map((w) => w.id), [2]);
  // Leitura ainda não chegou (null): nada some por engano.
  assert.deepEqual(visibleHomeWidgets(widgets).map((w) => w.id), [1, 2, 3]);
});

test('VL-140: tarefas vazias duplicadas continuam escondidas', () => {
  const widgets = [
    { id: 1, kind: 'tasks', items: [] },
    { id: 2, kind: 'tasks', items: [{ text: 'x' }] },
  ];
  assert.deepEqual(visibleHomeWidgets(widgets).map((w) => w.id), [2]);
  assert.equal(visibleHomeWidgets(null), null);
});
