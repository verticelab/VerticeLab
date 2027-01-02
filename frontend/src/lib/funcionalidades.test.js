// Registro de funcionalidades: ativa nao some sem virar removida-aprovada.
// Falha se tela/hash/componente sumir, se o MD dessincronizar ou se o
// Ctrl+K parar de ler do registro.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { routeForHash } from './redesenho-nav.js';

const src = fileURLToPath(new URL('..', import.meta.url));
const repo = join(src, '..', '..');
const registro = JSON.parse(readFileSync(join(repo, 'docs/funcionalidades.json'), 'utf8'));

test('registro: ids unicos, ativa tem componente e hash que resolve', () => {
  const ids = registro.funcionalidades.map((f) => f.id);
  assert.equal(new Set(ids).size, ids.length, 'id duplicado');
  for (const f of registro.funcionalidades) {
    assert.ok(['ativa', 'removida-aprovada'].includes(f.estado), `${f.id}: estado invalido`);
    if (f.estado !== 'ativa') continue;
    assert.ok(f.componente && existsSync(join(src, f.componente)), `${f.id}: componente sumiu (${f.componente})`);
    if (f.tela) assert.ok(routeForHash(f.tela), `${f.id}: hash ${f.tela} nao resolve`);
  }
  for (const id of ['sistema-discos', 'discos-smart', 'historico', 'sistema-backups', 'sistema-ia']) {
    assert.equal(registro.funcionalidades.find((f) => f.id === id)?.estado, 'ativa', `${id} nao pode sumir`);
  }
});

test('registro: MD gerado e copia do front sincronizados; Ctrl+K le do registro', () => {
  const md = readFileSync(join(repo, 'docs/FUNCIONALIDADES.md'), 'utf8');
  for (const f of registro.funcionalidades) assert.ok(md.includes(`| ${f.id} |`), `MD sem ${f.id}: rode node docs/gerar-funcionalidades.mjs`);
  assert.equal(
    readFileSync(join(src, 'lib/funcionalidades.json'), 'utf8'),
    readFileSync(join(repo, 'docs/funcionalidades.json'), 'utf8'),
    'copia do front dessincronizada: rode node docs/gerar-funcionalidades.mjs',
  );
  const nav = readFileSync(join(src, 'template/nav.js'), 'utf8');
  assert.match(nav, /from '..\/lib\/funcionalidades\.json'/);
  assert.match(nav, /f\.ctrlk/);
});

test('ui/ primitivos e modulos/ compostos sao usados (contagem de usos)', () => {
  const walk = (dir) => readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? walk(join(dir, e.name)) : [join(dir, e.name)]);
  const files = walk(src).filter((f) => f.endsWith('.svelte'));
  const countUse = (name) => files.filter((f) => readFileSync(f, 'utf8').includes(`<${name}`)).length;
  assert.ok(countUse('ThemeToggle') >= 5, 'ThemeToggle pouco usado');
  assert.ok(countUse('TabBar') >= 1, 'TabBar sem uso');
  assert.ok(countUse('SearchBox') >= 1, 'SearchBox sem uso');
  assert.ok(countUse('IconButton') >= 1, 'IconButton sem uso');
  assert.ok(countUse('SystemTabs') >= 1, 'modulo Sistema sem uso');
  for (const p of ['ui/Button.svelte', 'ui/IconButton.svelte', 'ui/TabBar.svelte', 'ui/SearchBox.svelte', 'ui/EmptyState.svelte', 'modulos/sistema/SystemTabs.svelte']) {
    assert.ok(existsSync(join(src, p)), `${p} sumiu`);
  }
});
