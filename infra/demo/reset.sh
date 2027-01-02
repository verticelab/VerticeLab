#!/bin/sh
# Reset da demo pública do VerticeLab a cada 3 dias (72h).
#
# Como funciona: o serviço `demo-reset` do compose guarda o relógio num
# volume próprio e grava o marcador `reset-due` quando vencem as 72h.
# Este script roda no HOST (cron de hora em hora), confere o marcador e,
# se vencido, recria o stack apagando SOMENTE os volumes descartáveis.
# Os volumes `demo-inscricoes` (inscrições em atualizações) e
# `demo-reset-state` (o relógio) NUNCA são apagados aqui.
# Nenhum container da demo tem socket do Docker: quem apaga volume é o
# host, por este script versionado.
#
# Uso:
#   infra/demo/reset.sh           # só reseta se o marcador estiver vencido
#   infra/demo/reset.sh --force   # reseta agora, marcador ou não
# Variáveis:
#   DEMO_APP_DIR        pasta do app no host (padrão: pasta deste script/../..)
#   COMPOSE_FILE        caminho do compose (padrão: detecta compose.yml ou
#                       infra/demo/compose.yml dentro de DEMO_APP_DIR)
#   COMPOSE_PROJECT_NAME  projeto compose (padrão: verticelab-demo)
#   DEMO_RESET_DRY_RUN=1  só imprime os comandos, não executa nada
#
# Cron sugerido no host (usuário dono do app, ex. orfeu), de hora em hora:
#   7 * * * * /srv/orfeu/apps/verticelab-demo/reset.sh >> /srv/orfeu/apps/verticelab-demo/reset.log 2>&1
# (ajuste o caminho para onde o script e o compose vivem no host; remova o
# cron antigo de 6h — este o substitui.)
#
# Public demo reset every 3 days (72h). The compose `demo-reset` service
# keeps the clock on its own volume and writes the `reset-due` marker when
# 72h pass. This script runs on the HOST (hourly cron), checks the marker
# and, if due, recreates the stack wiping ONLY the disposable volumes.
# `demo-inscricoes` (update signups) and `demo-reset-state` (the clock)
# are NEVER wiped here. No demo container has the Docker socket.
set -eu

FORCE=0
[ "${1:-}" = "--force" ] && FORCE=1

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
APP_DIR=${DEMO_APP_DIR:-$(CDPATH= cd -- "$SCRIPT_DIR/../.." && pwd)}
PROJECT=${COMPOSE_PROJECT_NAME:-verticelab-demo}
DRY_RUN=${DEMO_RESET_DRY_RUN:-0}

if [ -n "${COMPOSE_FILE:-}" ]; then
  COMPOSE=$COMPOSE_FILE
elif [ -f "$APP_DIR/compose.yml" ]; then
  COMPOSE=$APP_DIR/compose.yml
elif [ -f "$APP_DIR/infra/demo/compose.yml" ]; then
  COMPOSE=$APP_DIR/infra/demo/compose.yml
else
  echo "[demo-reset] compose não encontrado em $APP_DIR" >&2
  exit 1
fi

# Volumes descartáveis do reset. demo-inscricoes e demo-reset-state ficam
# de fora de propósito — não adicione os dois aqui.
DISPOSABLE_VOLUMES="demo-data demo-pgdata demo-infra fakeproc fakesys-block fakesys-hwmon fakesys-thermal"

compose() {
  docker compose -p "$PROJECT" -f "$COMPOSE" "$@"
}

run() {
  if [ "$DRY_RUN" = "1" ]; then
    if [ "$1" = "compose" ]; then
      shift
      echo "[demo-reset][dry-run] docker compose -p $PROJECT -f $COMPOSE $*"
    else
      echo "[demo-reset][dry-run] $*"
    fi
  else
    echo "[demo-reset] $*"
    "$@"
  fi
}

log() {
  echo "[demo-reset] $(date -u '+%Y-%m-%dT%H:%M:%SZ') $*"
}

if [ "$FORCE" != "1" ] && [ "$DRY_RUN" != "1" ]; then
  if ! compose exec -T demo-reset test -f /var/lib/demo-reset/reset-due 2>/dev/null; then
    log "reset ainda não vencido (sem marcador reset-due); nada a fazer"
    exit 0
  fi
fi

log "reset vencido: recriando o stack (inscrições e relógio preservados)"

# Desce sem -v: nenhum volume some aqui.
run compose down

for volume in $DISPOSABLE_VOLUMES; do
  case "$volume" in
    demo-inscricoes|demo-reset-state)
      echo "[demo-reset] RECUSADO: $volume nunca entra no reset" >&2
      exit 1
      ;;
  esac
  if [ "$DRY_RUN" = "1" ]; then
    echo "[demo-reset][dry-run] docker volume rm ${PROJECT}_${volume} (se existir)"
  else
    docker volume rm "${PROJECT}_${volume}" >/dev/null 2>&1 \
      && log "volume descartável apagado: ${PROJECT}_${volume}" \
      || log "volume já ausente: ${PROJECT}_${volume}"
  fi
done

# Relógio reinicia agora (o volume demo-reset-state sobreviveu).
run compose run --rm --no-deps demo-reset reset-mark

run compose up -d

if [ "$DRY_RUN" != "1" ]; then
  # Espera o gateway responder no localhost do host (porta do compose).
  tries=0
  until compose exec -T gateway verticelab-demo healthcheck 127.0.0.1:8080 /health >/dev/null 2>&1; do
    tries=$((tries + 1))
    if [ "$tries" -ge 30 ]; then
      log "gateway não respondeu em ~60s após o reset; confira: docker compose -p $PROJECT -f $COMPOSE ps"
      exit 1
    fi
    sleep 2
  done
  log "reset concluído; gateway saudável. Próximo em 72h (3 dias)."
fi
