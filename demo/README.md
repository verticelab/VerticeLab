# Demo pública do VerticeLab

Um homelab fictício (`casa-demo`) para qualquer pessoa abrir o painel,
entrar com a conta pública e ver como o VerticeLab é — sem tocar em
nenhum servidor real.

- **Endereço:** https://demo.hadestech.com.br
- **Conta pública:** usuário `demo`, senha `demo1234` (somente leitura
  para a infraestrutura; widgets e layout são editáveis)
- **Reset:** tudo volta ao estado inicial a cada **3 dias (72h)**.
- **Atualizações:** https://demo.hadestech.com.br/inscricao — deixe o
  e-mail para receber novidades do VerticeLab (descadastro na mesma
  página). O link também aparece na página inicial da demo.

## Como o isolamento funciona

```
visitante -> Cloudflare Tunnel -> Traefik (Orfeu) -> gateway -> painel
                                                        |          |
                                                   rede interna (sem saída)
                                                        |          |
                                                  demo-host    demo-postgres
                                               (Docker fictício)
```

- O painel é o VerticeLab de verdade (mesma imagem do produto), mas
  **sem socket do Docker, sem `/proc` e `/sys` do host e sem saída**
  para a internet ou para a rede local: ele vive numa rede Docker
  `internal: true` e conversa com o `demo-host`, um serviço Rust que
  finge a API do Docker Engine com containers, apps, estatísticas e
  logs inventados (endereços `.example`), além de gerar `/proc` e
  `/sys` simulados (CPU, memória, discos, sensores).
- O "host gerenciado" da demo é esse container pequeno e descartável,
  nunca a máquina que hospeda a demo. Parar/iniciar um app na demo só
  muda o estado em memória do `demo-host`.
- A conta pública tem papel `user`: pela regra de acesso do produto
  (`app/access_rules.json`), ela não instala, não para container, não
  vê segredos nem configurações de administrador. O administrador da
  demo tem senha aleatória gerada no seed e descartada — ninguém entra
  com ela.
- O **gateway** é o único serviço na rede do Traefik. Ele limita
  pedidos por IP (geral e login) e bloqueia o que uma conta
  compartilhada nunca deve fazer: trocar a senha, ligar 2FA, recuperar
  conta, mexer no assistente de instalação, integrações com segredo,
  widgets que buscam URL no servidor e terminal.
- Limites por container (CPU, memória, PIDs), `cap_drop: ALL`,
  `no-new-privileges`, painel com rootfs somente leitura e usuário
  sem privilégio. Nenhum segredo real entra na demo: a senha do
  Postgres é só da demo e o banco só existe na rede interna.
- Estado descartável: o reset apaga os volumes descartáveis e sobe
  tudo de novo com o seed (contas, widgets, alertas encerrados,
  atividade e 7 dias de séries de métricas fictícias). Os alertas
  ativos nascem das condições do host fictício (um app parado, um sem
  responder à verificação de saúde). Os volumes de inscrições e do
  relógio do reset **não** são apagados (ver abaixo).

## Reset a cada 3 dias (72h)

Nenhum container da demo tem socket do Docker, então nenhum deles
consegue apagar volume ou parar outro serviço — de propósito. O reset
tem duas peças:

1. **Relógio dentro do stack** — o serviço `demo-reset` do compose
   (`verticelab-demo reset-watch`, sem rede) guarda o instante do
   último reset no volume `demo-reset-state` e, vencidas as 72h,
   grava o marcador `reset-due` nesse volume. O volume sobrevive a
   deploy do agente do Orfeu (pull-only de imagens GHCR), a restart de
   container e ao próprio reset: a contagem não reinicia a cada subida.
2. **Execução no host** — `infra/demo/reset.sh`, chamado por cron de
   hora em hora no Orfeu, confere o marcador dentro do container
   `demo-reset` e, se vencido: `docker compose down` (sem `-v`), apaga
   **somente** os volumes descartáveis (`demo-data`, `demo-pgdata`,
   `demo-infra`, `fakeproc`, `fakesys-block`, `fakesys-hwmon`,
   `fakesys-thermal`), reinicia o relógio (`reset-mark`) e sobe o
   stack de novo, esperando o gateway ficar saudável.
   `demo-inscricoes` e `demo-reset-state` nunca entram na lista — o
   script recusa se um dia entrarem.

