<script>
  // Primitivo de vazio: titulo, explicacao curta e acao opcional.
  export let title;
  export let text = '';
</script>

<div class="ui-empty" role="status">
  <strong>{title}</strong>
  {#if text}<p>{text}</p>{/if}
  <slot />
</div>

<style>
  .ui-empty {
    display: grid; gap: 6px; justify-items: start;
    padding: 18px; border: 1px solid var(--vl-border); border-radius: var(--vl-radius-md);
    background: var(--vl-surface-solid); color: var(--vl-text);
    font-size: var(--vl-font-base);
  }
  .ui-empty p { margin: 0; color: var(--vl-text-muted); }
</style>
