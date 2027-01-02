<script>
  // [VL-149] Widget de alertas na Home não repete o alerta: o detalhe mora
  // no centro de alertas; aqui fica só o atalho.
  import { ArrowRight, BellRing } from 'lucide-svelte';
  import { activeRoute } from '../../template/store.js';
  import { t, DICT } from '../../lib/i18n.js';
  export let widget;
  $: title = !widget.title || widget.title === DICT['pt-BR']['hm.wd.kind.alerts'] ? $t('hm.wd.kind.alerts') : widget.title;
</script>

<section class="widget vl-glass" aria-label={$t('hm.w.alerts.aria').replace('{title}', title)}>
  <header><strong><BellRing size={15} /> {title}</strong></header>
  <p>{$t('alert.centerHint')}</p>
  <button type="button" class="vl-btn vl-btn-sm" on:click={() => activeRoute.set('alertas')}>
    {$t('alert.centerLink')} <ArrowRight size={14} />
  </button>
</section>

<style>
  .widget { display: flex; flex-direction: column; gap: 10px; min-width: 0; padding: 16px; border-radius: var(--vl-radius-md); }
  header { font-size: 14px; }
  header strong { display: flex; align-items: center; gap: 7px; }
  p { margin: 0; font-size: 13px; color: var(--vl-text-muted); }
  .widget > .vl-btn { align-self: flex-start; }
</style>
