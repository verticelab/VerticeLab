<script>
  // Primitivo de botao so icone: 44x44, rotulo obrigatorio, foco visivel.
  export let label;
  export let title = undefined;
</script>

<button type="button" class="ui-icon-btn" aria-label={label} title={title ?? label} on:click>
  <slot />
  <slot name="badge" />
</button>

<style>
  .ui-icon-btn {
    position: relative; flex: none; width: 44px; height: 44px;
    display: grid; place-items: center; padding: 0;
    border: 1px solid transparent; border-radius: var(--vl-radius-md);
    background: transparent; color: var(--vl-text-muted); cursor: pointer;
  }
  .ui-icon-btn:hover { background: var(--vl-surface-hover); color: var(--vl-text); }
  .ui-icon-btn:focus-visible { outline: 3px solid var(--vl-accent); outline-offset: 2px; }
</style>
