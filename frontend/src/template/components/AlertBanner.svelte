<script>
  // Banner de alertas ativos do layout operacional. Aparece por 10 segundos e
  // some sozinho; o mesmo assunto já visto não volta — só assunto novo,
  // severidade maior ou contagem materialmente maior faz reaparecer.
  // "Ignorar tudo" esconde na hora. O alerta continua aberto em Operação, nas
  // notificações e no contador do sino: só o banner sai da frente.
  import { onDestroy, onMount } from 'svelte';
  import { AlertTriangle, X } from 'lucide-svelte';
  import { alerts } from '../../lib/live.js';
  import {
    ALERT_BANNER_MS, alertBannerSignature, groupAlerts, hasNewBannerAlerts, pruneBannerSignature,
  } from '../../lib/alerts.js';
  import { activeRoute } from '../store.js';
  import { t } from '../../lib/i18n.js';

  const SEEN_KEY = 'verticelab.alertBannerSeen.v1';
  let seen = {};
  try { seen = JSON.parse(localStorage.getItem(SEEN_KEY) || '{}') || {}; } catch { seen = {}; }

  let visible = false;
  let remaining = ALERT_BANNER_MS;
  let paused = false;
  let shownSignature = '';
  let timer;

  $: grouped = groupAlerts($alerts.data?.alerts ?? []);
  $: signature = JSON.stringify(alertBannerSignature(grouped));

  function persistSeen() {
    try { localStorage.setItem(SEEN_KEY, JSON.stringify(seen)); } catch { /* sem storage, vale a sessão */ }
  }

  function markSeen() {
    seen = { ...pruneBannerSignature(seen, grouped), ...alertBannerSignature(grouped) };
    persistSeen();
  }

  function hide() {
    visible = false;
    markSeen();
  }

  // Assunto que sumiu sai do visto (se voltar, é episódio novo e avisa).
  // Assunto novo/pior com banner escondido: mostra e reinicia os 10 s.
  $: if (signature !== shownSignature) {
    const pruned = pruneBannerSignature(seen, grouped);
    if (JSON.stringify(pruned) !== JSON.stringify(seen)) { seen = pruned; persistSeen(); }
    if (grouped.length > 0 && hasNewBannerAlerts(seen, grouped)) {
      visible = true;
      remaining = ALERT_BANNER_MS;
      shownSignature = signature;
    } else if (grouped.length === 0) {
      visible = false;
      shownSignature = signature;
    }
  }

  onMount(() => {
    const TICK = 250;
    timer = setInterval(() => {
      if (!visible || paused || document.hidden) return;
      remaining -= TICK;
      if (remaining <= 0) hide();
    }, TICK);
  });
  onDestroy(() => clearInterval(timer));


</script>

{#if visible}
  <section
    class="alert-banner"
    aria-label={$t('alert.activeAria')}
    on:mouseenter={() => { paused = true; }}
    on:mouseleave={() => { paused = false; }}
    on:focusin={() => { paused = true; }}
    on:focusout={() => { paused = false; }}
    on:touchstart={() => { paused = true; }}
    on:touchend={() => { paused = false; }}
  >
    <div class="alert-summary">
      <AlertTriangle size={18} />
      <div>
        <strong>{$t('alert.openGeneric')}</strong>
        <span>{$t('alert.centerHint')}</span>
        <span>{$t('alert.healthyNoBanner')}</span>
      </div>
    </div>

    <button type="button" class="center-link" on:click={() => { hide(); activeRoute.set('alertas'); }}>
      {$t('alert.centerLink')}
    </button>

    <button type="button" class="dismiss" on:click={hide}>
      {$t('alert.ignoreAll')} <X size={15} />
    </button>
  </section>
{/if}

<style>
  .alert-banner {
    display: flex;
    align-items: stretch;
    gap: 18px;
    margin: 10px 14px 0;
    padding: 12px 16px;
    border: 1px solid rgba(239, 68, 68, .45);
    border-left: 3px solid var(--vl-red);
    border-radius: 8px;
    background: linear-gradient(90deg, rgba(239, 68, 68, .14), rgba(239, 68, 68, .05)), var(--vl-surface-solid);
    color: var(--vl-text);
  }
  .alert-summary { display: flex; gap: 10px; align-items: flex-start; min-width: 230px; color: var(--vl-red); }
  .alert-summary strong { display: block; color: var(--vl-text); font-size: 13px; margin-bottom: 3px; }
  .alert-summary span { display: block; color: var(--vl-text-muted); font-size: 11px; line-height: 1.45; }
  .center-link { align-self: center; }
  @media (max-width: 1100px) {
    .alert-banner { flex-wrap: wrap; }
  }
  @media (max-width: 700px) {
    .alert-banner { margin: 8px 10px 0; padding: 11px 12px; gap: 10px; }
    .alert-summary { min-width: 0; flex: 1; }
    .dismiss { min-height: 44px; }
    button { min-height: 44px; }
  }
</style>
