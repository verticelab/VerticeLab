<script>
  // Primitivo de busca do topo: abre o Ctrl+K, nao busca sozinho.
  import { Search } from 'lucide-svelte';
  export let label;
  export let hint = '';
</script>

<button type="button" class="ui-search" aria-keyshortcuts="Control+K Meta+K" on:click>
  <Search size={17} />
  <span>{label}</span>
  {#if hint}<kbd>{hint}</kbd>{/if}
</button>

<style>
  .ui-search {
    flex: none; width: 340px; height: 44px;
    display: flex; align-items: center; gap: 9px; padding: 0 11px;
    border: 1px solid var(--vl-border-strong); border-radius: var(--vl-radius-sm);
    background: var(--vl-inset); color: var(--vl-text-muted);
    font: inherit; font-size: var(--vl-font-sm); cursor: pointer;
  }
  .ui-search span { flex: 1; min-width: 0; text-align: left; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .ui-search kbd {
    padding: 2px 6px; border: 1px solid var(--vl-border); border-radius: var(--vl-radius-sm);
    background: var(--vl-surface-hover); color: var(--vl-text-muted); font-size: var(--vl-font-xs);
  }
  .ui-search:focus-visible { outline: 3px solid var(--vl-accent); outline-offset: 2px; }
  @media (max-width: 1220px) { .ui-search { width: 220px; } }
</style>