Como o cron roda de hora em hora e o relógio é de 72h a partir do
último reset, o reset acontece na primeira hora cheia depois de
vencidas as 72h. Para resetar na mão: `infra/demo/reset.sh --force`.
Para ver o relógio:
`docker compose -f infra/demo/compose.yml exec demo-reset verticelab-demo reset-status`.

Cron no Orfeu (usuário `orfeu`, substituindo o cron antigo de 6h —
apague a linha antiga):

```cron
7 * * * * /srv/orfeu/apps/verticelab-demo/reset.sh >> /srv/orfeu/apps/verticelab-demo/reset.log 2>&1
```

(ajuste o caminho para onde `reset.sh` e o compose vivem no host; o
script detecta `compose.yml` ou `infra/demo/compose.yml` na pasta do
app, ou aceita `DEMO_APP_DIR`/`COMPOSE_FILE`.)

## Inscrição em atualizações (`/inscricao`)

Página servida pelo gateway (não é rota da API do produto, por isso
não entra no Swagger), em português, inglês e espanhol
(`?lang=pt|en|es` ou `Accept-Language`), com link discreto injetado na
página inicial da demo:

- `GET /inscricao` — formulário: e-mail + caixa de consentimento com a
  finalidade declarada (receber novidades do VerticeLab). Sem
  consentimento ou com e-mail inválido, nada é gravado.
- `POST /inscricao` — registra a inscrição. Limite de 5 tentativas por
  IP por hora, campo honeypot contra robô, sem egress: nada é enviado
  para fora (sem e-mail de confirmação — o descadastro é na página).
- `POST /inscricao/descadastro` — descadastra o e-mail na hora, com
  resposta igual exista ou não a inscrição (sem enumerar e-mails).
- `GET /inscricao/admin` — **só do dono**: exige o token de
  `DEMO_ADMIN_TOKEN` (ou o nome antigo `DEMO_INSCRICOES_ADMIN_TOKEN`;
  variável no `.env` do host, ao lado do compose) no cabeçalho
  `Authorization: Bearer <token>` (ou `X-Demo-Admin-Token`). Sem token
  no ambiente, o endpoint responde 404 — não existe listagem pública.
  Devolve JSON com `ativos` (inscritos atuais), `inscricoes` (todos os
  eventos) e `acessos`; `?format=csv` devolve só os e-mails ativos, um
  por linha.
- `GET /demo-admin` — leitura administrativa **unificada** da demo, com
  o mesmo token: `inscricoes` (`ativos` + `eventos`), `acessos` e
  `telemetria` (contagem das instalações ativas anônimas, abaixo).

**O que é guardado — e só isso:** e-mail digitado, IP
(`CF-Connecting-IP`, senão primeiro `X-Forwarded-For`, senão o IP da
conexão), timestamp (unix, UTC), tipo (`inscricao`/`descadastro`) e
consentimento. Acesso à demo guarda só IP + timestamp, no máximo um
registro por IP por hora. **Nunca** senha nem qualquer outro dado — o
corpo dos pedidos ao painel não é gravado.

**Onde fica:** volume `demo-inscricoes`, montado só no gateway, em
`/var/lib/demo-inscricoes/inscricoes.jsonl` e `acessos.jsonl`
(permissão 0600). Esse volume sobrevive ao reset de 72h e a deploy.
Leitura direta no host, sem passar pelo endpoint:

```bash
docker compose -f infra/demo/compose.yml exec gateway cat /var/lib/demo-inscricoes/inscricoes.jsonl
docker compose -f infra/demo/compose.yml exec gateway cat /var/lib/demo-inscricoes/acessos.jsonl
```

## Telemetria anônima opt-in (coletor)

O gateway também é o coletor das estatísticas anônimas opt-in do produto:
instalações que aceitaram enviam `POST /telemetria` 1x/dia com só ID
aleatório da instalação, versão, sistema e arquitetura. O IP de quem envia
**não é gravado** — nem como acesso; só limita abuso em memória. Payload
com campo extra (hostname, apps, o que for) é recusado inteiro. Os pings
ficam em `telemetria.sqlite3` no volume persistente `demo-inscricoes`
(sobrevive ao reset de 72h), retenção de ~400 dias. A contagem —
instalações ativas (IDs distintos em 7/30 dias), total e quebras por
versão/sistema/arquitetura, sem listar IDs — sai na seção `telemetria` do
`GET /demo-admin`, junto das inscrições, com o mesmo token:

