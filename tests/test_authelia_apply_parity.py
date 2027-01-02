"""[Authelia Paridade] POST /api/authelia/apply: lógica no Python validada, resposta igual no Rust.

Testa que apply_plan do Python gera o mesmo resultado esperado pelo Rust.
Sem HTTP: chama a função Python diretamente com cases pré-definidos.

python3 -m unittest discover tests -p test_authelia_apply_parity.py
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


class AutheliaApplyParidade(unittest.TestCase):
    USERS = [
        ("jef", "$scrypt$ln=14,r=8,p=1$c2FsdA$aGFzaA", True),
        ("ana", "$scrypt$ln=14,r=8,p=1$c2FsdA$b3V0cmE", False),
    ]

    def test_grava_arquivos_authelia_e_segredos_env(self):
        """Valida que apply_plan grava configuration.yml, users_database.yml e atualiza .env"""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            authelia_dir = root / "authelia" / "authelia"
            infra_dir = root / "infra"
            infra_dir.mkdir()

            # Cria .env inicial
            env_file = infra_dir / ".env"
            env_file.write_text("DOMAIN=exemplo.com.br\nOUTRAS_CHAVES=valor\n")

            # Monta plano
            plan = authelia_sso.build_plan(
                str(authelia_dir),
                "DOMAIN=exemplo.com.br\n",
                "",
                "",
                self.USERS,
            )
            self.assertIsNotNone(plan)

            # Aplica plano
            authelia_sso.apply_plan(str(authelia_dir), str(infra_dir), plan)

            # Valida arquivos criados
            self.assertTrue((authelia_dir / "configuration.yml").is_file())
            self.assertTrue((authelia_dir / "users_database.yml").is_file())

            # Valida permissões (600 = -rw-------)
            for file_path in [
                authelia_dir / "configuration.yml",
                authelia_dir / "users_database.yml",
            ]:
                mode = oct(file_path.stat().st_mode)[-3:]
                self.assertEqual(mode, "600", f"{file_path} deve ter permissão 600")

            # Valida conteúdo
            cfg = (authelia_dir / "configuration.yml").read_text()
            self.assertIn("auth.exemplo.com.br", cfg)
            self.assertIn("server:", cfg)
            self.assertIn("session:", cfg)

            users = (authelia_dir / "users_database.yml").read_text()
            self.assertIn("jef", users)
            self.assertIn("ana", users)
            self.assertIn("admins", users)

            # Valida .env atualizado
            env_updated = env_file.read_text()
            self.assertIn("DOMAIN=exemplo.com.br", env_updated)
            self.assertIn("OUTRAS_CHAVES=valor", env_updated)
            self.assertIn("AUTHELIA_SESSION_SECRET=", env_updated)
            self.assertIn("AUTHELIA_JWT_SECRET=", env_updated)
            self.assertIn("AUTHELIA_STORAGE_KEY=", env_updated)
            self.assertIn("VERTICELAB_PROXY_SECRET=", env_updated)

    def test_reutiliza_segredos_existentes_no_env(self):
        """Valida que apply_plan não sobrescreve segredos já presentes"""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            authelia_dir = root / "authelia" / "authelia"
            infra_dir = root / "infra"
            infra_dir.mkdir()

            # .env com segredos fixos
            env_file = infra_dir / ".env"
            env_file.write_text(
                "DOMAIN=exemplo.com.br\n"
                "AUTHELIA_SESSION_SECRET=segredo-session-fixo\n"
                "AUTHELIA_JWT_SECRET=segredo-jwt-fixo\n"
                "AUTHELIA_STORAGE_KEY=segredo-storage-fixo\n"
            )

            plan = authelia_sso.build_plan(
                str(authelia_dir),
                env_file.read_text(),
                "",
                "",
                self.USERS,
            )

            # apply_plan não deve adicionar segredos se já existem
            authelia_sso.apply_plan(str(authelia_dir), str(infra_dir), plan)

            env_updated = env_file.read_text()
            # Segredos não devem ser duplicados
            self.assertEqual(env_updated.count("AUTHELIA_SESSION_SECRET="), 1)
            self.assertEqual(env_updated.count("AUTHELIA_JWT_SECRET="), 1)
            self.assertEqual(env_updated.count("AUTHELIA_STORAGE_KEY="), 1)

    def test_recusa_symlink_no_env(self):
        """Valida que apply_plan recusa .env simbólico"""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            authelia_dir = root / "authelia" / "authelia"
            infra_dir = root / "infra"
            infra_dir.mkdir()

            # Cria .env real em outro lugar
            real_env = root / "real.env"
            real_env.write_text("DOMAIN=exemplo.com.br\n")

            # Cria symlink
            link_env = infra_dir / ".env"
            link_env.symlink_to(real_env)

            plan = authelia_sso.build_plan(
                str(authelia_dir),
                "DOMAIN=exemplo.com.br\n",
                "",
                "",
                self.USERS,
            )

            with self.assertRaises(ValueError) as ctx:
                authelia_sso.apply_plan(str(authelia_dir), str(infra_dir), plan)
            self.assertIn("link simbólico", str(ctx.exception))

    def test_recusa_symlink_em_arquivo_authelia(self):
        """Valida que apply_plan recusa symlinks em configuration.yml e users_database.yml"""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            authelia_dir = root / "authelia" / "authelia"
            infra_dir = root / "infra"
            infra_dir.mkdir()
            (infra_dir / ".env").write_text("DOMAIN=exemplo.com.br\n")

            # Cria symlink para configuration.yml
            outside = root / "outside.yml"
            outside.write_text("conteudo_original")
            (authelia_dir / "configuration.yml").parent.mkdir(parents=True)
            (authelia_dir / "configuration.yml").symlink_to(outside)

            plan = authelia_sso.build_plan(
                str(authelia_dir),
                "DOMAIN=exemplo.com.br\n",
                "",
                "",
                self.USERS,
            )

            with self.assertRaises(ValueError):
                authelia_sso.apply_plan(str(authelia_dir), str(infra_dir), plan)

            # Arquivo original deve estar intacto
            self.assertEqual(outside.read_text(), "conteudo_original")

    def test_cria_diretorio_authelia_se_nao_existe(self):
        """Valida que apply_plan cria o diretório do authelia se não existir"""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            authelia_dir = root / "novo" / "authelia" / "authelia"
            infra_dir = root / "infra"
            infra_dir.mkdir()
            (infra_dir / ".env").write_text("DOMAIN=exemplo.com.br\n")

            plan = authelia_sso.build_plan(
                str(authelia_dir),
                "DOMAIN=exemplo.com.br\n",
                "",
                "",
                self.USERS,
            )

            authelia_sso.apply_plan(str(authelia_dir), str(infra_dir), plan)

            self.assertTrue(authelia_dir.is_dir())
            self.assertTrue((authelia_dir / "configuration.yml").is_file())


if __name__ == "__main__":
    unittest.main()
