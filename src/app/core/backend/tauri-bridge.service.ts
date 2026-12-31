import { Injectable } from '@angular/core';
import { invoke } from '@tauri-apps/api/core';

/**
 * The single frontend boundary for Rust IPC.
 *
 * Feature services should call this class rather than importing invoke directly.
 * Command names and DTOs are added alongside their Rust command implementations,
 * preventing the UI from depending on repository or SQLite details.
 */
@Injectable({ providedIn: 'root' })
export class TauriBridge {
  invoke<TResponse>(command: string, args?: Record<string, unknown>): Promise<TResponse> {
    return invoke<TResponse>(command, args);
  }
}