<script>
  // Primitivo unico de botao (VL-143): alvo 44px, foco visivel, tokens.
  export let variant = 'default'; // default | primary | ghost
  export let pressed = undefined;
  export let title = undefined;
</script>

<button type="button" class="ui-btn {variant}" aria-pressed={pressed} {title} on:click>
  <slot />
</button>

<style>
  .ui-btn {
    min-height: 44px; display: inline-flex; align-items: center; gap: 7px;
    padding: 8px 14px; border: 1px solid var(--vl-border-strong); border-radius: var(--vl-radius-sm);
    background: var(--vl-surface-solid); color: var(--vl-text);
    font: inherit; font-size: var(--vl-font-base); font-weight: var(--vl-weight-medium); cursor: pointer;
  }
  .ui-btn:hover { background: var(--vl-surface-hover); }
  .ui-btn:focus-visible { outline: 3px solid var(--vl-accent); outline-offset: 2px; }
  .ui-btn.primary { background: var(--vl-accent); border-color: var(--vl-accent); color: var(--vl-on-accent); }
  .ui-btn.ghost { border-color: transparent; background: transparent; color: var(--vl-text-muted); }
  .ui-btn[aria-pressed='true'] { background: var(--vl-accent-soft); color: var(--vl-text); font-weight: var(--vl-weight-strong); }
</style>
