// Navegacao unica: 5 lugares + abas do Sistema. O mapa lugar/aba -> rota/hash
// mora em lib/redesenho-nav.js; aqui so o icone (glyphicon/lucide, mesmo
// tamanho/traco) de cada um e as telas de Mais.
import {
  Activity, Bell, Boxes, DatabaseBackup, FolderGit2, FolderOpen, Globe2, History,
  HardDrive, History as HistoryIcon, Home, LayoutDashboard, LayoutGrid, Palette, Server, Settings, ShoppingBag, Sparkles,
} from 'lucide-svelte';
import { placesFor, systemTabsFor } from '../lib/redesenho-nav.js';
import registro from '../lib/funcionalidades.json';

const PLACE_ICONS = {
  inicio: Home, apps: LayoutGrid, loja: ShoppingBag, arquivos: FolderOpen, sistema: Server,
};
export const placeItemsFor = (role) => placesFor(role).map((place) => ({ ...place, icon: PLACE_ICONS[place.id] }));

// Abas do Sistema, fixas na barra: Resumo, Operacao, Hosts, Backups,
// Rede e dominio, IA do Hades, Configuracoes.
const SYSTEM_TAB_ICONS = {
  resumo: LayoutDashboard, operacao: Activity, hosts: Server, backups: DatabaseBackup,
  rede: Globe2, ia: Sparkles, configuracoes: Settings, discos: HardDrive, historico: HistoryIcon,
};
export const systemTabItemsFor = (role) =>
  systemTabsFor(role).map((tab) => ({ ...tab, icon: SYSTEM_TAB_ICONS[tab.id] }));

// Ctrl+K le do registro versionado (docs/funcionalidades.json, copia em
// lib/funcionalidades.json conferida por teste): funcionalidade ativa com
// ctrlk entra aqui; sumir do registro some da busca e o teste acusa.
const SEARCH_ICONS = {
  inicio: Home, apps: LayoutGrid, conteineres: Boxes, loja: ShoppingBag, arquivos: FolderOpen,
  'sistema-resumo': LayoutDashboard, 'sistema-operacao': Activity, 'sistema-hosts': Server,
  'sistema-discos': HardDrive, 'versoes-git': FolderGit2, 'arquivos-compartilhar': FolderOpen, 'sistema-backups': DatabaseBackup, 'sistema-rede': Globe2,
  'sistema-ia': Sparkles, configuracoes: Settings, historico: HistoryIcon, alertas: Bell,
  aparencia: Palette,
};
export const SEARCH_SCREENS_RD = registro.funcionalidades
  .filter((f) => f.estado === 'ativa' && f.ctrlk)
  .map((f) => ({
    id: f.id, labelKey: f.labelKey, icon: SEARCH_ICONS[f.id] ?? LayoutGrid,
    route: f.route, section: f.section, hash: f.tela, words: f.words, admin: f.admin,
  }));
export const searchScreensRdFor = (role) => SEARCH_SCREENS_RD.filter((i) => !i.admin || role === 'admin');
