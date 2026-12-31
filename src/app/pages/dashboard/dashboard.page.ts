import { Component } from '@angular/core';
import { RouterLink } from '@angular/router';

@Component({
  standalone: true,
  imports: [RouterLink],
  selector: 'pw-dashboard-page',
  templateUrl: './dashboard.page.html',
  styleUrl: './dashboard.page.css'
})
export class DashboardPage {
  readonly metrics = [
    { label: 'Occupied spaces', value: '—', note: 'Live occupancy will appear when dashboard queries are available', icon: '▦' },
    { label: 'Available spaces', value: '—', note: 'Based on active floors and available slots', icon: '◫' },
    { label: 'Vehicles inside', value: '—', note: 'Active parking sessions', icon: '↗' },
    { label: 'Awaiting payment', value: '—', note: 'Vehicles at the exit workflow', icon: '₹' }
  ];
}