```bash
curl -H "Authorization: Bearer $DEMO_ADMIN_TOKEN" https://demo.hadestech.com.br/demo-admin
```

O painel da demo nunca pergunta nem envia telemetria
(`VERTICELAB_TELEMETRIA_DESLIGADA=1` no compose) e o gateway bloqueia
`/api/telemetria` para a conta compartilhada.

Downloads das releases do GitHub (público, sem token):

```bash
gh api repos/verticelab/VerticeLab/releases --jq '[.[] | .assets[]?.download_count] | add'
```

O GHCR não expõe contagem de pulls de imagem de forma simples (a API de
packages exige autenticação e não devolve downloads de container), então
esse número não entra no `/demo-admin`; a contagem de instalações ativas
acima é a métrica de uso real.

## Peças

| Peça | Onde |
|---|---|
| Host fictício, gateway, seed, inscrição, telemetria e relógio do reset (Rust) | `demo/src/` (`host.rs`, `gateway.rs`, `seed.rs`, `inscricao.rs`, `telemetria.rs`, `reset.rs`) |
| Compose da demo | `infra/demo/compose.yml` |
| Reset de 72h no host | `infra/demo/reset.sh` (cron de hora em hora) |
| Imagens GHCR | `ghcr.io/verticelab/verticelab-panel:prod` e `ghcr.io/verticelab/verticelab-demo:prod` (workflow `.github/workflows/demo.yml`) |
| Hospedagem | Orfeu, app `verticelab-demo` em `/srv/orfeu/apps/`, agente pull-only com health e rollback; reset pelo `reset.sh` no cron do usuário `orfeu` |

## Rodar localmente

```bash
docker network create proxy || true
docker compose -f infra/demo/compose.yml up -d --build
# gateway em http://127.0.0.1:8096 (conta demo / demo1234)
# inscrição em http://127.0.0.1:8096/inscricao
docker compose -f infra/demo/compose.yml down -v   # apaga TUDO, inclusive inscrições (só local)
```

Sem `--build`, o compose baixa as imagens `prod` do GHCR. Para testar
uma versão específica do painel, fixe `PANEL_IMAGE` com a tag
`sha-<commit>`; a imagem da demo segue `IMAGE_REF` (é o que o agente do
Orfeu injeta no deploy e no rollback do gateway). Para testar o admin
localmente: `DEMO_INSCRICOES_ADMIN_TOKEN=um-token-longo docker compose -f infra/demo/compose.yml up -d`.

## Rota pública (Cloudflare)

O subdomínio não tem wildcard: a rota é um *public hostname* do túnel
Cloudflare do Orfeu apontando para o Traefik, igual às outras:

- Zero Trust → Networks → Tunnels → `orfeu` → Public Hostnames →
  Add: `demo.hadestech.com.br` → `http://traefik:80`.

O Traefik roteia pelo `Host` para o gateway (label no compose).

---

# VerticeLab public demo (English)

A fictional homelab (`casa-demo`) anyone can open: sign in with the
public account `demo` / `demo1234` (read-only for infrastructure,
widgets and layout editable) and see the real VerticeLab panel.

- **Address:** https://demo.hadestech.com.br
- **Public account:** user `demo`, password `demo1234`
- **Reset:** everything returns to the initial state every **3 days
  (72h)**.
- **Updates:** https://demo.hadestech.com.br/inscricao — leave your
  e-mail to get VerticeLab news (unsubscribe on the same page). The
  link also shows on the demo home page.

Isolation: the panel runs with no Docker socket, no host `/proc` or
`/sys`, and no egress (internal Docker network). It talks to
`demo-host`, a Rust service faking the Docker Engine API with invented
containers, apps, stats and logs (`.example` addresses) plus simulated
`/proc` and `/sys`. The managed "host" is that small disposable
container, never the machine hosting the demo. The public account has
the product's `user` role; the demo admin password is random and
discarded. Only the gateway sits on the Traefik network: it rate-limits
per IP and blocks shared-account abuse (password change, 2FA, recovery,
setup wizard, secret integrations, server-side-fetch widgets, terminal).
Per-container CPU/memory/PID limits, `cap_drop: ALL`,
`no-new-privileges`, read-only panel rootfs, no real secrets anywhere.

