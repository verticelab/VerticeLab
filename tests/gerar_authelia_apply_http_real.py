#!/usr/bin/env python3
"""Teste de paridade HTTP POST /api/authelia/apply entre Python e Rust em containers reais.

Requer: docker-compose -f infra/docker-compose.authelia-parity.yml up

Depois: python3 tests/gerar_authelia_apply_http_real.py

Faz requisições HTTP contra Python (8000) e Rust (8100) e valida que as respostas
batem ao aplicar o plano do Authelia (gravando arquivos e atualizando .env).

Uso: python3 tests/gerar_authelia_apply_http_real.py
"""
import asyncio
import json
import sys
import time
from pathlib import Path

try:
    import httpx
except ImportError:
    print("httpx não instalado. Use: pip install httpx")
    sys.exit(1)

RAIZ = Path(__file__).resolve().parent.parent
PYTHON_URL = "http://127.0.0.1:8000"
RUST_URL = "http://127.0.0.1:8100"

# Cookie de sessão fake (será mockado internamente)
ADMIN_COOKIE = "vl_session=admin-token-teste"


async def test_authelia_apply():
    async with httpx.AsyncClient(timeout=5) as client:
        # Primeiro, obtém o plano de ambos
        print("📋 Obtendo plano do Python...")
        try:
            resp_plan_py = await client.get(
                f"{PYTHON_URL}/api/authelia/plan",
                headers={"Cookie": ADMIN_COOKIE},
            )
            if resp_plan_py.status_code != 200:
                print(f"❌ Python plan: {resp_plan_py.status_code}")
                return False
            plan_py = resp_plan_py.json()
            print(f"✓ Python plan obtido: status={plan_py.get('status')}")
        except Exception as e:
            print(f"❌ Python plan: {e}")
            return False

        print("📋 Obtendo plano do Rust...")
        try:
            resp_plan_rs = await client.get(
                f"{RUST_URL}/api/authelia/plan",
                headers={"Cookie": ADMIN_COOKIE},
            )
            if resp_plan_rs.status_code != 200:
                print(f"❌ Rust plan: {resp_plan_rs.status_code}")
                return False
            plan_rs = resp_plan_rs.json()
            print(f"✓ Rust plan obtido: status={plan_rs.get('status')}")
        except Exception as e:
            print(f"❌ Rust plan: {e}")
            return False

        # Valida que planos batem
        if plan_py.get("status") != plan_rs.get("status"):
            print(
                f"❌ Status diferente: Python={plan_py.get('status')}, Rust={plan_rs.get('status')}"
            )
            return False

        # Se sem_dominio em ambos, não há o que aplicar
        if plan_py.get("status") == "sem_dominio":
            print("✓ Ambos retornam sem_dominio (esperado sem DOMAIN)")
            return True

        # Aplica plano no Python
        print("\n🔧 Aplicando plano no Python...")
        apply_req_py = {"confirm": True}
        try:
            resp_apply_py = await client.post(
                f"{PYTHON_URL}/api/authelia/apply",
                json=apply_req_py,
                headers={"Cookie": ADMIN_COOKIE},
            )
            py_apply_status = resp_apply_py.status_code
            py_apply_body = (
                resp_apply_py.json() if py_apply_status == 200 else resp_apply_py.text
            )
            print(f"✓ Python apply: status={py_apply_status}")
        except Exception as e:
            print(f"❌ Python apply: {e}")
            return False

        # Aplica plano no Rust
        print("🔧 Aplicando plano no Rust...")
        apply_req_rs = {"confirm": True}
        try:
            resp_apply_rs = await client.post(
                f"{RUST_URL}/api/authelia/apply",
                json=apply_req_rs,
                headers={"Cookie": ADMIN_COOKIE},
            )
            rs_apply_status = resp_apply_rs.status_code
            rs_apply_body = (
                resp_apply_rs.json() if rs_apply_status == 200 else resp_apply_rs.text
            )
            print(f"✓ Rust apply: status={rs_apply_status}")
        except Exception as e:
            print(f"❌ Rust apply: {e}")
            return False

        # Valida que status batem
        if py_apply_status != rs_apply_status:
            print(
                f"❌ Apply status diferente: Python={py_apply_status}, Rust={rs_apply_status}"
            )
            return False

        # Se sucesso, valida resposta
        if py_apply_status == 200:
            py_status = py_apply_body.get("status")
            rs_status = rs_apply_body.get("status")
            if py_status != rs_status:
                print(
                    f"❌ Apply response status diferente: Python={py_status}, Rust={rs_status}"
                )
                return False
            print(f"✓ Apply response status: {py_status}")

        print("\n✓ Paridade de apply validada!")
        return True


if __name__ == "__main__":
    print("🔄 Validando paridade POST /api/authelia/apply entre Python e Rust...")
    print(f"Python: {PYTHON_URL}")
    print(f"Rust:   {RUST_URL}\n")

    # Aguarda containers ficarem prontos (retry)
    for tentativa in range(30):
        try:
            result = asyncio.run(test_authelia_apply())
            sys.exit(0 if result else 1)
        except Exception as e:
            if tentativa < 29:
                print(f"⏳ Aguardando... ({tentativa+1}/30)")
                time.sleep(1)
            else:
                print(f"❌ Timeout: {e}")
                sys.exit(1)
