<script>
  import { onMount, tick } from 'svelte';
  import { api } from '../../lib/api.js';
  import { t, LANGUAGES } from '../../lib/i18n.js';
  import ConfigModule from './settings/ConfigModule.svelte';
  import SessionModule from './settings/SessionModule.svelte';
  import TelemetriaModule from './settings/TelemetriaModule.svelte';
  import UsersModule from './settings/UsersModule.svelte';
  import SsoModule from './settings/SsoModule.svelte';
  import ServicesModule from './settings/ServicesModule.svelte';
  import WidgetsModule from './settings/WidgetsModule.svelte';
  import NetworkDiagramModule from './settings/NetworkDiagramModule.svelte';
  import NotificationsModule from './settings/NotificationsModule.svelte';
  import AlertRulesModule from './settings/AlertRulesModule.svelte';
  import CloudflareModule from './settings/CloudflareModule.svelte';
  import EnvModule from './settings/EnvModule.svelte';
  import CredentialsModule from './settings/CredentialsModule.svelte';
  import BackupModule from './settings/BackupModule.svelte';
  import AiModule from './settings/AiModule.svelte';
  import HostModule from './settings/HostModule.svelte';
  import ServersModule from './settings/ServersModule.svelte';
  import TailscaleTerminalModule from './settings/TailscaleTerminalModule.svelte';
  import ResetModule from './settings/ResetModule.svelte';
  import OptionalToolsModule from './settings/OptionalToolsModule.svelte';
  import PwaModule from './settings/PwaModule.svelte';
  import ImportModule from './settings/ImportModule.svelte';
  import AppUpdatesAllModule from './settings/AppUpdatesAllModule.svelte';
  import AppearanceView from './AppearanceView.svelte';
  import { SETTINGS_SECTIONS, SETTINGS_GROUPS, SETTINGS_ALIASES } from '../settings-sections.js';
  import { settingsSection } from '../store.js';
  import { ChevronRight, ArrowLeft } from 'lucide-svelte';

  // solo: a secao e uma aba do Sistema no redesenho; sem cabecalho nem coluna.
  export let solo = false;
  let users = [];
  let languages = LANGUAGES;
  let me = null;
  let err = '';
  let info = '';

  async function load() {
    try {
      me = await api('/api/auth/me');
      if (me.role !== 'admin') return;
      const data = await api('/api/users');
      users = data.users;
      languages = data.languages;
    } catch (e) {
      err = e.message;
    }
  }

  $: sections = SETTINGS_SECTIONS.filter((s) => !s.admin || me?.role === 'admin');
  // Menu por grupos: cada seção visível cai no seu grupo; o que não tiver grupo vai para 'Outros'.
  $: grouped = (() => {
    const placed = new Set(SETTINGS_GROUPS.flatMap((g) => g.ids));
    const rest = sections.filter((s) => !placed.has(s.id));
    const list = SETTINGS_GROUPS.map((g) => ({ id: g.id, titleKey: g.titleKey, sections: sections.filter((s) => g.ids.includes(s.id)) }));
    if (rest.length) list.push({ id: 'outros', titleKey: 'settings.group.outros', sections: rest });
    return list.filter((g) => g.sections.length);
  })();
  $: wanted = SETTINGS_ALIASES[$settingsSection] ?? $settingsSection;
  // Sem seção = grade de cards; com seção = só aquela opção, com voltar.
  $: current = sections.some((s) => s.id === wanted) ? wanted : '';
  $: currentSection = sections.find((s) => s.id === current);

  function open(id) {
    err = '';
    info = '';
    settingsSection.set(id);
  }

  // Trocar de seção começa do topo, mesmo se a anterior estava carregando ou rolada.
  let shownSection = '';
  $: if (current && current !== shownSection) {
    const first = !shownSection;
    shownSection = current;
    if (!first) tick().then(() => window.scrollTo({ top: 0 }));
  }

  onMount(load);
</script>

