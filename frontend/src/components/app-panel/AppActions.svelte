<script>
  // Iniciar, parar e reiniciar o app inteiro. Fica no topo do painel, ao lado de Abrir.
  import { Pause, Play, RotateCw, Square } from 'lucide-svelte';
  import { ACTION_LABELS, appAction } from '../../lib/app-actions.js';
  import { t } from '../../lib/i18n.js';
  import { showToast } from '../../lib/toast.js';
  import Loading from '../Loading.svelte';
  export let app;
  export let first = ''; // ação já escolhida fora do painel, como na busca

  const ICONS = { start: Play, stop: Square, restart: RotateCw, pause: Pause, unpause: Play };
  let busy = '';
  let msg = '';
  let failed = false;

  $: someUp = app.containers.some((c) => ['running', 'restarting', 'paused'].includes(c.status));
  $: somePlaying = app.containers.some((c) => c.status === 'running');
  $: somePaused = app.containers.some((c) => c.status === 'paused');
  $: actions = [
    ...(app.state === 'stopped' ? ['start'] : ['restart']),
    ...(somePlaying ? ['pause'] : []),
    ...(somePaused ? ['unpause'] : []),
    ...(someUp ? ['stop'] : []),
  ];

  // [VL-144] Desfazer só onde a inversa é segura: iniciar/parar e
  // pausar/retomar. Reiniciar não tem undo (não inventa).
  const UNDO = { start: 'stop', stop: 'start', pause: 'unpause', unpause: 'pause' };
  $: appName = app.name || app.id;
  async function run(action, undoable = true) {
    busy = action; msg = '';
    try {
      msg = (await appAction(app.id, action)).message; failed = false;
      const inverse = undoable ? UNDO[action] : null;
      showToast(
        $t(`toast.done.${action}`).replace('{name}', appName),
        'ok', undefined,
        inverse ? { label: $t('toast.undo'), run: () => run(inverse, false) } : null,
      );
    } catch (e) {
      // Erro junto do clique (inline, abaixo dos botões) e no toast nomeado.
      msg = e.message; failed = true;
      showToast($t('toast.failedNamed').replace('{name}', appName).replace('{error}', e.message), 'error');
    }
    busy = '';
  }
  if (first) run(first);
</script>

{#each actions as a (a)}
  <button type="button" class="vl-btn" disabled={!!busy} on:click={() => run(a)}>
    {#if busy === a}<Loading inline text={$t(ACTION_LABELS[a][1])} />{:else}<svelte:component this={ICONS[a]} size={14} /> {$t(ACTION_LABELS[a][0])}{/if}
  </button>
{/each}
{#if msg}<p class:failed role={failed ? 'alert' : 'status'}>{msg}</p>{/if}

<style>
  p { flex-basis: 100%; margin: 0; font-size: 13px; color: var(--vl-green); overflow-wrap: anywhere; }
  p.failed { color: var(--vl-red); }
</style>
