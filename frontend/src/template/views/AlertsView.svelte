<script>
  // [VL-149] Centro de alertas (#/alertas): o único lugar com detalhe.
  // O sino é só contador e abre aqui; Home e Sistema só apontam para cá.
  // Abrir não apaga o não lido: as novas ficam em "Novas" até marcar.
  import { markSeen, notifications, unread } from '../../lib/notifications.js';
  import NotificationList from '../components/NotificationList.svelte';
  import { t } from '../../lib/i18n.js';

  let freshIds = null;
  $: if (freshIds === null && $notifications.length) freshIds = $unread.map((n) => n.id);
  $: fresh = $notifications.filter((n) => (freshIds ?? []).includes(n.id));
  $: older = $notifications.filter((n) => !(freshIds ?? []).includes(n.id));
  const markAllRead = () => markSeen($notifications.map((n) => n.id));
</script>

<section class="page">
  <div class="page-header">
    <div><h1>{$t('rd.alerts.title')}</h1></div>
    {#if $unread.length}
      <button class="vl-btn vl-btn-sm" type="button" on:click={markAllRead}>{$t('notif.markAllRead')}</button>
    {/if}
  </div>
  {#if $notifications.length === 0}
    <p class="muted">{$t('notif.empty')}</p>
  {:else}
    {#if fresh.length}
      <h2 class="group">{$t('notif.new')}</h2>
      <NotificationList items={fresh} />
    {/if}
    {#if older.length}
      {#if fresh.length}<h2 class="group">{$t('notif.older')}</h2>{/if}
      <NotificationList items={older} />
    {/if}
  {/if}
</section>

<style>
  .page { display: flex; flex-direction: column; gap: 16px; max-width: 860px; }
  .page-header { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .page-header h1 { margin: 0; font-size: 24px; font-weight: 700; }
  .group { margin: 0; font-size: 13px; font-weight: 650; color: var(--vl-text-muted); }
  .muted { color: var(--vl-text-muted); font-size: 13px; }
</style>
