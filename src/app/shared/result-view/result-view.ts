import { Component, computed, input } from '@angular/core';
import { formatDateTime, isAiUnavailable, typeLabel } from '../../core/format';
import { AiStatus, AppError, Dataset } from '../../core/models';
import { Disclaimer } from '../disclaimer/disclaimer';
import { GapsList } from '../gaps-list/gaps-list';
import { MarkdownView } from '../markdown-view/markdown-view';

/** Resultado de uma consulta: usado na Pesquisa e no detalhe do Histórico. */
@Component({
  imports: [Disclaimer, GapsList, MarkdownView],
  selector: 'app-result-view',
  styleUrl: './result-view.scss',
  templateUrl: './result-view.html',
})
export class ResultView {
  readonly dataset = input.required<Dataset>();
  readonly analysisText = input('');
  /** null enquanto a análise ainda está chegando. */
  readonly aiStatus = input<AiStatus | null>(null);
  readonly aiError = input<AppError | null>(null);

  protected readonly formatDateTime = formatDateTime;
  protected readonly typeLabel = typeLabel;

  protected readonly aiUnavailable = computed(() => isAiUnavailable(this.aiStatus()));

  protected readonly statusLabel = computed(() => {
    switch (this.aiStatus()) {
      case 'partial':
        return 'Análise incompleta';
      case 'cancelled':
        return 'Análise cancelada';
      default:
        return null;
    }
  });
}
