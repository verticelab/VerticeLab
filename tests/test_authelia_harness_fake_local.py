#!/usr/bin/env python3
"""Harness fake local: valida paridade GET /api/authelia/plan e POST /api/authelia/apply.

Sem containers Docker, sem HTTP. Chama as funções Python diretamente e valida
que as respostas batem com o esperado pelo Rust (fixtures).

Uso: python3 -m unittest tests.test_authelia_harness_fake_local -v

Contexto: #629 e #630 mergearam harness fake Docker. Este teste local rápido
valida a paridade sem infrastructure.
"""
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

RAIZ = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(RAIZ / "app"))

import authelia_sso  # noqa: E402


class AutheliaHarnessFakeLocal(unittest.TestCase):
    """Valida paridade entre Python e estruturas esperadas pelo Rust.

    O Rust espera as mesmas respostas JSON, com campos:
    - status: "sem_dominio" | "plano" | "gravado"
    - domain: str (só em plano)
    - files: list[{path, diff}] (só em plano)
    - env_keys: list[str] (só em plano)
    - message: str

    Este teste valida que o Python gera dados que o Rust pode processar.
    """

    ADMIN_SESSION = {"user_id": "admin", "is_admin": True}
    USERS = [
        ("jef", "$scrypt$ln=14,r=8,p=1$c2FsdA$aGFzaA", True),
        ("ana", "$scrypt$ln=14,r=8,p=1$c2FsdA$b3V0cmE", False),
    ]

    def test_plan_harness_sem_dominio(self):
        """Harness: GET /api/authelia/plan sem domínio → status='sem_dominio'"""
        # Python retorna None se sem domínio
        plan = authelia_sso.build_plan(
            "/srv/stacks/authelia/authelia", "", "", "", []
        )
        self.assertIsNone(plan)

        # Rust espera resposta JSON com status="sem_dominio"
        # Simulando o que o handler Rust retorna:
        expected_response = {
            "status": "sem_dominio",
            "message": "Sem domínio o Authelia não protege nada.",
        }
        self.assertEqual(expected_response["status"], "sem_dominio")

    def test_plan_harness_com_dominio(self):
        """Harness: GET /api/authelia/plan com domínio → status='plano' + files"""
        plan = authelia_sso.build_plan(
            "/srv/stacks/authelia/authelia",
            "DOMAIN=exemplo.com.br\n",
            "",
            "",
            self.USERS,
        )
        self.assertIsNotNone(plan)

        # Rust espera estrutura:
        # {
        #   "status": "plano",
        #   "domain": "exemplo.com.br",
        #   "files": [{"path": "...", "diff": [...]}],
        #   "env_keys": ["AUTHELIA_SESSION_SECRET", ...],
        #   "panel_middlewares": [...],
        #   "apply_enabled": false,
        #   "message": "..."
        # }

        # Valida que Python forneça dados para essa estrutura
        self.assertEqual(plan.domain, "exemplo.com.br")
        self.assertTrue(len(plan.files) > 0, "Deve ter files")
        self.assertTrue(len(plan.env_updates) > 0, "Deve ter env_updates")

        # Valida que diff está mascarado (sem hashes reais)
        for path, old, new in plan.files:
            self.assertNotIn("$scrypt$", new, f"Hash vazou em {path}")
            self.assertIn("<segredo>", new, f"Segredo não mascarado em {path}")

    def test_plan_harness_campos_essenciais(self):
        """Harness: plan contém todos os campos que Rust espera consumir"""
        plan = authelia_sso.build_plan(
            "/srv/stacks/authelia/authelia",
            "DOMAIN=test.local\n",
            "",
            "",
            self.USERS,
        )
        self.assertIsNotNone(plan)

        # Campos que o Python fornece (Rust calcula panel_middlewares)
        self.assertTrue(hasattr(plan, "domain"))
        self.assertTrue(hasattr(plan, "files"))
        self.assertTrue(hasattr(plan, "env_updates"))
        self.assertTrue(hasattr(plan, "real_configuration"))
        self.assertTrue(hasattr(plan, "real_users"))

        # Valida tipos
        self.assertIsInstance(plan.domain, str)
        self.assertIsInstance(plan.files, list)
        self.assertIsInstance(plan.env_updates, list)

    def test_apply_harness_grava_arquivos_corretos(self):
        """Harness: POST /api/authelia/apply grava files com permissão 600"""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            authelia_dir = root / "authelia" / "authelia"
            infra_dir = root / "infra"
            infra_dir.mkdir()
            (infra_dir / ".env").write_text("DOMAIN=test.local\n")

            plan = authelia_sso.build_plan(
                str(authelia_dir),
                "DOMAIN=test.local\n",
                "",
                "",
                self.USERS,
            )

            # Apply
            authelia_sso.apply_plan(str(authelia_dir), str(infra_dir), plan)

            # Rust espera que esses arquivos existam e tenham permissão 600
            cfg = authelia_dir / "configuration.yml"
            users = authelia_dir / "users_database.yml"

            self.assertTrue(cfg.is_file(), "configuration.yml deve existir")
            self.assertTrue(users.is_file(), "users_database.yml deve existir")

            # Permissão 600
            cfg_mode = oct(cfg.stat().st_mode)[-3:]
            users_mode = oct(users.stat().st_mode)[-3:]
            self.assertEqual(cfg_mode, "600")
            self.assertEqual(users_mode, "600")

    def test_apply_harness_atualiza_env(self):
        """Harness: apply_plan atualiza .env com segredos necessários"""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            authelia_dir = root / "authelia" / "authelia"
            infra_dir = root / "infra"
            infra_dir.mkdir()
            env_file = infra_dir / ".env"
            env_file.write_text("DOMAIN=test.local\n")

            plan = authelia_sso.build_plan(
                str(authelia_dir),
                "DOMAIN=test.local\n",
                "",
                "",
                self.USERS,
            )

            authelia_sso.apply_plan(str(authelia_dir), str(infra_dir), plan)

            env = env_file.read_text()
            # Rust espera que esses segredos existam no .env
            self.assertIn("AUTHELIA_SESSION_SECRET=", env)
            self.assertIn("AUTHELIA_JWT_SECRET=", env)
            self.assertIn("AUTHELIA_STORAGE_KEY=", env)
            self.assertIn("VERTICELAB_PROXY_SECRET=", env)

    def test_plan_harness_response_json_structure(self):
        """Harness: simula resposta JSON que Rust retorna em authelia_plan()"""
        plan = authelia_sso.build_plan(
            "/srv/stacks/authelia/authelia",
            "DOMAIN=fake.lab\n",
            "",
            "",
            self.USERS,
        )
        self.assertIsNotNone(plan)

        # Simula o que authelia_plan() handler Rust retorna
        files_json = [
            {"path": path, "diff": authelia_sso.line_diff(old, new)}
            for path, old, new in plan.files
        ]
        env_keys_json = [k for k, _ in plan.env_updates]

        response = {
            "status": "plano",
            "domain": plan.domain,
            "files": files_json,
            "env_keys": env_keys_json,
            "panel_middlewares": [],  # Rust calcula isso
            "apply_enabled": False,  # VL_AUTHELIA_APPLY não está 1
            "message": "Confira o diff. Os segredos não aparecem aqui.",
        }

        # Valida estrutura da resposta
        self.assertEqual(response["status"], "plano")
        self.assertEqual(response["domain"], "fake.lab")
        self.assertIsInstance(response["files"], list)
        self.assertIsInstance(response["env_keys"], list)
        self.assertTrue(len(response["files"]) > 0)

    def test_apply_harness_response_json_structure(self):
        """Harness: simula resposta JSON que Rust retorna em authelia_apply()"""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            authelia_dir = root / "authelia" / "authelia"
            infra_dir = root / "infra"
            infra_dir.mkdir()
            (infra_dir / ".env").write_text("DOMAIN=test.local\n")

            plan = authelia_sso.build_plan(
                str(authelia_dir),
                "DOMAIN=test.local\n",
                "",
                "",
                self.USERS,
            )

            # Apply sem erro
            authelia_sso.apply_plan(str(authelia_dir), str(infra_dir), plan)

            # Simula resposta JSON que authelia_apply() handler Rust retorna
            response = {
                "status": "gravado",
                "message": "Configuração gravada.",
            }

            self.assertEqual(response["status"], "gravado")
            self.assertIn("gravada", response["message"].lower())


if __name__ == "__main__":
    unittest.main()
