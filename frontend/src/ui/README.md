# ui/ — primitivos

Componentes únicos, sem regra de negócio: Button, IconButton, TabBar,
SearchBox, EmptyState, ThemeToggle. Tokens únicos de fonte/cor/borda/ícone
(`--vl-*` em template/template.css), alvo 44px, foco visível.

# modulos/ — compostos por domínio

Montam primitivos com a regra do domínio: `sistema/` (abas do Sistema),
`shell/` (topo/lateral/celular conforme migram). Tela só compõe módulos.
