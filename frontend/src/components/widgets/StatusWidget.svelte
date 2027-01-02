<script>
  // Estado de um container ou serviço.
  import { containers, routes } from '../../lib/live.js';
  import { statusLabel } from '../../lib/apps.js';
  import { t } from '../../lib/i18n.js';
  export let widget;

  $: container = widget.kind === 'container';
  $: source = container ? $containers : $routes;
  $: pool = container ? (source.data?.containers ?? []) : (source.data?.routes ?? []);
  $: item = pool.find((c) => c.name === widget.target || c.id === widget.target || c.key === widget.target);
  $: ok = item && (item.status === 'running' || item.ok);
  // [VL-140] Alvo que sumiu do servidor não é "fora do ar": é referência velha.
  $: gone = !item && !!source.data && !source.loading;
</script>

<section class="widget vl-glass">
  <div class="name">{widget.title}</div>
  <div class="muted">{container ? $t('hm.w.status.container') : $t('hm.w.status.service')}</div>
  <div class="muted">
    <span class="vl-dot {ok ? 'vl-dot-green' : gone ? '' : 'vl-dot-red'}"></span>
    {!item ? (gone ? $t('hm.w.status.gone') : $t('hm.w.status.reading')) : container ? statusLabel(item.status, $t) : ok ? $t('hm.w.status.online') : $t('hm.w.status.unavailable')}
  </div>
</section>

<style>
  .widget { display: flex; flex-direction: column; gap: 8px; min-width: 0; padding: 16px; border-radius: var(--vl-radius-md); }
  .name { font-size: 15px; font-weight: 600; overflow-wrap: anywhere; }
  .muted { display: flex; align-items: center; gap: 6px; margin: 0; font-size: 13px; color: var(--vl-text-muted); }
</style>
