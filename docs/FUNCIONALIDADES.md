# Funcionalidades do VerticeLab

Gerado de docs/funcionalidades.json (node docs/gerar-funcionalidades.mjs). Nao editar a mao.

Funcionalidade ativa nao some sem virar removida-aprovada aqui; teste falha se tela/hash/componente sumir.

| id | nome | modulo | tela/hash | componente | API | estado |
|---|---|---|---|---|---|---|
| inicio | Início (widgets e favoritos) | inicio | #/inicio | template/views/HomeView.svelte | /api/apps | ativa |
| apps | Apps instalados | apps | #/apps | template/views/AppsView.svelte | /api/apps | ativa |
| conteineres | Contêineres (vista dos apps) | apps | #/apps/conteineres | template/views/GitOpsView.svelte | /api/containers | ativa |
| loja | Loja / instalar app | loja | #/loja | template/views/StoreView.svelte | /api/store | ativa |
| versoes-git | Versões e Git do app | apps | #/apps/conteineres | template/views/GitOpsView.svelte | /api/apps | ativa |
| arquivos | Arquivos | arquivos | #/arquivos | template/views/FilesView.svelte | /api/files | ativa |
| arquivos-compartilhar | Arquivos: Compartilhar (Samba/WebDAV) | arquivos | #/arquivos | components/files/SharesPanel.svelte | /api/files/shares | ativa |
| sistema-resumo | Sistema: Resumo | sistema | #/sistema/resumo | template/views/OverviewView.svelte | /api/system | ativa |
| sistema-operacao | Sistema: Operação | sistema | #/sistema/operacao | template/views/OperationView.svelte | /api/system | ativa |
| sistema-hosts | Hosts e terminal SSH | sistema | #/sistema/hosts | template/views/HostsView.svelte | /api/hosts | ativa |
| sistema-discos | Discos: SMART, uso, limpeza e união | sistema | #/sistema/discos | template/views/settings/HostModule.svelte | /api/disks | ativa |
| discos-smart | Detalhe SMART por disco e teste | sistema | #/sistema/discos | components/StorageDetail.svelte | /api/disks/{nome}/smart-test | ativa |
| sistema-backups | Backups | sistema | #/sistema/backups | template/views/SettingsView.svelte | /api/backups | ativa |
| sistema-rede | Rede e domínio | sistema | #/sistema/rede | template/views/SettingsView.svelte | /api/network | ativa |
| sistema-ia | IA do Hades | sistema | #/sistema/ia | template/views/SettingsView.svelte | /api/ai | ativa |
| configuracoes | Configurações (cards por opção) | sistema | #/sistema/configuracoes | template/views/SettingsView.svelte | — | ativa |
| historico | Histórico / deploys / logs de atividade | sistema | #/sistema/historico | template/views/HistoryView.svelte | /api/history | ativa |
| alertas | Centro de alertas | sistema | #/alertas | template/views/AlertsView.svelte | /api/alerts | ativa |
| aparencia | Aparência e tema claro/escuro | sistema | #/sistema/configuracoes/aparencia | template/views/AppearanceView.svelte | /api/appearance | ativa |
| conta | Conta e sessão | sistema | #/sistema/configuracoes/geral | template/views/SettingsView.svelte | /api/auth/me | ativa |
| usuarios | Usuários | sistema | #/sistema/configuracoes/usuarios | template/views/SettingsView.svelte | /api/users | ativa |
| sso | SSO / Authelia | sistema | #/sistema/configuracoes/sso | template/views/SettingsView.svelte | — | ativa |
| chaves | Chaves e credenciais | sistema | #/sistema/configuracoes/chaves | template/views/SettingsView.svelte | — | ativa |
| notificacoes | Notificações (configuração) | sistema | #/sistema/configuracoes/notificacoes | template/views/SettingsView.svelte | — | ativa |
| servidor | Servidor do painel | sistema | #/sistema/configuracoes/servidor | template/views/SettingsView.svelte | /api/host | ativa |
| importar | Importar | sistema | #/sistema/configuracoes/importar | template/views/SettingsView.svelte | — | ativa |
| ferramentas | Ferramentas opcionais | sistema | #/sistema/configuracoes/ferramentas | template/views/SettingsView.svelte | — | ativa |
| servicos-apps | Serviços dos apps (ocultar/grupos) | apps | #/sistema/configuracoes/servicos | template/views/SettingsView.svelte | — | ativa |
| atualizar-apps | Atualizar apps | apps | #/sistema/configuracoes/atualizar-apps | template/views/SettingsView.svelte | — | ativa |
| widgets-inicio | Widgets do Início | inicio | #/sistema/configuracoes/widgets | template/views/SettingsView.svelte | — | ativa |
| pwa | App instalado (PWA) | sistema | #/sistema/configuracoes/pwa | template/views/SettingsView.svelte | — | ativa |
| perigo | Zona de perigo | sistema | #/sistema/configuracoes/perigo | template/views/SettingsView.svelte | — | ativa |
| busca | Busca Ctrl+K | shell | — | components/SearchDialog.svelte | — | ativa |
| tema-sol-lua | Sol/lua em todas as telas | shell | — | ui/ThemeToggle.svelte | /api/appearance | ativa |
| sensores | Sensores do host | sistema | #/sistema/operacao | components/SensorsDetail.svelte | /api/system | ativa |
| ajuda-mais | Ajuda / Mais (lista antiga) | — | — | — | — | removida-aprovada |
| layout-atual-modulos | Layouts Atual e Módulos | — | — | — | — | removida-aprovada |
| banner-alertas | Banner de alertas do layout antigo | — | — | — | — | removida-aprovada |
| mobile-antigo | Telas mobile do layout antigo (Home/Operação/Mais) | — | — | — | — | removida-aprovada |
