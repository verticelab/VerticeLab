<script>
  // Estatísticas anônimas de uso (telemetria opt-in): estado visível e
  // desligável aqui. Só administrador vê; sem permissão, o bloco some.
  // Anonymous usage statistics (opt-in telemetry): visible state, can be
  // turned off here. Admin only; without permission the block hides.
  import { onMount } from 'svelte';
  import { api, apiPost } from '../../../lib/api.js';
  import { t, locale } from '../../../lib/i18n.js';
  import SettingsBlock from './SettingsBlock.svelte';
  import { Activity } from 'lucide-svelte';

  export let onError = () => {};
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
    } catch (e) {
      onError(e.message);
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
  $: ultimoEnvio = estado?.ultimo_envio
    ? $t('telemetria.ultimoEnvio').replace(
        '{data}',
        new Intl.DateTimeFormat($locale, { dateStyle: 'medium', timeStyle: 'short' }).format(
          new Date(estado.ultimo_envio * 1000),
        ),
      )
    : '';
</script>

{#if estado && estado.estado !== 'desligada'}
  <SettingsBlock collapseId="settings-telemetria" title={$t('telemetria.titulo')} hint={$t('telemetria.hint')}>
    <Activity slot="icon" size={16} />
    <p class="estado" role="status">{estado.ligado ? $t('telemetria.ligado') : $t('telemetria.desligado')}</p>
    {#if ultimoEnvio}<p class="muted">{ultimoEnvio}</p>{/if}
    <details>
      <summary>{$t('telemetria.detalheTitulo')}</summary>
      <p class="muted">{detalhe}</p>
    </details>
    <div>
      {#if estado.ligado}
        <button class="vl-btn" type="button" disabled={busy} on:click={() => decidir('recusar')}>{$t('telemetria.desligar')}</button>
      {:else}
        <button class="vl-btn vl-btn-primary" type="button" disabled={busy} on:click={() => decidir('aceitar')}>{$t('telemetria.ligar')}</button>
      {/if}
    </div>
  </SettingsBlock>
{/if}

<style>
  .estado { margin: 0; font-size: 14px; }
  .muted { margin: 0; font-size: 13px; color: var(--vl-text-muted); line-height: 1.45; }
  details { font-size: 13px; color: var(--vl-text-muted); }
  summary { cursor: pointer; padding: 4px 0; }
  details p { margin-top: 4px; }
  button { min-height: 40px; }
</style>
