import { Injectable, signal } from '@angular/core';

const KEY = 'parecer.referencias';

function read(): boolean {
  try {
    return localStorage.getItem(KEY) !== 'escondido';
  } catch {
    return true;
  }
}

/** Escolha de mostrar o painel de referências, guardada só neste computador (design D50). */
@Injectable({ providedIn: 'root' })
export class PanelPreference {
  private readonly state = signal(read());
  readonly open = this.state.asReadonly();

  setOpen(open: boolean): void {
    this.state.set(open);
    try {
      localStorage.setItem(KEY, open ? 'aberto' : 'escondido');
    } catch {
      // Sem armazenamento, a escolha dura até fechar o aplicativo.
    }
  }
}
