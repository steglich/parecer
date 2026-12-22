import { inject, Injectable, signal } from '@angular/core';
import { Backend } from './backend';
import { AppError, HistoryItem } from './models';

/** Histórico gravado, compartilhado entre o menu e a tela de Histórico. */
@Injectable({ providedIn: 'root' })
export class HistoryStore {
  private readonly backend = inject(Backend);
  private lastRequest = 0;

  readonly items = signal<HistoryItem[] | null>(null);
  readonly error = signal('');

  async reload(): Promise<void> {
    const request = ++this.lastRequest;
    try {
      const items = await this.backend.listHistory(100);
      if (request !== this.lastRequest) return;
      this.items.set(items);
      this.error.set('');
    } catch (e) {
      if (request !== this.lastRequest) return;
      this.items.set(null);
      this.error.set((e as AppError)?.message ?? String(e));
    }
  }
}
