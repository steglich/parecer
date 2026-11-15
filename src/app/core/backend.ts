import { Injectable } from '@angular/core';
import { invoke } from '@tauri-apps/api/core';

/** Único ponto da interface que conversa com o núcleo via IPC. */
@Injectable({ providedIn: 'root' })
export class Backend {
  ping(message: string): Promise<string> {
    return invoke<string>('ping', { message });
  }
}
