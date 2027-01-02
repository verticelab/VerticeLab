// Template admin + cores [VL-139/141/142/148]: borda sólida com contraste
// mínimo, superfícies sólidas, item ativo legível no claro, grade estável,
// foco único e alvo de toque de 44px. Lê as fontes: regressão quebra aqui.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { contrast, toRgb } from './contrast.js';

const src = fileURLToPath(new URL('..', import.meta.url));
const read = (p) => readFileSync(join(src, p), 'utf8');

function tokens(block) {
  return Object.fromEntries([...block.matchAll(/(--vl-[a-z-]+):\s*(#[0-9a-fA-F]{6});/g)].map((m) => [m[1], m[2]]));
}

test('borda sólida 1px com contraste mínimo no claro e no escuro', () => {
  const css = read('template/template.css');
  const dark = tokens(css.slice(0, css.indexOf("[data-theme='light']")));
  const light = tokens(css.slice(css.indexOf("[data-theme='light']"), css.indexOf('@font-face')));
  for (const [name, t] of [['escuro', dark], ['claro', light]]) {
    assert.ok(contrast(toRgb(t['--vl-border']), toRgb(t['--vl-surface-solid'])) >= 1.5, `${name}: borda fraca demais`);
    assert.ok(contrast(toRgb(t['--vl-border-strong']), toRgb(t['--vl-surface-solid'])) >= 2, `${name}: borda forte fraca demais`);
  }
  assert.doesNotMatch(css, /border(?:-left|-right|-top|-bottom)?:\s*[2-9]px/);
});

test('item ativo e avatar por token, legíveis nos dois temas', () => {
  const css = read('template/template.css');
  const dark = tokens(css.slice(0, css.indexOf("[data-theme='light']")));
  const light = tokens(css.slice(css.indexOf("[data-theme='light']"), css.indexOf('@font-face')));
  assert.ok(contrast(toRgb('#f4f6f8'), toRgb(dark['--vl-nav-active-bg'])) >= 4.5);
  assert.ok(contrast(toRgb('#0f172a'), toRgb(light['--vl-nav-active-bg'])) >= 4.5);
  const sidebar = read('template/components/Sidebar.svelte');
  assert.match(sidebar, /\.nav-item\.active \{[\s\S]*?background: var\(--vl-nav-active-bg\)/);
  assert.doesNotMatch(sidebar, /#1a222e|#1b2430/);
  for (const file of ['template/components/Topbar.svelte', 'template/components/AccountMenu.svelte']) {
    assert.doesNotMatch(read(file), /#[0-9a-fA-F]{6}\b/, `${file} com cor fixa fora de token`);
  }
});

test('sidebar, topbar, modal e tabela sólidos; sombra só onde eleva', () => {
  const css = read('template/template.css');
  assert.match(css, /\.vl-overlay \{[^}]*background: var\(--vl-surface-solid\)/);
  assert.match(css, /\.vl-table-wrap \{[^}]*background: var\(--vl-surface-solid\)[^}]*border: 1px solid var\(--vl-border\)/);
  assert.doesNotMatch(css.match(/\.vl-glass \{[^}]*\}/)[0], /box-shadow/);
  assert.doesNotMatch(css.match(/\.vl-raised \{[^}]*\}/)[0], /box-shadow|backdrop-filter/);
  assert.match(read('template/components/Sidebar.svelte'), /background: var\(--vl-surface-solid\)/);
  assert.match(read('template/components/Topbar.svelte'), /\.topbar \{[^}]*background: var\(--vl-surface-solid\)/);
});

test('grade estável: largura máxima e colunas sem auto-fill', () => {
  const css = read('template/template.css');
  assert.match(css, /--vl-content-max: 1600px/);
  assert.doesNotMatch(css.replace(/\/\*[\s\S]*?\*\//g, ""), /auto-fill|auto-fit/);
  assert.match(read('template/AdminTemplate.svelte'), /max-width: var\(--vl-content-max\)/);
  assert.doesNotMatch(read('components/AppGrid.svelte').replace(/\/\*[\s\S]*?\*\//g, ''), /auto-fill|auto-fit/);
});

test('foco visível único global e alvo de toque de 44px', () => {
  const app = read('app.css');
  assert.match(app, /:focus-visible \{ outline: 3px solid var\(--vl-accent\); outline-offset: 2px; \}/);
  assert.match(app, /@media \(pointer: coarse\)[\s\S]*min-height: 44px/);
  const mobile = read('template/mobile/MobileShell.svelte');
  assert.doesNotMatch(mobile, /min-height: 4[0-3]px/);
  assert.doesNotMatch(mobile, /button:focus-visible \{ outline/);
  const css = read('template/template.css');
  assert.match(css, /\.mobile-shell \.vl-btn \{ min-height: 44px; \}/);
  assert.doesNotMatch(css, /\.vl-input,\n\.vl-select \{[^}]*outline: none/);
});

test('sol/lua em todas as telas: shells, login, modal e drawer', () => {
  const toggle = read('ui/ThemeToggle.svelte');
  assert.match(toggle, /width: 44px; height: 44px/);
  assert.match(toggle, /:focus-visible \{ outline: 3px solid var\(--vl-accent\)/);
  assert.match(toggle, /rd\.theme\.toggle/);
  assert.match(toggle, /markAppearancePending/);
  const count = (file) => (read(file).match(/<ThemeToggle/g) || []).length;
  assert.equal(count('template/components/Topbar.svelte'), 1, 'desktop navegacao unica');
  assert.equal(count('template/mobile/MobileShell.svelte'), 1, 'mobile navegacao unica');
  assert.match(read('template/AdminTemplate.svelte'), /<ThemeToggle floating \/>/, 'login/assistente sem shell');
  assert.equal(count('components/Modal.svelte'), 1, 'modais pelo Modal central');
  assert.equal(count('components/app-panel/AppPanel.svelte'), 1, 'drawer do app');
  assert.equal(count('components/SearchDialog.svelte'), 1, 'busca');
});

test('navegacao unica: sem Atual/Modulos, abas do Sistema fixas, tokens unicos', () => {
  for (const file of ['template/AdminTemplate.svelte', 'template/components/Topbar.svelte',
    'template/components/Sidebar.svelte', 'template/mobile/MobileShell.svelte', 'template/nav.js']) {
    assert.doesNotMatch(read(file), /'atual'|'modulos'|moduleSidebarFor|topTabsFor/, file);
  }
  const tabs = read('modulos/sistema/SystemTabs.svelte');
  assert.match(tabs, /<TabBar/);
  const tabbar = read('ui/TabBar.svelte');
  assert.match(tabbar, /position: sticky; top: 0/);
  assert.match(tabbar, /background: var\(--vl-surface-solid\)/);
  const css = read('template/template.css');
  for (const tok of ['--vl-font-base', '--vl-weight-medium', '--vl-weight-strong', '--vl-icon']) {
    assert.match(css, new RegExp(tok + ':'), tok);
  }
  assert.match(css, /\.lucide \{ stroke-width: 2; \}/);
  const dark = tokens(css.slice(css.indexOf("[data-theme='dark']"), css.indexOf("[data-theme='light']")));
  const light = tokens(css.slice(css.indexOf("[data-theme='light']"), css.indexOf('@font-face')));
  for (const [name, t] of [['escuro', dark], ['claro', light]]) {
    for (const fg of ['--vl-text', '--vl-text-muted', '--vl-text-dim']) {
      assert.ok(contrast(toRgb(t[fg]), toRgb(t['--vl-surface-solid'])) >= 4.5, `${name} ${fg} sem contraste`);
    }
  }
  assert.match(read('template/mobile/MobileShell.svelte'), /--mv-bg: var\(--vl-bg\)/);
});
