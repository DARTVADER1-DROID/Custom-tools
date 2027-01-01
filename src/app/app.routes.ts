import { Routes } from '@angular/router';

export const routes: Routes = [
  { path: '', loadComponent: () => import('./pages/dashboard/dashboard.page').then(m => m.DashboardPage) },
  { path: 'check-in', loadComponent: () => import('./pages/check-in/check-in.page').then(m => m.CheckInPage) },
  { path: 'checkout', loadComponent: () => import('./pages/coming-soon/coming-soon.page').then(m => m.ComingSoonPage), data: { title: 'Vehicle checkout', detail: 'The current backend does not yet contain a checkout service to find active sessions, calculate the final fee and move a vehicle into awaiting-payment state. Payment confirmation is therefore not exposed as an unsafe shortcut.' } },
  { path: 'floors', loadComponent: () => import('./pages/floors/floors.page').then(m => m.FloorsPage) },
  { path: 'slots', loadComponent: () => import('./pages/slots/slots.page').then(m => m.SlotsPage) },
  { path: 'facility', loadComponent: () => import('./pages/facility/facility.page').then(m => m.FacilityPage) },
  { path: '**', redirectTo: '' }
];