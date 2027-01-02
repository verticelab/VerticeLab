<script>
  // Lateral da navegacao unica: marca, 5 lugares, host e conta no rodape.
  import { Server } from 'lucide-svelte';
  import { placeItemsFor } from '../nav.js';
  import { appCount, placeForRoute } from '../../lib/redesenho-nav.js';
  import { activeRoute, hostDetail, settingsSection } from '../store.js';
  import { alerts, health, installedApps, me, network, system } from '../../lib/live.js';
  import { groupAlerts } from '../../lib/alerts.js';
  import { formatUptime } from '../../lib/host.js';
  import BrandMark from '../../components/BrandMark.svelte';
  import AccountMenu from './AccountMenu.svelte';
  import { t } from '../../lib/i18n.js';

  let accountOpen = false;
  $: groupedAlerts = groupAlerts($alerts.data?.alerts ?? []);
  $: places = placeItemsFor($me.data?.role);
  $: currentPlace = placeForRoute($activeRoute, $settingsSection);
  $: appsBadge = $installedApps.data ? appCount($installedApps.data) : null;
  $: hostName = $system.data?.hostname || 'Host';
  $: hostAddress = $network.data?.lan_ip || $network.data?.tailscale_ip || '';
  $: online = !!$system.data && !$system.error;
  $: initials = ($me.data?.username ?? '?').slice(0, 2).toUpperCase();

  function go(item) {
    if (item.admin && $me.data?.role !== 'admin' && item.fallback) {
      activeRoute.set(item.fallback);
      return;
    }
    if (item.section) settingsSection.set(item.section);
    activeRoute.set(item.route);
    if (item.detail) hostDetail.set(item.detail);
  }
</script>