**72h reset:** no demo container has the Docker socket, so none of them
can wipe a volume or stop another service — by design. The compose
`demo-reset` service (`reset-watch`, no network) keeps the last-reset
instant on the `demo-reset-state` volume and writes a `reset-due`
marker once 72h pass; that volume survives Orfeu agent deploys
(pull-only GHCR images), container restarts and the reset itself.
`infra/demo/reset.sh`, run hourly from host cron, checks the marker and
recreates the stack wiping **only** the disposable volumes
(`demo-data`, `demo-pgdata`, `demo-infra`, `fakeproc`, `fakesys-*`),
then restarts the clock (`reset-mark`) and waits for the gateway to be
healthy. `demo-inscricoes` and `demo-reset-state` are never wiped.
Manual reset: `infra/demo/reset.sh --force`. Clock status:
`docker compose -f infra/demo/compose.yml exec demo-reset verticelab-demo reset-status`.

**Update signup (`/inscricao`):** a gateway page (not a product API
route, so it is not in Swagger) in Portuguese, English and Spanish
(`?lang=pt|en|es` or `Accept-Language`), linked discreetly from the
demo home page. `GET /inscricao` shows the form (e-mail + consent box
stating the purpose: VerticeLab news); `POST /inscricao` records it
(5 attempts/IP/hour, honeypot, no egress, no confirmation e-mail);
`POST /inscricao/descadastro` unsubscribes immediately, with the same
response whether or not the e-mail was subscribed.
`GET /inscricao/admin` is owner-only: it requires the
`DEMO_ADMIN_TOKEN` (or legacy `DEMO_INSCRICOES_ADMIN_TOKEN`) host
environment token as
`Authorization: Bearer <token>` (or `X-Demo-Admin-Token`); with no
token set it returns 404 — there is no public listing. It returns JSON
(`ativos`, `inscricoes`, `acessos`) or, with `?format=csv`, just the
active e-mails. `GET /demo-admin` is the unified owner read for the
demo with the same token: `inscricoes` (`ativos` + `eventos`),
`acessos` and `telemetria` (anonymous active-install counts).

**Anonymous opt-in telemetry collector:** installs that accepted send
`POST /telemetria` once a day with only a random install ID, version, OS
and architecture. The sender IP is **never stored** — not even as an
access record; memory-only rate limiting. Payloads with extra fields are
rejected whole. Pings live in `telemetria.sqlite3` on the persistent
`demo-inscricoes` volume (survives the 72h reset), ~400-day retention.
The count — active installs (distinct IDs in 7/30 days), total and
version/OS/architecture breakdowns, never listing IDs — is in the
`telemetria` section of `GET /demo-admin`, next to the signups, with the
same token. The demo panel never asks or sends telemetry
(`VERTICELAB_TELEMETRIA_DESLIGADA=1` in compose) and the gateway blocks
`/api/telemetria` for the shared account. GitHub release downloads are
public (`gh api repos/verticelab/VerticeLab/releases --jq '[.[] |
.assets[]?.download_count] | add'`); GHCR does not expose image pull
counts in a simple way, so that number is not in `/demo-admin`.

Stored data — and only this: typed e-mail, IP (`CF-Connecting-IP`,
else first `X-Forwarded-For`, else peer IP), timestamp (unix, UTC),
kind (`inscricao`/`descadastro`) and consent. Demo access stores only
IP + timestamp, at most one record per IP per hour. Never passwords or
anything else; panel request bodies are never recorded. Files live on
the `demo-inscricoes` volume (gateway only,
`/var/lib/demo-inscricoes/inscricoes.jsonl` and `acessos.jsonl`, mode
0600), which survives the 72h reset and deploys. Read them directly on
the host with `docker compose -f infra/demo/compose.yml exec gateway cat /var/lib/demo-inscricoes/inscricoes.jsonl`.
