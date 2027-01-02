// [VL-140] Widgets do Início sem duplicado nem quebrado na tela.
// A conta continua guardando o que a pessoa criou (remover de verdade é no
// Organizar/WidgetsDialog); aqui só decide o que a Home mostra:
// - Pomodoro é um só: o segundo igual não aparece.
// - Lista de tarefas vazia some quando outra tem tarefas (regra antiga).
// - Status de container/serviço que não existe mais neste servidor (ex.:
//   "vertice Não encontrado") não fica como alarme vermelho eterno na Home;
//   enquanto a leitura não chegou ou falhou, o widget continua visível.

const SINGLETON_KINDS = new Set(['pomodoro']);

function statusTargetExists(widget, containers, routes) {
  if (widget.kind === 'container') {
    if (!containers) return true; // sem leitura ainda: não esconde
    return containers.some((c) => c.name === widget.target || c.id === widget.target || c.key === widget.target);
  }
  if (widget.kind === 'service') {
    if (!routes) return true;
    return routes.some((r) => r.name === widget.target || r.id === widget.target || r.key === widget.target);
  }
  return true;
}

export function visibleHomeWidgets(widgets, { containers = null, routes = null } = {}) {
  if (!widgets) return widgets;
  const tasks = widgets.filter((w) => w.kind === 'tasks');
  const hideEmptyTasks = tasks.length >= 2 && tasks.some((w) => (w.items ?? []).length);
  const seenSingleton = new Set();
  return widgets.filter((w) => {
    if (SINGLETON_KINDS.has(w.kind)) {
      if (seenSingleton.has(w.kind)) return false;
      seenSingleton.add(w.kind);
    }
    if (hideEmptyTasks && w.kind === 'tasks' && !(w.items ?? []).length) return false;
    if (!statusTargetExists(w, containers, routes)) return false;
    return true;
  });
}

export function hasSingletonWidget(widgets, kind) {
  return SINGLETON_KINDS.has(kind) && (widgets ?? []).some((w) => w.kind === kind);
}
