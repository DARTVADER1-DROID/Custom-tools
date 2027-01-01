import { Component, OnInit, inject, signal } from '@angular/core';
import { RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';
import { LoginPage } from './pages/auth/login.page';
import { Operator, ParkWiseApi } from './core/backend/parkwise-api.service';

@Component({
  selector: 'pw-root', standalone: true, imports: [RouterOutlet, RouterLink, RouterLinkActive, LoginPage],
  templateUrl: './app.component.html', styleUrl: './app.component.css'
})
export class AppComponent implements OnInit {
  private readonly api = inject(ParkWiseApi);
  readonly sidebarCollapsed = signal(false);
  readonly operator = signal<Operator | null>(null);
  readonly checkingSession = signal(true);
  readonly sessionError = signal('');
  // Restore the in-memory operator session before exposing protected workspace routes.
  ngOnInit(): void {
    void this.restoreSession();
  }
  async restoreSession(): Promise<void> {
    try { this.operator.set(await this.api.currentOperator()); }
    catch (error) { this.sessionError.set(String(error)); }
    finally { this.checkingSession.set(false); }
  }
  onAuthenticated(operator: Operator): void { this.operator.set(operator); this.sessionError.set(''); }
  toggleSidebar(): void { this.sidebarCollapsed.update(value => !value); }
  async logout(): Promise<void> {
    try { await this.api.logout(); this.operator.set(null); }
    catch (error) { this.sessionError.set(String(error)); }
  }
}