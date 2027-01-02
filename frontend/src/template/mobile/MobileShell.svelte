<script>
  // Celular, navegacao unica: barra de 5 lugares embaixo, topo so utilidade
  // (titulo do lugar, busca, sino, sol/lua, conta).
  import { Bell, FolderOpen, Home, LayoutGrid, Monitor, Search, Server, ShoppingBag } from 'lucide-svelte';
  import { activeRoute, searchOpen, settingsSection, themeState } from '../store.js';
  import { placeForRoute } from '../../lib/redesenho-nav.js';
  import AccountMenu from '../components/AccountMenu.svelte';
  import ThemeToggle from '../../ui/ThemeToggle.svelte';
  import { isAdmin, me } from '../../lib/live.js';
  import { unread } from '../../lib/notifications.js';
  import { t } from '../../lib/i18n.js';
  import Screen from '../Screen.svelte';
  import MobileApps from './MobileApps.svelte';
  import MobileStore from './MobileStore.svelte';

  $: PLACE_TABS = [
    { id: 'inicio', label: $t('nav.home'), icon: Home, route: 'inicio-apps' },
    { id: 'apps', label: $t('nav.gitops'), icon: LayoutGrid, route: 'apps' },
    { id: 'loja', label: $t('nav.store'), icon: ShoppingBag, route: 'loja', admin: true },
    { id: 'arquivos', label: $t('nav.files'), icon: FolderOpen, route: 'arquivos', admin: true },
    { id: 'sistema', label: $t('nav.group.system'), icon: Server, route: 'inicio' },
  ];
  $: placeTabs = PLACE_TABS.filter((tab) => !tab.admin || $isAdmin);
  $: currentPlace = placeForRoute($activeRoute, $settingsSection);
  $: initial = ($me.data?.username || '?').slice(0, 1).toUpperCase();
  let accountOpen = false;

  function exitPreview() {
    themeState.update((s) => ({ ...s, mobilePreview: false }));
  }
</script>