<section class="page">
  {#if !solo}
  <div class="page-header">
    <div>
      <h1>{$t('settings.title')}</h1>
      <p>{$t('settings.subtitle')}</p>
    </div>
  </div>
  {/if}

  {#if !current}
    <div class="cards">
      {#each grouped as g (g.id)}
        <h2 class="group-title">{$t(g.titleKey)}</h2>
        <div class="grid">
          {#each g.sections as s (s.id)}
            <button type="button" class="card vl-glass" class:danger={s.id === 'perigo'} on:click={() => open(s.id)}>
              <span class="card-icon"><svelte:component this={s.icon} size={20} /></span>
              <span class="card-text">
                <strong>{$t(`settings.section.${s.id}`)}{#if s.id === 'usuarios' && users.length} <span class="card-state">{users.length}</span>{/if}</strong>
                <small>{s.items.map((i) => $t(i.titleKey)).join(' · ')}</small>
              </span>
              <ChevronRight size={16} class="card-chevron" />
            </button>
          {/each}
        </div>
      {/each}
    </div>
  {:else}
    <div class="detail-head">
      <button type="button" class="back" on:click={() => open('')}>
        <ArrowLeft size={16} /> {$t('settings.back')}
      </button>
      <h2>{currentSection ? $t(`settings.section.${currentSection.id}`) : ''}</h2>
    </div>
    <div class="section-body">
      {#if err}<p class="settings-error" role="alert">{err}</p>{/if}
      {#if info}<p class="settings-info" role="status">{info}</p>{/if}

      {#if current === 'geral'}
        <ConfigModule {languages} onError={(m) => (err = m)} onInfo={(m) => (info = m)} />
        <SessionModule {me} onError={(m) => (err = m)} />
        {#if me?.role === 'admin'}<TelemetriaModule onError={(m) => (err = m)} />{/if}
      {:else if current === 'pwa'}
        <PwaModule onError={(m) => (err = m)} onInfo={(m) => (info = m)} />
      {:else if current === 'usuarios'}
        <UsersModule {users} {me} onChange={(list) => (users = list)} onError={(m) => (err = m)} />
      {:else if current === 'sso'}
        <SsoModule onError={(m) => (err = m)} onInfo={(m) => (info = m)} />
      {:else if current === 'servicos'}
        <ServicesModule />
      {:else if current === 'aparencia'}
        <AppearanceView embedded />
      {:else if current === 'rede'}
        <CloudflareModule onError={(m) => (err = m)} onInfo={(m) => (info = m)} />
        <NetworkDiagramModule onError={(m) => (err = m)} onInfo={(m) => (info = m)} />
      {:else if current === 'widgets'}
        <WidgetsModule onError={(m) => (err = m)} />
      {:else if current === 'notificacoes'}
        <NotificationsModule onError={(m) => (err = m)} onInfo={(m) => (info = m)} />
        {#if me?.role === 'admin'}<AlertRulesModule onError={(m) => (err = m)} onInfo={(m) => (info = m)} />{/if}
      {:else if current === 'ferramentas'}
        <OptionalToolsModule onError={(m) => (err = m)} onInfo={(m) => (info = m)} />
      {:else if current === 'ia'}
        <AiModule />
      {:else if current === 'backup'}
        <BackupModule />
      {:else if current === 'atualizar-apps'}
        <AppUpdatesAllModule onError={(m) => (err = m)} onInfo={(m) => (info = m)} />
      {:else if current === 'chaves'}
        <CredentialsModule onError={(m) => (err = m)} onInfo={(m) => (info = m)} />
        <EnvModule onError={(m) => (err = m)} onInfo={(m) => (info = m)} />
      {:else if current === 'hosts'}
        <ServersModule />
        <TailscaleTerminalModule />
      {:else if current === 'servidor'}
        <HostModule part="servidor" onError={(m) => (err = m)} onInfo={(m) => (info = m)} />
      {:else if current === 'armazenamento'}
        <HostModule part="armazenamento" onError={(m) => (err = m)} onInfo={(m) => (info = m)} />
      {:else if current === 'perigo'}
        <p class="danger-note" role="note">{$t('cfg.danger.note')}</p>
        <HostModule part="perigo" onError={(m) => (err = m)} onInfo={(m) => (info = m)} />
        <ResetModule onError={(m) => (err = m)} />
      {:else if current === 'importar'}
        <ImportModule onError={(m) => (err = m)} onInfo={(m) => (info = m)} />
      {/if}
    </div>
  {/if}
</section>

<style>
  .page { display: flex; flex-direction: column; gap: 16px; }
  .page-header h1 { margin: 0; font-size: 24px; font-weight: 700; }
  .page-header p { margin: 4px 0 0; font-size: 13px; color: var(--vl-text-muted); }
  .cards { display: flex; flex-direction: column; gap: 10px; }
  .group-title { margin: 14px 2px 0; font-size: 12px; font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; color: var(--vl-text-muted); }
  .group-title:first-child { margin-top: 0; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 260px), 1fr)); gap: 10px; }
  .card { display: flex; align-items: center; gap: 12px; padding: 14px; border: 1px solid var(--vl-border, transparent); border-radius: var(--vl-radius-md); color: var(--vl-text); font: inherit; text-align: left; cursor: pointer; min-height: 64px; }
  .card:hover { background: var(--vl-surface-hover); }
  .card:focus-visible, .back:focus-visible { outline: 2px solid var(--vl-accent); outline-offset: 2px; }
  .card.danger { color: var(--vl-red); }
  .card-icon { display: flex; flex: none; color: var(--vl-accent-text); }
  .card.danger .card-icon { color: var(--vl-red); }
  .card-text { display: flex; flex-direction: column; gap: 2px; min-width: 0; flex: 1; }
  .card-text strong { font-size: 14px; font-weight: 600; }
  .card-text small { font-size: 12px; color: var(--vl-text-muted); overflow-wrap: break-word; }
  .card-state { font-size: 11px; font-weight: 600; color: var(--vl-accent-text); background: var(--vl-accent-soft); border-radius: 999px; padding: 1px 7px; vertical-align: 1px; }
  .detail-head { display: flex; align-items: center; gap: 12px; flex-wrap: wrap; }
  .detail-head h2 { margin: 0; font-size: 18px; font-weight: 700; }
  .back { display: inline-flex; align-items: center; gap: 6px; padding: 8px 12px; border: 1px solid var(--vl-border, transparent); border-radius: var(--vl-radius-md); background: none; color: var(--vl-text); font: inherit; font-size: 13px; cursor: pointer; min-height: 40px; }
  .back:hover { background: var(--vl-surface-hover); }
  .section-body { display: flex; flex-direction: column; gap: 14px; min-width: 0; }
  .settings-error { color: var(--vl-red); margin: 0; font-size: 13px; }
  .settings-info { color: var(--vl-green); margin: 0; font-size: 13px; }
  .danger-note { margin: 0; padding: 12px 14px; border: 1px solid var(--vl-red); border-radius: var(--vl-radius-lg); color: var(--vl-red); font-size: 13px; }
  @media (max-width: 640px) {
    .grid { grid-template-columns: minmax(0, 1fr); }
    .card { min-height: 56px; }
  }
</style>
