import { Component, effect, ElementRef, inject, input, signal, untracked, viewChild } from '@angular/core';
import { RouterLink } from '@angular/router';
import { Backend } from '../../../core/backend';
import { formatDateTime, isAiUnavailable } from '../../../core/format';
import { AppError, ResearchResult } from '../../../core/models';
import { ReferencesPanel } from '../../../shared/references-panel/references-panel';
import { RequestBubble } from '../../../shared/request-bubble/request-bubble';
import { ResultView } from '../../../shared/result-view/result-view';

@Component({
  imports: [ReferencesPanel, RequestBubble, RouterLink, ResultView],
  selector: 'app-history-detail',
  styleUrl: './history-detail.scss',
  templateUrl: './history-detail.html',
})
export class HistoryDetail {
  /** Parâmetro `:id` da rota. */
  readonly id = input.required<string>();

  private readonly backend = inject(Backend);
  protected readonly result = signal<ResearchResult | null>(null);
  protected readonly error = signal('');
  protected readonly formatDateTime = formatDateTime;
  protected readonly isAiUnavailable = isAiUnavailable;

  private readonly body = viewChild<ElementRef<HTMLElement>>('corpo');

  constructor() {
    // O Angular reaproveita o componente quando só o `:id` muda (design D47).
    effect((onCleanup) => {
      const id = Number(this.id());
      let stale = false;
      onCleanup(() => (stale = true));
      untracked(() => void this.load(id, () => stale));
    });
  }

  private async load(id: number, stale: () => boolean): Promise<void> {
    this.result.set(null);
    this.error.set('');
    const body = this.body()?.nativeElement;
    if (body) body.scrollTop = 0;
    try {
      const result = await this.backend.getHistoryItem(id);
      if (!stale()) this.result.set(result);
    } catch (e) {
      if (!stale()) this.error.set((e as AppError)?.message ?? String(e));
    }
  }
}
