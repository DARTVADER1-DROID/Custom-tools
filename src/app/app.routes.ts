import { Routes } from '@angular/router';

export const routes: Routes = [
  { path: '', loadComponent: () => import('./pages/dashboard/dashboard.page').then(m => m.DashboardPage) },
  { path: 'check-in', loadComponent: () => import('./pages/check-in/check-in.page').then(m => m.CheckInPage) },
  { path: 'checkout', loadComponent: () => import('./pages/checkout/checkout.page').then(m => m.CheckoutPage) },
  { path: 'settings', loadComponent: () => import('./pages/settings/settings.page').then(m => m.SettingsPage) },
  { path: 'floors', loadComponent: () => import('./pages/floors/floors.page').then(m => m.FloorsPage) },
  { path: 'slots', loadComponent: () => import('./pages/slots/slots.page').then(m => m.SlotsPage) },
  { path: 'facility', loadComponent: () => import('./pages/facility/facility.page').then(m => m.FacilityPage) },
  { path: '**', redirectTo: '' }
];