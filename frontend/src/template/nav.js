// Navegacao unica: 5 lugares + abas do Sistema. O mapa lugar/aba -> rota/hash
// mora em lib/redesenho-nav.js; aqui so o icone (glyphicon/lucide, mesmo
// tamanho/traco) de cada um e as telas de Mais.
import {
  Activity, Bell, Boxes, DatabaseBackup, FolderOpen, Globe2, History,
  Home, LayoutDashboard, LayoutGrid, Palette, Server, Settings, ShoppingBag, Sparkles,
} from 'lucide-svelte';
import { placesFor, systemTabsFor } from '../lib/redesenho-nav.js';

const PLACE_ICONS = {
  inicio: Home, apps: LayoutGrid, loja: ShoppingBag, arquivos: FolderOpen, sistema: Server,
};
export const placeItemsFor = (role) => placesFor(role).map((place) => ({ ...place, icon: PLACE_ICONS[place.id] }));

// Abas do Sistema, fixas na barra: Resumo, Operacao, Hosts, Backups,
// Rede e dominio, IA do Hades, Configuracoes.
const SYSTEM_TAB_ICONS = {
  resumo: LayoutDashboard, operacao: Activity, hosts: Server, backups: DatabaseBackup,
  rede: Globe2, ia: Sparkles, configuracoes: Settings,
};
export const systemTabItemsFor = (role) =>
  systemTabsFor(role).map((tab) => ({ ...tab, icon: SYSTEM_TAB_ICONS[tab.id] }));

// Telas dentro de Mais, na ordem em que aparecem la.
export const MORE_ITEMS = [
  { id: 'inicio-apps', labelKey: 'nav.homeApps', icon: LayoutGrid },
  { id: 'arquivos', labelKey: 'nav.files', icon: FolderOpen, admin: true },
  { id: 'historico', labelKey: 'nav.history', icon: History },
  { id: 'aparencia', labelKey: 'nav.appearance', icon: Palette },
  { id: 'configuracoes', labelKey: 'nav.settings', icon: Settings },
];
export const moreFor = (role) => MORE_ITEMS.filter((i) => !i.admin || role === 'admin');

// Ctrl+K: so destino que existe e abre o que promete, com a URL de cada um.
export const SEARCH_SCREENS_RD = [
  { id: 'inicio', labelKey: 'nav.home', icon: Home, route: 'inicio-apps', hash: '#/inicio', words: 'inicio home favoritos widgets' },
  { id: 'apps', labelKey: 'nav.gitops', icon: LayoutGrid, route: 'apps', hash: '#/apps', words: 'apps instalados' },
  { id: 'conteineres', labelKey: 'nav.containers', icon: Boxes, route: 'gitops', hash: '#/apps/conteineres', words: 'conteineres containers docker vista apps' },
  { id: 'loja', labelKey: 'nav.store', icon: ShoppingBag, route: 'loja', hash: '#/loja', admin: true, words: 'loja instalar catalogo' },
  { id: 'arquivos', labelKey: 'nav.files', icon: FolderOpen, route: 'arquivos', hash: '#/arquivos', admin: true, words: 'arquivos pastas' },
  { id: 'sistema-resumo', labelKey: 'rd.tab.resumo', icon: LayoutDashboard, route: 'inicio', hash: '#/sistema/resumo', words: 'sistema resumo saude host cpu memoria disco' },
  { id: 'sistema-operacao', labelKey: 'nav.ops', icon: Activity, route: 'operacao', hash: '#/sistema/operacao', words: 'sistema operacao host' },
  { id: 'sistema-hosts', labelKey: 'nav.hosts', icon: Server, route: 'sistema-hosts', hash: '#/sistema/hosts', admin: true, words: 'hosts terminal ssh tailnet orfeu' },
  { id: 'sistema-backups', labelKey: 'nav.backups', icon: DatabaseBackup, route: 'configuracoes', section: 'backup', hash: '#/sistema/backups', admin: true, words: 'backup copia restaurar' },
  { id: 'sistema-rede', labelKey: 'nav.networkDomain', icon: Globe2, route: 'configuracoes', section: 'rede', hash: '#/sistema/rede', admin: true, words: 'rede dominio cloudflare dns' },
  { id: 'sistema-ia', labelKey: 'nav.aiHades', icon: Sparkles, route: 'configuracoes', section: 'ia', hash: '#/sistema/ia', admin: true, words: 'ia hades modelo gateway' },
  { id: 'sistema-configuracoes', labelKey: 'nav.settings', icon: Settings, route: 'configuracoes', section: '', hash: '#/sistema/configuracoes', words: 'configuracoes segredos conta sessao aparencia' },
  { id: 'alertas', labelKey: 'rd.alerts.title', icon: Bell, route: 'alertas', hash: '#/alertas', words: 'alertas notificacoes sino' },
  { id: 'historico', labelKey: 'nav.history', icon: History, route: 'historico', hash: '#/sistema/historico', words: 'historico atividade registro' },
];
export const searchScreensRdFor = (role) => SEARCH_SCREENS_RD.filter((i) => !i.admin || role === 'admin');
