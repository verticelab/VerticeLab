<script>
  // Topo da navegacao unica: so utilidade (titulo do lugar, busca Ctrl+K,
  // sino, sol/lua). Navegar e papel da lateral.
  import { Bell } from 'lucide-svelte';
  import SearchBox from '../../ui/SearchBox.svelte';
  import IconButton from '../../ui/IconButton.svelte';
  import ThemeToggle from '../../ui/ThemeToggle.svelte';
  import { placeForRoute, systemTabFor } from '../../lib/redesenho-nav.js';
  import { activeRoute, searchOpen, settingsSection } from '../store.js';
  import { unread } from '../../lib/notifications.js';
  import { t } from '../../lib/i18n.js';

  const isMac = /Mac|iPhone|iPad/.test(navigator.platform);
  // [VL-149] Contador so no sino; detalhe so no centro de alertas.
  $: unreadCount = $unread.length;
  $: placeTitleKey = {
    inicio: 'nav.home', apps: 'nav.gitops', loja: 'nav.store',
    arquivos: 'nav.files', sistema: 'nav.group.system',
  }[placeForRoute($activeRoute, $settingsSection)] ?? 'rd.alerts.title';
  $: tabTitleKey = {
    resumo: 'rd.tab.resumo', operacao: 'nav.ops', hosts: 'nav.hosts',
    backups: 'nav.backups', rede: 'nav.networkDomain', ia: 'nav.aiHades',
    configuracoes: 'nav.settings', discos: 'rd.tab.discos', historico: 'nav.history',
  }[systemTabFor($activeRoute, $settingsSection)];
</script>

<header class="topbar">
  <div class="page-title">
    <h1>{$t(placeTitleKey)}{#if tabTitleKey}<span class="title-sep">·</span>{$t(tabTitleKey)}{/if}</h1>
  </div>
  <SearchBox label={$t('rd.search')} hint={isMac ? '⌘K' : 'Ctrl K'} on:click={() => searchOpen.set(true)} />
  <div class="top-actions">
    <IconButton label={$t('nav.notifications')} on:click={() => activeRoute.set('alertas')}>
      <Bell size={18} />
      <span slot="badge">{#if unreadCount}<span class="bell-count">{unreadCount > 9 ? '9+' : unreadCount}</span>{/if}</span>
    </IconButton>
    <ThemeToggle />
  </div>
</header>

<style>
  .topbar {
    position: relative; z-index: 30; min-height: 64px;
    display: flex; align-items: center; gap: 10px; padding: 0 14px;
    border-bottom: 1px solid var(--vl-border);
    /* Topo solido [VL-139], igual a lateral. */
    background: var(--vl-surface-solid); color: var(--vl-text);
  }
  .page-title { flex: 1; min-width: 0; }
  .page-title h1 {
    margin: 0; font-size: var(--vl-font-lg); font-weight: var(--vl-weight-strong); letter-spacing: -.02em;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .title-sep { margin: 0 8px; color: var(--vl-text-dim); font-weight: var(--vl-weight-normal); }
  .top-actions { flex: none; display: flex; align-items: center; gap: 4px; }
  .bell-count {
    position: absolute; top: 2px; right: 2px; min-width: 16px; height: 16px; padding: 0 4px;
    display: grid; place-items: center; border-radius: 999px;
    background: var(--vl-accent); color: var(--vl-on-accent);
    font-size: var(--vl-font-xs); font-weight: var(--vl-weight-strong);
  }
</style>
