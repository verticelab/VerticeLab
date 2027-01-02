// Navegacao unica do painel (decisao 2027-01-02): 5 lugares (Inicio, Apps,
// Loja, Arquivos, Sistema), sem layout alternativo. Preferencia antiga salva
// ('atual'/'modulos', no navegador ou na conta) cai na unica, sem quebrar
// rota/hash: o campo shell continua no payload so para migrar.
export const SHELL_DEFAULT = 'redesenho';
export const sanitizeShell = () => SHELL_DEFAULT;
