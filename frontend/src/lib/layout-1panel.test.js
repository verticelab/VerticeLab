// Layout 1Panel (VL-108/VL-119/VL-120): teto de radius, tema claro e menu IA.
// Lê os arquivos-fonte: se alguém voltar radius grande ou esconder a IA, quebra aqui.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { activeNavId } from './nav-rules.js';

const src = fileURLToPath(new URL('..', import.meta.url));
const read = (p) => readFileSync(join(src, p), 'utf8');

test('tokens de radius: item/botao 4, card 6, modal 8 no maximo', () => {
  const css = read('template/template.css');
  assert.match(css, /--vl-radius-sm: 4px/);
  assert.match(css, /--vl-radius-md: 6px/);
  assert.match(css, /--vl-radius-lg: 8px/);
});

test('nenhum border-radius fixo entre 9px e 49px (pilula de estado fica)', () => {
  const walk = (dir) => readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? walk(join(dir, e.name)) : [join(dir, e.name)]);
  for (const file of walk(src)) {
    if (!/\.(svelte|css)$/.test(file)) continue;
    for (const m of readFileSync(file, 'utf8').matchAll(/border-radius:\s*(\d+)px/g)) {
      const v = Number(m[1]);
      assert.ok(v <= 8 || v >= 50, `${file}: border-radius ${v}px acima do teto`);
    }
  }
});

test('tema claro tem estado próprio e seletor nativo herda o esquema', () => {
  const css = read('template/template.css');
  const light = css.slice(css.indexOf("[data-theme='light']"));
  for (const token of ['--vl-green:', '--vl-amber:', '--vl-red:', '--vl-blue:', '--vl-veil:']) {
    assert.ok(light.includes(token), `tema claro sem ${token}`);
  }
  assert.match(read('app.css'), /color-scheme: inherit/);
});

test('IA é aba do Sistema: busca, seção de Configurações e item aceso', () => {
  assert.match(read('lib/funcionalidades.json'), /"id": "sistema-ia"[\s\S]*?"section": "ia"/);
  assert.match(read('template/settings-sections.js'), /id: 'ia', icon: Sparkles, admin: true/);
  assert.match(read('template/views/SettingsView.svelte'), /current === 'ia'/);
  assert.equal(activeNavId('configuracoes', 'ia'), 'ia');
});

test('selecao ativa da lateral: barra 3px, fundo solido, sem pilula', () => {
  const sidebar = read('template/components/Sidebar.svelte');
  assert.match(sidebar, /\.nav-item\.active \{[\s\S]*?box-shadow: inset 3px 0 0 var\(--vl-accent\)/);
  assert.match(sidebar, /\.nav-item \{[\s\S]*?border-radius: var\(--vl-radius-sm\)/);
  assert.doesNotMatch(sidebar, /nav-item\.active::before/);
});
