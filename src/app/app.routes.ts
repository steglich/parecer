import { Routes } from '@angular/router';
import { Research } from './features/research/research';

export const routes: Routes = [
  { path: '', component: Research, title: 'Pesquisa' },
  {
    path: 'historico',
    title: 'Histórico',
    loadComponent: () => import('./features/history/history').then((m) => m.History),
  },
  {
    path: 'historico/:id',
    title: 'Histórico',
    loadComponent: () =>
      import('./features/history/history-detail/history-detail').then((m) => m.HistoryDetail),
  },
  {
    path: 'configuracoes',
    title: 'Configurações',
    loadComponent: () => import('./features/settings/settings').then((m) => m.Settings),
  },
  { path: '**', redirectTo: '' },
];
