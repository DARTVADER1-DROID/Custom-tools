import { Component, EventEmitter, Output, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { ParkWiseApi, Operator } from '../../core/backend/parkwise-api.service';

@Component({
  standalone: true, selector: 'pw-login-page', imports: [FormsModule],
  template: `
    <main class="auth-shell"><section class="auth-card">
      <div class="auth-brand"><span class="brand-mark">P</span><div><strong>ParkWise</strong><small>Parking operations</small></div></div>
      <div class="eyebrow">OPERATOR ACCESS</div><h1>{{ registering() ? 'Create operator account' : 'Welcome back' }}</h1>
      <p class="muted">{{ registering() ? 'Set up an account for this local installation.' : 'Sign in to manage your parking facility.' }}</p>
      <form (ngSubmit)="submit()">
        <label>Username<input name="username" [(ngModel)]="username" autocomplete="username" required minlength="3" maxlength="30"></label>
        <label>Password<input name="password" [(ngModel)]="password" type="password" [autocomplete]="registering() ? 'new-password' : 'current-password'" required minlength="1" maxlength="128"></label>
        @if (registering()) { <small class="hint">Use at least 12 characters for a new password.</small> }
        @if (error()) { <div class="error" role="alert">{{ error() }}</div> }
        <button class="primary full" type="submit" [disabled]="busy()">{{ busy() ? 'Please wait…' : (registering() ? 'Create account' : 'Sign in') }}</button>
      </form>
      <button class="text-button" type="button" (click)="toggleMode()">{{ registering() ? 'Already have an account? Sign in' : 'First time here? Create an operator account' }}</button>
      <div class="local-note">Your operational data is stored locally on this device.</div>
    </section></main>`,
  styles: [`
    .auth-shell{min-height:100vh;display:grid;place-items:center;padding:24px;background:radial-gradient(circle at 15% 10%,#e7eef8,transparent 38%),var(--page)}
    .auth-card{width:min(100%,420px);background:#fff;border:1px solid var(--line);border-radius:16px;padding:34px;box-shadow:0 16px 50px #1d355015}
    .auth-brand{display:flex;align-items:center;gap:11px;margin-bottom:36px}.auth-brand>div{display:grid;gap:2px}.auth-brand strong{font-size:17px;color:var(--ink)}.auth-brand small{font-size:11px;color:var(--muted)}
    .brand-mark{width:38px;height:38px;border-radius:11px;background:var(--accent);color:white;display:grid;place-items:center;font-weight:800;font-size:21px}
    .eyebrow{font-size:10px;letter-spacing:1.2px;color:var(--accent);font-weight:800}h1{font-size:25px;margin:9px 0 7px;color:var(--ink)}.muted{font-size:12px;color:var(--muted);margin:0 0 23px}
    form{display:grid;gap:15px}label{display:grid;gap:7px;font-size:11px;font-weight:700;color:#4b5a70}input{width:100%;height:42px;border:1px solid var(--line);border-radius:8px;padding:0 12px;outline:none}input:focus{border-color:var(--accent);box-shadow:0 0 0 3px #4778b81c}.hint{font-size:10px;color:var(--muted);margin-top:-9px}.full{width:100%;margin-top:4px}
    .text-button{border:0;background:none;color:var(--accent);font-size:11px;font-weight:650;margin-top:18px;cursor:pointer;padding:4px 0}.local-note{border-top:1px solid var(--line);margin-top:23px;padding-top:15px;color:#94a0af;font-size:10px}.error{background:#fff0ee;color:#ad4238;padding:10px;border-radius:7px;font-size:11px}
  `]
})
export class LoginPage {
  @Output() authenticated = new EventEmitter<Operator>();
  private readonly api = inject(ParkWiseApi);
  readonly registering = signal(false); readonly busy = signal(false); readonly error = signal('');
  username = ''; password = '';
  toggleMode(): void { this.registering.update(v => !v); this.error.set(''); }
  async submit(): Promise<void> {
    this.error.set(''); this.busy.set(true);
    try {
      if (this.registering()) { await this.api.register(this.username, this.password); this.registering.set(false); this.password = ''; this.error.set('Account created. Sign in with your new credentials.'); }
      else { this.authenticated.emit(await this.api.login(this.username, this.password)); }
    } catch (e) { this.error.set(String(e)); } finally { this.busy.set(false); }
  }
}