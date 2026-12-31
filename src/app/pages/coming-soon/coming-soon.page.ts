import { Component, inject } from '@angular/core';
import { ActivatedRoute } from '@angular/router';

@Component({
  standalone: true,
  selector: 'pw-coming-soon-page',
  template: `
    <div class="page-heading"><div><div class="eyebrow">PARKWISE WORKSPACE</div><h1>{{ title }}</h1><p>{{ detail }}</p></div></div>
    <section class="placeholder-panel">
      <div class="placeholder-icon">⌁</div>
      <h2>Not connected yet</h2>
      <p>This screen is intentionally not simulating backend data or operations. It will be enabled when the corresponding Rust command adapter and tests are in place.</p>
    </section>
  `,
  styles: [`
    .page-heading{margin-bottom:24px}.eyebrow{font-size:10px;letter-spacing:1.3px;font-weight:800;color:var(--accent);margin-bottom:9px}h1{font-size:27px;margin:0;color:var(--ink)}.page-heading p{font-size:13px;color:var(--muted);margin:8px 0}.placeholder-panel{min-height:300px;background:#fff;border:1px solid var(--line);border-radius:11px;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;padding:30px}.placeholder-icon{height:48px;width:48px;border-radius:14px;background:#eef3fa;color:#59769d;display:grid;place-items:center;font-size:25px}h2{font-size:14px;color:#35445a;margin:17px 0 6px}.placeholder-panel p{max-width:430px;color:#8995a6;font-size:11px;line-height:1.7;margin:0}
  `]
})
export class ComingSoonPage {
  private readonly route = inject(ActivatedRoute);
  readonly title = this.route.snapshot.data['title'] as string;
  readonly detail = this.route.snapshot.data['detail'] as string;
}