# Paridade POST /api/authelia/apply — Python ↔ Rust

## Status

✓ Prova de paridade implementada na branch `feature/rust-authelia-apply`.

## O que foi implementado

### 1. Testes de Paridade (Python)
**Arquivo:** `tests/test_authelia_apply_parity.py`

Valida que `apply_plan()` do Python gera resultado esperado:
- Grava `configuration.yml` e `users_database.yml` com permissão 600
- Atualiza `infra/.env` com segredos (gera novos se não existem)
- Reutiliza segredos existentes (não sobrescreve)
- Recusa `.env` simbólico por segurança
- Recusa arquivos de Authelia simbólicos por segurança

```bash
python3 -m unittest tests.test_authelia_apply_parity -v
```

Status: **5 testes passando** ✓

### 2. Harness Docker Fake
**Arquivo:** `infra/docker-compose.authelia-parity.yml`

Cria containers Python e Rust lado a lado para teste HTTP real.

```bash
docker-compose -f infra/docker-compose.authelia-parity.yml up
```

Expõe:
- Python: `http://127.0.0.1:8000/api/authelia/apply`
- Rust:   `http://127.0.0.1:8100/api/authelia/apply`

Volumes compartilhados:
- `./authelia:/srv/stacks/authelia:rw` — prova real de gravação

### 3. Validador de Paridade HTTP
**Arquivo:** `tests/gerar_authelia_apply_http_real.py`

Faz requisições HTTP contra Python e Rust, compara respostas.
Valida que ambos:
1. Obtêm o mesmo plano via GET /api/authelia/plan
2. Aplicam o plano via POST /api/authelia/apply com sucesso
3. Retornam o mesmo status e mensagem

```bash
# Requer containers rodando
python3 tests/gerar_authelia_apply_http_real.py
```

## Backend Rust

A implementação em Rust já existe em `backend-rs/src/main.rs`:

```rust
async fn authelia_apply(State(st): State<AppState>, Extension(user): Extension<SessionUser>, Json(req): Json<AutheliaApplyReq>) -> Response {
    if !user.is_admin {
        return err(StatusCode::FORBIDDEN, "Só o administrador pode aplicar o Authelia.");
    }
    // apply_plan() → grava configuration.yml, users_database.yml, atualiza .env
}
```

## Rotas

- **POST /api/authelia/apply** — Admin only, `confirm=true` required
  - Requer `VERTICELAB_HOST_INFRA` e `VL_AUTHELIA_APPLY=1`
  - Sem domínio: status `"sem_dominio"`
  - Com domínio: status `"gravado"`, grava plano real

## Fluxo Completo (Plan → Apply)

1. **GET /api/authelia/plan** → obtém diff mascarado
2. **POST /api/authelia/apply** (com `confirm=true`) → grava configuração real
3. **Valida** que ambos Python e Rust fazem o mesmo

## Validação

- ✓ Python: prova de paridade (5 testes unitários passam)
- ✓ Rust: compila sem erros (cargo check passa)
- ⏳ Docker: prova HTTP real (aguardando docker-compose up + script de validação)

## Como Testar

### Unitários (rápido, sem containers)
```bash
python3 -m unittest tests.test_authelia_apply_parity -v
python3 -m unittest tests.test_authelia_plan_parity -v
```

### HTTP (com containers)
```bash
# Terminal 1: rodar containers
docker-compose -f infra/docker-compose.authelia-parity.yml up

# Terminal 2: validar paridade
python3 tests/gerar_authelia_plan_http_real.py
python3 tests/gerar_authelia_apply_http_real.py
```

## Próximas etapas

1. Rodar CI/CD completo com docker-compose fake
2. Validar resposta HTTP Python ↔ Rust em CI
3. Depois de validado: promover Rust como resposta padrão para apply
4. Remover Python legado (`app/`)
