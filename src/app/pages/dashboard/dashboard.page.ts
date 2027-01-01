import { Component, OnInit, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';
import { FacilityOverview, ParkWiseApi } from '../../core/backend/parkwise-api.service';

@Component({standalone:true,imports:[RouterLink],selector:'pw-dashboard-page',templateUrl:'./dashboard.page.html',styleUrl:'./dashboard.page.css'})
export class DashboardPage implements OnInit {
 private readonly api=inject(ParkWiseApi);readonly overview=signal<FacilityOverview|null>(null);readonly loading=signal(true);readonly error=signal('');
 ngOnInit(){void this.refresh();}
 async refresh(){this.loading.set(true);this.error.set('');try{this.overview.set(await this.api.facilityOverview());}catch(e){this.error.set(String(e));}finally{this.loading.set(false);}}
}