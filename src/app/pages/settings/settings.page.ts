import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { ParkWiseApi, ParkingSettings } from '../../core/backend/parkwise-api.service';

@Component({
 standalone:true,selector:'pw-settings-page',imports:[FormsModule],
 template:`
 <div class="page-heading"><div><div class="eyebrow">FACILITY CONFIGURATION</div><h1>Pricing settings</h1><p>Configure the hourly parking tariff and the grace period applied to new check-ins.</p></div></div>
 <section class="panel settings-panel"><div class="panel-title"><h2>Parking tariff</h2><p>Rates are stored in paise. Each new parking session keeps a snapshot of these settings.</p></div>
 @if(loading()){<div class="loading">Loading settings…</div>}@else{
 <form (ngSubmit)="save()" class="settings-form">
 <label>Hourly rate (₹)<input type="number" name="rate" [(ngModel)]="rateRupees" min="0.01" step="0.01" required><small>Amount charged for each billable hour or part of an hour.</small></label>
 <label>Grace period (minutes)<input type="number" name="grace" [(ngModel)]="graceMinutes" min="0" step="1" required><small>Parking time up to this duration is not charged.</small></label>
 <div class="pricing-note"><strong>Billing rule</strong><span>The grace period is deducted from total parking duration. Remaining time is rounded up to the next whole hour. A zero charge is recorded as no payment required.</span></div>
 <button class="primary" type="submit" [disabled]="saving()||!valid()">{{saving()?'Saving…':'Save pricing settings'}}</button>
 </form>}
 @if(settings();as s){<div class="saved-info">Current tariff: <strong>{{money(s.hourly_rate_paise)}} / hour</strong> · Grace period: <strong>{{s.grace_period_minutes}} minutes</strong></div>}
 @if(error()){<div class="error">{{error()}}</div>}@if(success()){<div class="success">{{success()}}</div>}
 </section>
 `,
 styles:[`.settings-panel{max-width:700px}.settings-form{display:grid;gap:16px}.settings-form label{display:grid;gap:7px;font-size:10px;font-weight:700;color:#617086;max-width:430px}.settings-form input{height:40px;border:1px solid var(--line);border-radius:7px;padding:0 11px;color:var(--ink)}.settings-form small{font-size:9px;color:#98a3b2;font-weight:400}.pricing-note{background:#f5f8fc;border:1px solid #e8edf4;border-radius:8px;padding:13px;display:grid;gap:6px;max-width:520px}.pricing-note strong{font-size:10px;color:#40516a}.pricing-note span{font-size:10px;color:#8290a2;line-height:1.6}.saved-info{margin-top:17px;padding-top:13px;border-top:1px solid var(--line);font-size:10px;color:#7c899b}.saved-info strong{color:#3d506a}.success{margin-top:12px;background:#eaf6ef;color:#287a58;padding:10px;border-radius:7px;font-size:11px}@media(max-width:600px){.settings-form label{max-width:none}}`]
})
export class SettingsPage implements OnInit {
 private readonly api=inject(ParkWiseApi);readonly settings=signal<ParkingSettings|null>(null);readonly loading=signal(true);readonly saving=signal(false);readonly error=signal('');readonly success=signal('');
 rateRupees=0;graceMinutes=0;
 ngOnInit(){void this.load();}
 async load(){try{const s=await this.api.getParkingSettings();this.settings.set(s);if(s){this.rateRupees=s.hourly_rate_paise/100;this.graceMinutes=s.grace_period_minutes;}}catch(e){this.error.set(String(e));}finally{this.loading.set(false);}}
 valid(){return Number.isFinite(this.rateRupees)&&this.rateRupees>0&&Number.isInteger(this.graceMinutes)&&this.graceMinutes>=0;}
 async save(){if(!this.valid())return;this.saving.set(true);this.error.set('');this.success.set('');try{const s=await this.api.updateParkingSettings(Math.round(this.rateRupees*100),this.graceMinutes);this.settings.set(s);this.success.set('Pricing settings saved. New check-ins will use this tariff.');}catch(e){this.error.set(String(e));}finally{this.saving.set(false);}}
 money(paise:number){return new Intl.NumberFormat('en-IN',{style:'currency',currency:'INR'}).format(paise/100);}
}