<div class="mobile-shell">
  <header class="m-header">
    <span class="m-place-title">{placeTabs.find((p) => p.id === currentPlace)?.label ?? $t('rd.alerts.title')}</span>
    <div class="m-head-btns">
      {#if $themeState.mobilePreview}
        <button type="button" class="m-icon-btn" on:click={exitPreview} title={$t('mobile.desktop')} aria-label={$t('mobile.desktop')}><Monitor size={18} /></button>
      {/if}
      <button type="button" class="m-icon-btn" aria-label={$t('mobile.search')} on:click={() => searchOpen.set(true)}><Search size={18} /></button>
      <button type="button" class="m-icon-btn" aria-label={$t('mobile.notifications')} on:click={() => { accountOpen = false; activeRoute.set('alertas'); }}>
        <Bell size={18} />
        {#if $unread.length}<span class="m-count">{$unread.length > 9 ? '9+' : $unread.length}</span>{/if}
      </button>
      <ThemeToggle />
      <span class="m-account-wrap">
        <button type="button" class="m-avatar-btn" aria-haspopup="menu" aria-expanded={accountOpen} aria-label={$t('top.accountMenu')} on:click={() => { accountOpen = !accountOpen; }}>{initial}</button>
        <span class="m-account-anchor"><AccountMenu open={accountOpen} onClose={() => { accountOpen = false; }} /></span>
      </span>
    </div>
  </header>

  <main class="m-content">
    {#if $activeRoute === 'apps'}
      <MobileApps />
    {:else if $activeRoute === 'loja'}
      <MobileStore />
    {:else}
      <Screen />
    {/if}
  </main>

  <nav class="m-bottom-nav" aria-label={$t('rd.nav.aria')}>
    {#each placeTabs as item (item.id)}
      <button type="button" class="m-tab" class:active={currentPlace === item.id} aria-current={currentPlace === item.id ? 'page' : undefined} on:click={() => activeRoute.set(item.route)}>
        <span class="m-tab-icon"><svelte:component this={item.icon} size={20} /></span>
        <span>{item.label}</span>
      </button>
    {/each}
  </nav>
</div>

<style>
  /* Paleta do celular = tokens do painel: claro/escuro e acento da conta
     valem aqui tambem, sem cor propria fora de token. */
  .mobile-shell {
    --mv-bg: var(--vl-bg); --mv-card: var(--vl-surface-solid); --mv-border: var(--vl-border); --mv-border-strong: var(--vl-border-strong);
    --mv-text: var(--vl-text); --mv-muted: var(--vl-text-muted); --mv-dim: var(--vl-text-dim);
    --mv-accent: var(--vl-accent); --mv-accent-soft: var(--vl-accent-soft); --mv-accent-text: var(--vl-accent-text);
    --mv-green: var(--vl-green); --mv-green-soft: var(--vl-green-soft);
    --mv-amber: var(--vl-amber); --mv-amber-soft: var(--vl-amber-soft);
    --mv-text-soft: var(--vl-text-muted); --mv-tile: var(--vl-surface-hover); --mv-avatar-bg: var(--vl-avatar-bg); --mv-avatar-text: var(--vl-text);
    --mv-link: var(--vl-blue); --mv-on-accent: var(--vl-on-accent); --mv-row-border: var(--vl-border); --mv-search-border: var(--vl-border-strong);
    --mv-nav-bg: var(--vl-surface-solid); --mv-selected-bg: var(--vl-accent-soft); --mv-selected-border: var(--vl-accent);
    --mv-action-text: var(--vl-text); --mv-action-border: var(--vl-border-strong);
    --mv-dot-green: var(--vl-green); --mv-dot-amber: var(--vl-amber); --mv-dot-gray: var(--vl-text-dim);
    --mv-nav-bg: #0d1118; --mv-selected-bg: #2a1620; --mv-selected-border: #5b2430; --mv-action-text: #f0f3f9;
    --mv-action-border: #2a3449; --mv-dot-green: #35c759; --mv-dot-amber: #f5a524; --mv-dot-gray: #5b6577;
    max-width: 720px; margin: 0 auto; overflow-x: hidden; min-height: 100dvh; display: flex; flex-direction: column;
    padding: env(safe-area-inset-top, 0px) 0 calc(78px + env(safe-area-inset-bottom, 0px));
    gap: 10px; background: var(--mv-bg); color: var(--mv-text);
  }
  .m-header { display: flex; align-items: center; justify-content: space-between; gap: 8px; min-height: 52px; padding: 0 8px 0 16px; border-bottom: 1px solid var(--mv-border); }
  .m-head-btns { display: flex; align-items: center; gap: 2px; flex: none; }
  .m-icon-btn { position: relative; width: 44px; height: 44px; border-radius: var(--vl-radius-md); border: 0; background: none; color: var(--mv-text-soft); display: grid; place-items: center; cursor: pointer; }
  .m-place-title { font-weight: 700; font-size: 17px; letter-spacing: -.2px; padding-left: 2px; }
  .m-account-wrap { position: relative; display: grid; place-items: center; }
  .m-avatar-btn { width: 44px; height: 44px; margin: 0; border: 0; border-radius: 50%; background: var(--mv-avatar-bg); color: var(--mv-avatar-text); display: grid; place-items: center; font: inherit; font-size: 13px; font-weight: 700; cursor: pointer; }
  .m-account-anchor { position: absolute; right: 0; top: calc(100% + 10px); }
  .m-account-anchor :global(.account-menu) { right: 0; top: 0; }
  .m-count { position: absolute; top: 2px; right: 2px; min-width: 18px; height: 18px; padding: 0 5px; border-radius: var(--vl-radius-md); background: var(--mv-accent); color: var(--mv-on-accent); font-size: 11px; font-weight: 700; line-height: 18px; text-align: center; }
  .m-content > :global(*) { min-width: 0; max-width: 100%; }
  .m-content { min-width: 0; max-width: 100vw; overflow-x: hidden; padding: 4px 16px 10px; display: flex; flex-direction: column; gap: 0; min-width: 0; }
  /* Barra inferior compacta, rente à borda, com safe-area: nada cortado atrás dela. */
  .m-bottom-nav {
    position: fixed; left: 0; right: 0; bottom: 0; z-index: 50;
    display: grid; grid-auto-flow: column; grid-auto-columns: minmax(0, 1fr);
    padding: 6px 8px calc(8px + env(safe-area-inset-bottom, 0px));
    border-top: 1px solid var(--mv-border); background: var(--mv-nav-bg);
  }
  @media (min-width: 721px) {
    .m-bottom-nav { left: 50%; right: auto; transform: translateX(-50%); width: 720px; }
  }
  .m-tab { min-height: 52px; background: transparent; border: 0; border-radius: var(--vl-radius-md); color: var(--mv-dim); display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2px; font: inherit; font-size: 10.5px; font-weight: 600; padding: 4px 2px; cursor: pointer; }
  .m-tab.active { color: var(--mv-accent-text); background: var(--mv-accent-soft); box-shadow: inset 0 3px 0 var(--mv-accent); }
  .m-tab-icon { position: relative; display: grid; }

  /* Peças compartilhadas das telas mobile v3. */
  :global(.mobile-shell .mv-title-row) { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; margin-top: 8px; }
  :global(.mobile-shell .mv-title-row h1) { margin: 0; font-size: 24px; letter-spacing: -.5px; }
  :global(.mobile-shell .mv-sub) { color: var(--mv-muted); font-size: 12.5px; margin-top: 2px; }
  :global(.mobile-shell .mv-card) { background: var(--mv-card); border: 1px solid var(--mv-border); border-radius: var(--vl-radius-md); padding: 14px; margin-top: 12px; }
  :global(.mobile-shell .mv-listcard) { background: var(--mv-card); border: 1px solid var(--mv-border); border-radius: var(--vl-radius-md); padding: 4px 13px; }
  :global(.mobile-shell .mv-sec) { font-size: 11px; font-weight: 700; letter-spacing: 1.1px; color: var(--mv-dim); text-transform: uppercase; display: flex; justify-content: space-between; align-items: center; margin: 18px 2px 8px; min-height: 24px; }
  :global(.mobile-shell .mv-sec button) { min-height: 44px; padding: 0 4px; border: 0; background: none; color: var(--mv-link); font: inherit; font-size: 12px; font-weight: 600; letter-spacing: 0; text-transform: none; cursor: pointer; }
  :global(.mobile-shell .mv-pill) { font-size: 11px; font-weight: 700; padding: 5px 10px; border-radius: var(--vl-radius-md); background: var(--mv-green-soft); color: var(--mv-green); white-space: nowrap; }
  :global(.mobile-shell .mv-pill.amber) { background: var(--mv-amber-soft); color: var(--mv-amber); }
  :global(.mobile-shell .mv-action) { min-height: 44px; font-size: 12.5px; font-weight: 600; color: var(--mv-action-text); background: var(--mv-tile); border: 1px solid var(--mv-action-border); padding: 7px 13px; border-radius: var(--vl-radius-md); cursor: pointer; display: inline-flex; align-items: center; gap: 6px; }
  :global(.mobile-shell .mv-row) { display: flex; align-items: center; gap: 11px; width: 100%; min-height: 57px; padding: 9px 2px; border: 0; border-bottom: 1px solid var(--mv-row-border); background: none; color: var(--mv-text); font: inherit; text-align: left; cursor: pointer; }
  :global(.mobile-shell .mv-row:last-child) { border-bottom: 0; }
  :global(.mobile-shell .mv-tile) { width: 38px; height: 38px; border-radius: var(--vl-radius-md); background: var(--mv-tile); display: grid; place-items: center; flex: none; position: relative; }
  :global(.mobile-shell .mv-name) { font-size: 14.5px; font-weight: 600; letter-spacing: -.1px; overflow-wrap: anywhere; }
  :global(.mobile-shell .mv-domain) { font-size: 12px; color: var(--mv-dim); margin-top: 1px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  :global(.mobile-shell .mv-grow) { flex: 1; min-width: 0; }
  :global(.mobile-shell .mv-val) { margin-left: auto; text-align: right; font-size: 12.5px; color: var(--mv-text-soft); flex: none; font-variant-numeric: tabular-nums; }
  :global(.mobile-shell .mv-val b) { color: var(--mv-text); font-size: 13.5px; }
  :global(.mobile-shell .mv-dot) { width: 8px; height: 8px; border-radius: 50%; background: var(--mv-dot-green); flex: none; }
  :global(.mobile-shell .mv-dot.amber) { background: var(--mv-dot-amber); }
  :global(.mobile-shell .mv-dot.gray) { background: var(--mv-dot-gray); }
  :global(.mobile-shell .mv-search) { display: flex; gap: 8px; margin-top: 12px; }
  :global(.mobile-shell .mv-searchbox) { flex: 1; min-width: 0; display: flex; align-items: center; gap: 8px; background: var(--mv-card); border: 1px solid var(--mv-search-border); border-radius: var(--vl-radius-md); padding: 0 13px; min-height: 44px; color: var(--mv-dim); }
  :global(.mobile-shell .mv-searchbox input) { flex: 1; min-width: 0; border: 0; background: none; color: var(--mv-text); font: inherit; font-size: 13.5px; min-height: 44px; }
  :global(.mobile-shell .mv-filterbtn) { min-height: 44px; background: var(--mv-card); border: 1px solid var(--mv-search-border); border-radius: var(--vl-radius-md); padding: 10px 13px; color: var(--mv-text); font: inherit; font-size: 13px; font-weight: 600; cursor: pointer; display: inline-flex; align-items: center; gap: 6px; }
  :global(.mobile-shell .mv-seg) { display: flex; background: var(--mv-card); border: 1px solid var(--mv-border); border-radius: var(--vl-radius-md); padding: 3px; margin-top: 10px; }
  :global(.mobile-shell .mv-seg button) { flex: 1; min-height: 44px; text-align: center; font: inherit; font-size: 12.5px; font-weight: 600; color: var(--mv-muted); padding: 7px 2px; border: 0; border-radius: var(--vl-radius-sm); background: none; cursor: pointer; white-space: nowrap; }
  :global(.mobile-shell .mv-seg button.sel) { background: var(--mv-selected-bg); color: var(--mv-accent-text); }
  :global(.mobile-shell .mv-chips) { display: flex; gap: 7px; margin-top: 11px; overflow-x: auto; padding-bottom: 2px; scrollbar-width: none; }
  :global(.mobile-shell .mv-chip) { min-height: 44px; font: inherit; font-size: 12.5px; font-weight: 600; color: var(--mv-text-soft); border: 1px solid var(--mv-border-strong); background: var(--mv-card); padding: 7px 13px; border-radius: var(--vl-radius-md); white-space: nowrap; cursor: pointer; }
  :global(.mobile-shell .mv-chip.sel) { background: var(--mv-selected-bg); border-color: var(--mv-selected-border); color: var(--mv-accent-text); }
  :global(.mobile-shell .mv-group) { display: flex; align-items: center; gap: 8px; width: 100%; min-height: 44px; margin: 10px 2px 0; padding: 0; border: 0; background: none; font: inherit; font-size: 11px; font-weight: 700; letter-spacing: 1.1px; color: var(--mv-dim); text-transform: uppercase; cursor: pointer; text-align: left; }
  :global(.mobile-shell .mv-count) { background: var(--mv-tile); border: 1px solid var(--mv-border-strong); color: var(--mv-text-soft); border-radius: var(--vl-radius-md); padding: 1px 8px; font-size: 11px; letter-spacing: 0; }
  :global(.mobile-shell .mv-group .mv-chev) { margin-left: auto; }
  :global(.mobile-shell .mv-empty) { margin: 12px 2px; font-size: 13px; color: var(--mv-muted); }
</style>
