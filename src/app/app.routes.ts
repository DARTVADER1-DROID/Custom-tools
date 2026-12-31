import { Routes } from '@angular/router';

export const routes: Routes = [
  {
    path: '',
    loadComponent: () => import('./pages/dashboard/dashboard.page').then(m => m.DashboardPage)
  },
  {
    path: 'check-in',
    loadComponent: () => import('./pages/coming-soon/coming-soon.page').then(m => m.ComingSoonPage),
    data: { title: 'Vehicle check-in', detail: 'The check-in screen will be connected to CheckInService through the Tauri command boundary.' }
  },
  {
    path: 'checkout',
    loadComponent: () => import('./pages/coming-soon/coming-soon.page').then(m => m.ComingSoonPage),
    data: { title: 'Vehicle checkout', detail: 'Checkout is intentionally unavailable until the backend checkout service exists.' }
  },
  {
    path: 'floors',
    loadComponent: () => import('./pages/coming-soon/coming-soon.page').then(m => m.ComingSoonPage),
    data: { title: 'Floor management', detail: 'Floor CRUD will be enabled after its typed Tauri commands are registered.' }
  },
  {
    path: 'slots',
    loadComponent: () => import('./pages/coming-soon/coming-soon.page').then(m => m.ComingSoonPage),
    data: { title: 'Slot management', detail: 'Slot CRUD will be enabled after its typed Tauri commands are registered.' }
  },
  {
    path: 'facility',
    loadComponent: () => import('./pages/coming-soon/coming-soon.page').then(m => m.ComingSoonPage),
    data: { title: 'Facility availability', detail: 'Availability controls will be connected to FacilityAvailabilityService.' }
  },
  { path: '**', redirectTo: '' }
];