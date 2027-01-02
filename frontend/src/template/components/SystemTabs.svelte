<script>
  // Abas do Sistema (redesenho): Resumo, Operação, Hosts, Backups, Rede,
  // IA do Hades e Configurações — tarefa com URL própria, não item de menu.
  // Ícone à esquerda do rótulo; nenhum badge de alerta aqui (contador é o sino).
  import { systemTabItemsFor } from '../nav.js';
  import { systemTabFor } from '../../lib/redesenho-nav.js';
  import { activeRoute, settingsSection } from '../store.js';
  import { me } from '../../lib/live.js';
  import { t } from '../../lib/i18n.js';

  $: current = systemTabFor($activeRoute, $settingsSection);
  $: tabs = systemTabItemsFor($me.data?.role);

  function go(tab) {
    if (tab.section) settingsSection.set(tab.section);
    activeRoute.set(tab.route);
  }
</script>

<nav class="system-tabs" aria-label={$t('rd.system.tabs')}>
  {#each tabs as tab (tab.id)}
    <button
      type="button"
      class:active={current === tab.id}
      aria-current={current === tab.id ? 'page' : undefined}
      on:click={() => go(tab)}
    >
      <svelte:component this={tab.icon} size={17} />
      <span>{$t(tab.labelKey)}</span>
    </button>
  {/each}
</nav>

<style>
  .system-tabs {
    /* Abas do Sistema fixas na barra: grudam no topo ao rolar, solidas. */
    position: sticky; top: 0; z-index: 20;
    display: flex; gap: 2px; flex-wrap: wrap;
    padding: 10px 18px 0;
    background: var(--vl-surface-solid);
    border-bottom: 1px solid var(--vl-border);
  }
  .system-tabs button {
    display: inline-flex; align-items: center; gap: 7px;
    min-height: 44px; padding: 8px 12px;
    border: 0; border-bottom: 2px solid transparent; border-radius: 7px 7px 0 0;
    background: transparent; color: var(--vl-text-muted);
    font: inherit; font-size: var(--vl-font-base); font-weight: var(--vl-weight-medium); cursor: pointer;
  }
  .system-tabs button:hover { background: var(--vl-surface-hover); color: var(--vl-text); }
  .system-tabs button.active {
    color: var(--vl-text); font-weight: var(--vl-weight-strong);
    border-bottom-color: var(--vl-accent);
  }
  .system-tabs button.active :global(.lucide) { color: var(--vl-accent); }
  @media (max-width: 768px) {
    .system-tabs { padding: 8px 2px 0; flex-wrap: nowrap; overflow-x: auto; scrollbar-width: none; max-width: calc(100vw - 32px); }
    .system-tabs::-webkit-scrollbar { display: none; }
    .system-tabs button { flex: none; min-height: 44px; }
  }
</style>