<aside class="sidebar" aria-label={$t('rd.nav.aria')}>
  <button type="button" class="brand" aria-label={$t('nav.goHome')} on:click={() => activeRoute.set('inicio-apps')}>
    <span class="brand-mark"><BrandMark size={24} /></span>
    <span class="brand-copy">
      <strong>VerticeLab</strong>
      <small>Hades Tech</small>
    </span>
  </button>
  <!-- [VL-140] Busca Ctrl+K uma so: fica na topbar, junto do titulo e do sino. -->
  <nav class="nav-scroll places">
    {#each places as place (place.id)}
      <button
        type="button"
        class="nav-item"
        class:active={currentPlace === place.id}
        aria-current={currentPlace === place.id ? 'page' : undefined}
        on:click={() => go(place)}
      >
        <svelte:component this={place.icon} size={17} />
        <span>{$t(place.labelKey)}</span>
        {#if place.id === 'apps' && appsBadge}<small>{appsBadge}</small>{/if}
      </button>
    {/each}
  </nav>

  <div class="sidebar-footer">
    <button
      type="button"
      class="host-card"
      on:click={() => activeRoute.set($me.data?.role === 'admin' ? 'sistema-hosts' : 'operacao')}
      title={$t('nav.hosts')}
    >
      <span class="host-icon"><Server size={17} /></span>
      <span class="host-copy">
        <small class="you-are">{$t('rd.youAreIn')}</small>
        <strong>{hostName}</strong>
        {#if hostAddress}<small>{hostAddress}</small>{/if}
        <small class:online>
          <span class="vl-dot {online ? (groupedAlerts.length ? 'vl-dot-amber' : 'vl-dot-green') : 'vl-dot-red'}"></span>
          {online ? $t('sidebar.online') : $t('sidebar.noResponse')}
        </small>
        {#if $system.data?.uptime_seconds}
          <small>Uptime {formatUptime($system.data.uptime_seconds)}</small>
        {/if}
        {#if $health.data?.version}<small>VerticeLab v{$health.data.version}</small>{/if}
      </span>
    </button>
    <div class="account-wrap">
      <button
        type="button"
        class="account-btn"
        aria-haspopup="menu"
        aria-expanded={accountOpen}
        aria-label={$t('top.accountMenu')}
        on:click={() => { accountOpen = !accountOpen; }}
      >
        <span class="account-avatar" aria-hidden="true">{initials}</span>
        <span class="account-copy">
          <strong>{$me.data?.username ?? '—'}</strong>
          <small>{$me.data?.role === 'admin' ? $t('role.admin') : $t('role.user')}</small>
        </span>
      </button>
      <div class="account-menu-anchor">
        <AccountMenu open={accountOpen} onClose={() => { accountOpen = false; }} />
      </div>
    </div>
  </div>
</aside>

<style>
  .sidebar {
    width: 216px;
    flex: none;
    min-height: 0;
    display: flex;
    flex-direction: column;
    border-right: 1px solid var(--vl-border);
    /* Lateral sólida em todo shell [VL-139]: vidro fica no Início. */
    background: var(--vl-surface-solid);
    color: var(--vl-text);
  }
  .brand {
    display: flex; align-items: center; gap: 10px;
    padding: 16px 16px 12px; border: 0; background: none;
    color: inherit; font: inherit; text-align: left; cursor: pointer;
  }
  .brand-mark { color: var(--vl-accent); display: grid; place-items: center; }
  .brand-copy { display: grid; line-height: 1.15; }
  .brand-copy strong { font-size: var(--vl-font-lg); font-weight: var(--vl-weight-strong); letter-spacing: -.02em; }
  .brand-copy small { color: var(--vl-text-muted); font-size: 11px; }
  .nav-scroll { flex: 1; min-height: 0; overflow-y: auto; padding: 18px 10px 12px; }
  .nav-scroll.places { padding-top: 2px; }
  .nav-item {
    position: relative; width: 100%; min-height: 44px; display: flex; align-items: center; gap: 11px;
    padding: 8px 11px; border: 0; border-radius: var(--vl-radius-sm); background: transparent;
    color: var(--vl-text-muted); font: inherit; font-size: var(--vl-font-md); font-weight: var(--vl-weight-medium);
    text-align: left; cursor: pointer;
  }
  .nav-item span { flex: 1; min-width: 0; }
  .nav-item small {
    min-width: 22px; padding: 2px 6px; border-radius: var(--vl-radius-sm);
    background: var(--vl-surface-hover); color: var(--vl-text-muted);
    font-size: 10px; font-weight: 700; text-align: center;
  }
  .nav-item:hover { background: var(--vl-surface-hover); color: var(--vl-text); }
  /* Selecao ativa: barra lateral 3px + fundo solido discreto, sem pilula. */
  .nav-item.active {
    background: var(--vl-nav-active-bg); color: var(--vl-text);
    font-weight: var(--vl-weight-strong);
    box-shadow: inset 3px 0 0 var(--vl-accent);
  }
  .nav-item.active :global(.lucide) { color: var(--vl-accent); }
  .sidebar-footer { padding: 12px 10px 14px; border-top: 1px solid var(--vl-border); display: grid; gap: 8px; }
  .host-card {
    width: 100%; display: flex; gap: 10px; padding: 11px;
    border: 1px solid var(--vl-border); border-radius: var(--vl-radius-sm);
    background: var(--vl-inset); color: inherit; font: inherit; text-align: left; cursor: pointer;
  }
  .host-card:hover { border-color: var(--vl-border-strong); background: var(--vl-surface-hover); }
  .host-icon {
    flex: none; width: 32px; height: 32px; display: grid; place-items: center;
    border: 1px solid var(--vl-border); border-radius: var(--vl-radius-sm); color: var(--vl-text-muted);
  }
  .host-copy { min-width: 0; display: grid; gap: 2px; }
  .host-copy strong { font-size: 12px; overflow-wrap: anywhere; }
  .host-copy small { display: flex; align-items: center; gap: 6px; color: var(--vl-text-muted); font-size: 10px; }
  .host-copy small.online { color: var(--vl-green); }
  .host-copy .you-are { text-transform: uppercase; letter-spacing: .06em; font-size: 9px; }
  .account-wrap { position: relative; }
  .account-btn {
    width: 100%; display: flex; align-items: center; gap: 10px;
    padding: 8px 10px; min-height: 48px;
    border: 0; border-radius: var(--vl-radius-sm); background: transparent;
    color: inherit; font: inherit; text-align: left; cursor: pointer;
  }
  .account-btn:hover { background: var(--vl-surface-hover); }
  .account-avatar {
    flex: none; width: 32px; height: 32px; display: grid; place-items: center;
    border-radius: 50%; background: var(--vl-avatar-bg); color: var(--vl-text);
    font-size: 11px; font-weight: var(--vl-weight-strong);
  }
  .account-copy { min-width: 0; display: grid; line-height: 1.2; }
  .account-copy strong { font-size: 13px; overflow-wrap: anywhere; }
  .account-copy small { color: var(--vl-text-muted); font-size: 11px; }
  .account-menu-anchor { position: absolute; left: 0; bottom: calc(100% + 8px); }
  .account-menu-anchor :global(.account-menu) { left: 0; bottom: 0; }
</style>
