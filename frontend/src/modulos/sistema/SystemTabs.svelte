<script>
  // Modulo Sistema: abas fixas na barra (Resumo, Operacao, Hosts, Discos,
  // Backups, Rede e dominio, IA do Hades, Configuracoes, Historico).
  // Compoe o primitivo ui/TabBar; a regra de rota/hash mora em redesenho-nav.
  import TabBar from '../../ui/TabBar.svelte';
  import { systemTabItemsFor } from '../../template/nav.js';
  import { systemTabFor } from '../../lib/redesenho-nav.js';
  import { activeRoute, settingsSection } from '../../template/store.js';
  import { me } from '../../lib/live.js';
  import { t } from '../../lib/i18n.js';

  $: current = systemTabFor($activeRoute, $settingsSection);
  $: items = systemTabItemsFor($me.data?.role).map((tab) => ({ ...tab, label: $t(tab.labelKey) }));

  function go(tab) {
    if (tab.section !== undefined) settingsSection.set(tab.section);
    activeRoute.set(tab.route);
  }
</script>

<TabBar {items} {current} label={$t('rd.system.tabs')} onSelect={go} />
