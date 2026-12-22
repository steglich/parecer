import { Component, inject, OnInit } from '@angular/core';
import { RouterLink } from '@angular/router';
import { formatDateTime, typeLabel } from '../../core/format';
import { HistoryStore } from '../../core/history-store';
import { AiStatus } from '../../core/models';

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
  private readonly store = inject(HistoryStore);

  protected readonly items = this.store.items;
  protected readonly error = this.store.error;

  protected readonly formatDateTime = formatDateTime;
  protected readonly typeLabel = typeLabel;
  protected readonly statusLabels = AI_STATUS_LABELS;

  ngOnInit(): void {
    void this.store.reload();
  }

  protected short(text: string): string {
    return text.length > 80 ? text.slice(0, 80) + '…' : text;
  }
}
