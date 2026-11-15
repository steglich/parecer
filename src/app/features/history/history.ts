import { Component, inject, OnInit, signal } from '@angular/core';
import { RouterLink } from '@angular/router';
import { Backend } from '../../core/backend';
import { formatDateTime, typeLabel } from '../../core/format';
import { AiStatus, AppError, HistoryItem } from '../../core/models';

export const AI_STATUS_LABELS: Record<AiStatus, string> = {
  ok: 'Concluída',
  partial: 'Análise incompleta',
  failed: 'IA indisponível',
  cancelled: 'Análise cancelada',
  not_configured: 'IA não configurada',
};

@Component({
  imports: [RouterLink],
  selector: 'app-history',
  styleUrl: './history.scss',
  templateUrl: './history.html',
})
export class History implements OnInit {
  private readonly backend = inject(Backend);

  protected readonly items = signal<HistoryItem[] | null>(null);
  protected readonly error = signal('');

  protected readonly formatDateTime = formatDateTime;
  protected readonly typeLabel = typeLabel;
  protected readonly statusLabels = AI_STATUS_LABELS;

  async ngOnInit(): Promise<void> {
    try {
      this.items.set(await this.backend.listHistory(100));
    } catch (e) {
      this.error.set((e as AppError)?.message ?? String(e));
    }
  }

  protected short(text: string): string {
    return text.length > 80 ? text.slice(0, 80) + '…' : text;
  }
}
