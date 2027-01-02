<script>
  // Pergunta curta da telemetria opt-in: discreta, sem modal. Aparece uma
  // vez (setup/primeiro acesso); recusou, some de vez; "agora não" adia
  // 60 dias. O detalhe do que é enviado fica recolhido para quem clicar.
  // Short opt-in telemetry question: subtle, no modal. Shows once
  // (setup/first access); declining hides it for good; "not now" snoozes
  // 60 days. What is sent stays collapsed for whoever clicks.
  import { onMount } from 'svelte';
  import { api, apiPost } from '../lib/api.js';
  import { t } from '../lib/i18n.js';

  // flutuante: cartãozinho no canto do painel (instalações que já existiam).
  export let flutuante = false;

  let estado = null;
  let busy = false;

  onMount(async () => {
    estado = await api('/api/telemetria').catch(() => null);
  });

  async function decidir(acao) {
    if (busy) return;
    busy = true;
    try {
      estado = await apiPost('/api/telemetria', { acao }, 'PUT');
    } catch {
      // Sem gravar a decisão, some desta vez e pergunta outro dia.
      estado = null;
    } finally {
      busy = false;
    }
  }

  $: detalhe = estado
    ? $t('telemetria.detalhe')
        .replace('{versao}', estado.versao)
        .replace('{sistema}', estado.sistema)
        .replace('{arquitetura}', estado.arquitetura)
    : '';
</script>

{#if estado?.perguntar}
  <div class="telemetria" class:flutuante role="group" aria-label={$t('telemetria.titulo')}>
    <p class="pergunta">{$t('telemetria.pergunta')}</p>
    <div class="acoes">
      <button class="vl-btn vl-btn-primary" type="button" disabled={busy} on:click={() => decidir('aceitar')}>{$t('telemetria.sim')}</button>
      <button class="vl-btn" type="button" disabled={busy} on:click={() => decidir('recusar')}>{$t('telemetria.nao')}</button>
      {#if flutuante}
        <button class="agora-nao" type="button" disabled={busy} on:click={() => decidir('adiar')}>{$t('telemetria.agoraNao')}</button>
      {/if}
    </div>
    <details>
      <summary>{$t('telemetria.detalheTitulo')}</summary>
      <p>{detalhe}</p>
    </details>
  </div>
{/if}

<style>
  .telemetria {
    display: flex; flex-direction: column; gap: 8px;
    padding: 12px 14px; border: 1px solid var(--vl-border, rgba(127,127,127,.35));
    border-radius: var(--vl-radius-md); font-size: 14px;
  }
  .telemetria.flutuante {
    position: fixed; right: 16px; bottom: 16px; z-index: 60;
    max-width: min(360px, calc(100vw - 32px));
    background: var(--vl-surface, Canvas); color: var(--vl-text, CanvasText);
    box-shadow: 0 8px 32px rgba(0,0,0,.35);
  }
  @media (max-width: 768px) { .telemetria.flutuante { bottom: 84px; } }
  .pergunta { margin: 0; }
  .acoes { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .acoes button { min-height: 40px; }
  .agora-nao {
    border: 0; background: none; color: var(--vl-text-muted, inherit);
    font: inherit; font-size: 13px; cursor: pointer; padding: 8px 4px;
  }
  details { font-size: 13px; color: var(--vl-text-muted, inherit); }
  summary { cursor: pointer; padding: 4px 0; }
  details p { margin: 4px 0 0; line-height: 1.45; }
</style>
