import { Component, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { CheckoutQuote, ParkWiseApi, PaymentReceipt } from '../../core/backend/parkwise-api.service';

@Component({
 standalone:true, selector:'pw-checkout-page', imports:[FormsModule],
 template:`
 <div class="page-heading"><div><div class="eyebrow">VEHICLE EXIT</div><h1>Checkout & payment</h1><p>Prepare the final parking charge, then record the operator-verified payment.</p></div></div>
 <section class="panel search-panel"><div class="panel-title"><h2>Find parked vehicle</h2><p>Enter the registration number printed on the parking ticket.</p></div>
 <form class="search-form" (ngSubmit)="prepare()"><label>Vehicle registration number<input name="registration" [(ngModel)]="registration" placeholder="e.g. TN 10 AA 1234" autocomplete="off" required maxlength="20"></label><button class="primary" type="submit" [disabled]="busy()||!registration.trim()">{{busy()?'Preparing…':'Prepare checkout'}}</button></form>
 @if(error()){<div class="error">{{error()}}</div>}
 </section>
 @if(quote();as q){<section class="panel quote-panel"><div class="panel-heading"><div><div class="eyebrow">CHECKOUT SUMMARY</div><h2>{{q.registration_number}}</h2><p>Ticket {{q.ticket_number}}</p></div><span class="status">Awaiting payment</span></div>
 <div class="details-grid"><div><small>Parking location</small><strong>{{q.floor_name}} · {{q.slot_number}}</strong></div><div><small>Parking duration</small><strong>{{duration(q.duration_seconds)}}</strong></div><div><small>Grace period</small><strong>{{q.grace_period_minutes}} minutes</strong></div><div><small>Billable time</small><strong>{{q.billable_hours}} hour(s)</strong></div><div><small>Hourly rate</small><strong>{{money(q.hourly_rate_paise)}} / hour</strong></div><div class="total"><small>Amount due</small><strong>{{money(q.amount_paise)}}</strong></div></div>
 <div class="payment-box"><h3>Payment confirmation</h3><p>Verify the UPI transfer in your payment app before confirming it here. ParkWise does not independently verify bank transactions.</p>
 @if(q.amount_paise===0){<div class="zero-note">No payment is required because the parking duration is within the configured grace period.</div>}
 @else{<label>UPI transaction reference<input [(ngModel)]="transactionReference" name="reference" maxlength="100" placeholder="Enter verified UPI reference"></label>}
 <button class="primary" (click)="confirm()" [disabled]="busy()||(q.amount_paise>0&&!transactionReference.trim())">{{busy()?'Recording…':q.amount_paise===0?'Complete checkout':'Confirm verified payment'}}</button>
 </div>
 </section>}
 @if(receipt();as r){<section class="panel receipt"><div class="receipt-mark">✓</div><h2>Payment recorded</h2><p>{{r.registration_number}} · Ticket {{r.ticket_number}}</p><strong>{{money(r.amount_paise)}}</strong><small>Payment record #{{r.payment_id}}</small><button class="secondary" (click)="newCheckout()">Start another checkout</button></section>}
 `,
 styles:[`.search-panel{max-width:760px}.search-form{display:flex;align-items:flex-end;gap:12px}.search-form label,.payment-box label{display:grid;gap:7px;flex:1;font-size:10px;font-weight:700;color:#617086}.search-form input,.payment-box input{height:40px;border:1px solid var(--line);border-radius:7px;padding:0 11px;color:var(--ink);min-width:0}.quote-panel{margin-top:18px;max-width:900px}.panel-heading{display:flex;align-items:center;justify-content:space-between;gap:12px}.panel-heading h2{font-size:20px;margin:0}.panel-heading p{font-size:10px;color:var(--muted);margin:5px 0}.details-grid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:13px;margin:20px 0}.details-grid>div{padding:13px;background:#f7f9fc;border-radius:8px;display:grid;gap:7px;min-width:0}.details-grid small{font-size:9px;color:#8a96a6}.details-grid strong{font-size:12px;color:#3b4b61;overflow-wrap:anywhere}.details-grid .total{background:#edf4fc}.details-grid .total strong{font-size:20px;color:#315f98}.payment-box{border-top:1px solid var(--line);padding-top:17px;display:grid;gap:12px}.payment-box h3{font-size:13px;margin:0}.payment-box p{font-size:10px;line-height:1.6;color:#8793a4;margin:0}.payment-box label{max-width:430px}.zero-note{padding:12px;border-radius:7px;background:#edf7f1;color:#277c5a;font-size:11px}.status{background:#fff3e8;color:#a96b2f;border-radius:20px;padding:6px 9px;font-size:9px}.receipt{max-width:500px;margin:18px auto;text-align:center;display:grid;justify-items:center;gap:10px}.receipt-mark{height:42px;width:42px;border-radius:50%;display:grid;place-items:center;background:#e7f5ee;color:#21835e;font-size:22px}.receipt h2{font-size:18px;margin:0}.receipt p,.receipt small{font-size:10px;color:#8a96a6;margin:0}.receipt>strong{font-size:25px;color:#2d6d54}.receipt button{margin-top:8px}@media(max-width:600px){.search-form{align-items:stretch;flex-direction:column}.details-grid{grid-template-columns:repeat(2,minmax(0,1fr))}.panel-heading{align-items:flex-start;flex-direction:column}}`]
})
export class CheckoutPage {
 private readonly api=inject(ParkWiseApi);
 registration='';transactionReference='';
 readonly quote=signal<CheckoutQuote|null>(null);readonly receipt=signal<PaymentReceipt|null>(null);
 readonly busy=signal(false);readonly error=signal('');
 async prepare(){this.busy.set(true);this.error.set('');this.receipt.set(null);this.quote.set(null);try{this.quote.set(await this.api.prepareCheckout(this.registration));}catch(e){this.error.set(String(e));}finally{this.busy.set(false);}}
 async confirm(){const q=this.quote();if(!q)return;this.busy.set(true);this.error.set('');try{const receipt=await this.api.confirmPayment(q.session_id,q.amount_paise,q.amount_paise===0?'NO_PAYMENT_REQUIRED':'UPI',this.transactionReference.trim()||undefined);this.receipt.set(receipt);this.quote.set(null);}catch(e){this.error.set(String(e));}finally{this.busy.set(false);}}
 newCheckout(){this.registration='';this.transactionReference='';this.receipt.set(null);this.error.set('');}
 money(paise:number){return new Intl.NumberFormat('en-IN',{style:'currency',currency:'INR'}).format(paise/100);}
 duration(seconds:number){const h=Math.floor(seconds/3600),m=Math.floor((seconds%3600)/60);return h?(`${h}h ${m}m`):(`${m}m`);}
}