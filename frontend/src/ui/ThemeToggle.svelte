<script>
  // Sol/lua em todas as telas (pedido 2027-01-02): mesmo botao no shell
  // desktop/mobile, nas telas sem shell (login, assistente) e dentro de
  // modais/drawers. Troca instantanea; persiste no cache local e, com
  // sessao, na conta via /api/appearance [VL-139]. Sem sessao, a escolha
  // fica pendente e sobe ao entrar (appearance-sync).
  import { Moon, Sun } from 'lucide-svelte';
  import { themeState } from '../template/store.js';
  import { markAppearancePending } from '../lib/appearance-sync.js';
  import { t } from '../lib/i18n.js';
  export let floating = false;
  function toggle() {
    markAppearancePending();
    themeState.update((s) => ({ ...s, mode: s.mode === 'dark' ? 'light' : 'dark' }));
  }
</script>

<button
  type="button"
  class="theme-toggle"
  class:floating
  aria-label={$t('rd.theme.toggle')}
  title={$t('rd.theme.toggle')}
  aria-pressed={$themeState.mode === 'light'}
  on:click={toggle}
>
  {#if $themeState.mode === 'dark'}<Sun size={18} />{:else}<Moon size={18} />{/if}
</button>

<style>
  .theme-toggle {
    flex: none; width: 44px; height: 44px; min-width: 44px; min-height: 44px;
    display: grid; place-items: center; padding: 0;
    border: 1px solid transparent; border-radius: var(--vl-radius-md);
    background: transparent; color: var(--vl-text-muted); cursor: pointer;
  }
  .theme-toggle:hover { background: var(--vl-surface-hover); color: var(--vl-text); }
  .theme-toggle:focus-visible { outline: 3px solid var(--vl-accent); outline-offset: 2px; }
  .theme-toggle.floating {
    position: fixed; top: calc(12px + env(safe-area-inset-top)); right: calc(12px + env(safe-area-inset-right));
    z-index: 90; border-color: var(--vl-border-strong);
    background: var(--vl-surface-solid); color: var(--vl-text);
  }
</style>
