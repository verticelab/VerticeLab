import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const src = fileURLToPath(new URL('..', import.meta.url));
const read = (p) => readFileSync(join(src, p), 'utf8');

test('VL-140: busca Ctrl+K uma só no desktop (topbar), sem duplicada na lateral', () => {
  const sidebar = read('template/components/Sidebar.svelte');
  const topbar = read('template/components/Topbar.svelte');
  assert.ok(!sidebar.includes('searchOpen.set(true)'), 'lateral voltou a ter busca');
  assert.ok(!sidebar.includes('aria-keyshortcuts'), 'lateral voltou a anunciar Ctrl+K');
  // Navegacao unica: uma busca na topbar, primitivo ui/SearchBox.
  assert.equal(topbar.match(/<SearchBox/g).length, 1);
  assert.match(read('ui/SearchBox.svelte'), /aria-keyshortcuts="Control\+K Meta\+K"/);
});

test('VL-140: Início com um h1 e um nome (sem Home duplicado)', () => {
  const home = read('template/views/HomeView.svelte');
  assert.ok(!home.includes("home.canvas"), 'HomeView voltou ao título Home');
  assert.ok(!home.includes("<h1>{$t('nav.home')}</h1>"), 'h1 duplicado com o titulo da topbar');
});

test('VL-149: detalhe de alerta num lugar só (centro), contador só no sino', () => {
  assert.equal(existsSync(join(src, 'template/components/NotificationsPanel.svelte')), false,
    'painel do sino voltou a duplicar o detalhe');
  assert.equal(existsSync(join(src, 'template/components/AlertBanner.svelte')), false,
    'banner do layout antigo voltou');
  for (const file of [
    'template/components/Topbar.svelte', 'template/mobile/MobileShell.svelte',
  ]) {
    const s = read(file);
    assert.ok(s.includes("activeRoute.set('alertas')"), `${file}: sino não abre o centro`);
    assert.ok(!s.includes('NotificationList'), `${file}: sino lista detalhe de novo`);
  }
  for (const file of [
    'template/views/OverviewView.svelte', 'template/views/OperationView.svelte',
    'template/mobile/MobileShell.svelte', 'components/widgets/AlertsWidget.svelte',
  ]) {
    const s = read(file);
    assert.ok(s.includes("activeRoute.set('alertas')"), `${file}: não aponta ao centro`);
    assert.ok(!s.includes('a.text'), `${file}: repete o texto do alerta`);
    assert.ok(!s.includes('NotificationList'), `${file}: lista detalhe fora do centro`);
  }
  const center = read('template/views/AlertsView.svelte');
  assert.ok(center.includes('NotificationList'), 'centro perdeu a lista de detalhe');
});
