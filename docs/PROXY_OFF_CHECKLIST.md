# Proxy-Off: Remover Python Legacy (Não apagado ainda)

**Status**: Identificado, não removido. Rust está pronto para remover proxy.

## Situação Atual (2027-01-02)

- **Rotas migradas**: 203/203 (100%)
- **Rotas pendentes**: 0 ✅
- **Proxy shim**: Ativo, encaminha 404s ao Python
- **Teste sem proxy**: `VERTICELAB_SEM_PROXY=1` retorna 404 em vez de encaminhar

## Arquivos para Remover (NÃO APAGADOS AINDA)

### 1. App/ (Python legado - 2.2M, 125 arquivos)
```
app/main.py                    # Backend FastAPI (~5000 linhas)
app/auth.py                    # Autenticação (~700 linhas)
app/requirements.txt           # Dependências Python
app/*.py                       # 125 módulos Python
```

### 2. Dockerfile
```
Dockerfile.python              # Build imagem Python
```

### 3. Docker Compose (remover serviço python-backend)
Referências em:
- `infra/docker-compose.yml` (serviço `app`)
- `infra/docker-compose.authelia-parity.yml`
- CI workflows

### 4. Proxy Shim no Rust (após remover Python)
```
backend-rs/src/proxy.rs        # 540 linhas, encaminha ao Python
backend-rs/src/main.rs         # proxy_fallback(), mod proxy
```

### 5. Configuração de Upstream (main.rs)
```rust
.fallback(proxy_fallback)
upstream: proxy::Upstream::new(&env_or("VERTICELAB_PY_UPSTREAM", "http://127.0.0.1:8000"))
```

## Estratégia de Remoção

### Fase 1: Validar sem Proxy (CI)
```bash
# Teste local (antes de remover arquivos):
VERTICELAB_SEM_PROXY=1 cargo test

# CI: rodar com flag para validar que nenhuma rota cai de volta ao Python
```

### Fase 2: Remover Python (depois que CI passou)
1. Deletar `app/` inteiro
2. Deletar `Dockerfile.python`
3. Remover Python do docker-compose.yml

### Fase 3: Remover Proxy Shim (final)
1. Deletar `backend-rs/src/proxy.rs`
2. Remover importação de proxy em main.rs
3. Remover fallback do roteador
4. Remover `VERTICELAB_PY_UPSTREAM` env var

## Validação de Rotas

**Antes de remover**: Confirmar que toda a superfície HTTP é coberta.

Rotas migradas (backend-rs/src/rotas_liberadas.json):
- Liberadas: 203 ✅
- Pendentes: 0 ✅
- Rotas sem par (soNoRust): verificar se estão sendo usadas

## Comando para Testar Proxy-Off

```bash
# Desligar proxy e validar que as 203 rotas respondem do Rust
VERTICELAB_SEM_PROXY=1 cargo test --test agente_paridade
VERTICELAB_SEM_PROXY=1 cargo test --test publish_paridade

# Se passar: proxy-off seguro
```

## Próximas Ações

1. ✅ Promover 6 rotas de auth/users
2. ⏳ Rodar CI local com VERTICELAB_SEM_PROXY=1
3. ⏳ Validar zero fallback ao Python
4. ⏳ Remover app/ Python
5. ⏳ Remover Dockerfile.python
6. ⏳ Remover proxy.rs
7. ⏳ Cleanup: docker-compose, CI workflows

---
**Nota**: Proxy permanece ativo enquanto Python legado existe. Com VERTICELAB_SEM_PROXY=1,
rota não migrada retorna 404 (falha segura) em vez de encaminhar ao Python.
