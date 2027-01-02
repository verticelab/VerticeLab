<script>
  // Primitivo de abas: lista fixa, ativa sublinhada, rolagem no celular.
  // items: [{ id, label, icon }] - quem monta e o modulo do dominio.
  export let items = [];
  export let current = '';
  export let label = '';
  export let onSelect = () => {};
</script>

<nav class="ui-tabbar" aria-label={label}>
  {#each items as item (item.id)}
    <button
      type="button"
      class:active={current === item.id}
      aria-current={current === item.id ? 'page' : undefined}
      on:click={() => onSelect(item)}
    >
      {#if item.icon}<svelte:component this={item.icon} size={17} />{/if}
      <span>{item.label}</span>
    </button>
  {/each}
</nav>

<style>
  .ui-tabbar {
    position: sticky; top: 0; z-index: 20;
    display: flex; gap: 2px; flex-wrap: wrap;
    padding: 10px 18px 0;
    background: var(--vl-surface-solid);
    border-bottom: 1px solid var(--vl-border);
  }
  .ui-tabbar button {
    display: inline-flex; align-items: center; gap: 7px;
    min-height: 44px; padding: 8px 12px;
    border: 0; border-bottom: 2px solid transparent; border-radius: var(--vl-radius-sm) var(--vl-radius-sm) 0 0;
    background: transparent; color: var(--vl-text-muted);
    font: inherit; font-size: var(--vl-font-base); font-weight: var(--vl-weight-medium); cursor: pointer;
  }
  .ui-tabbar button:hover { background: var(--vl-surface-hover); color: var(--vl-text); }
  .ui-tabbar button:focus-visible { outline: 3px solid var(--vl-accent); outline-offset: -3px; }
  .ui-tabbar button.active { color: var(--vl-text); font-weight: var(--vl-weight-strong); border-bottom-color: var(--vl-accent); }
  .ui-tabbar button.active :global(.lucide) { color: var(--vl-accent); }
  @media (max-width: 768px) {
    .ui-tabbar { padding: 8px 2px 0; flex-wrap: nowrap; overflow-x: auto; scrollbar-width: none; max-width: calc(100vw - 32px); }
    .ui-tabbar::-webkit-scrollbar { display: none; }
    .ui-tabbar button { flex: none; }
  }
</style>
