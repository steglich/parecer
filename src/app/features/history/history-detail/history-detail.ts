import { Component, inject, input, OnInit, signal } from '@angular/core';
import { RouterLink } from '@angular/router';
import { Backend } from '../../../core/backend';
import { formatDateTime } from '../../../core/format';
import { AppError, ResearchResult } from '../../../core/models';
import { ResultView } from '../../../shared/result-view/result-view';

@Component({
  imports: [RouterLink, ResultView],
  selector: 'app-history-detail',
  styleUrl: './history-detail.scss',
  templateUrl: './history-detail.html',
})
export class HistoryDetail implements OnInit {
  /** Parâmetro `:id` da rota. */
  readonly id = input.required<string>();

  private readonly backend = inject(Backend);
  protected readonly result = signal<ResearchResult | null>(null);
  protected readonly error = signal('');
  protected readonly formatDateTime = formatDateTime;

  async ngOnInit(): Promise<void> {
    try {
      this.result.set(await this.backend.getHistoryItem(Number(this.id())));
    } catch (e) {
      this.error.set((e as AppError)?.message ?? String(e));
    }
  }
}
