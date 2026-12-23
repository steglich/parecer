import { inject, Injectable, signal } from '@angular/core';
import { Backend } from './backend';
import { HistoryStore } from './history-store';
import { AppError, AssetInfo, Dataset, ResearchResult, SearchKind, Stage } from './models';

export interface Request {
  text: string;
  pdfPaths: string[];
  forceRefresh: boolean;
}

/** Uma pergunta da conversa e a sua resposta (design D71). */
export interface Turn {
  request: Request;
  understood: { asset: AssetInfo; searches: SearchKind[] } | null;
  dataset: Dataset | null;
  analysisText: string;
  result: ResearchResult | null;
  error: AppError | null;
}

/** Turno de uma resposta gravada. */
export function savedTurn(result: ResearchResult): Turn {
  return {
    request: { text: result.question, pdfPaths: [], forceRefresh: false },
    understood: null,
    dataset: result.dataset,
    analysisText: result.analysisText,
    result,
    error: null,
  };
}

/** Estado da conversa e do formulário. Vive fora das telas para sobreviver à troca de rota. */
@Injectable({ providedIn: 'root' })
export class ResearchStore {
  private readonly backend = inject(Backend);
  private readonly history = inject(HistoryStore);

  readonly stage = signal<Stage | null>(null);
  readonly running = signal(false);
  /** A consulta em andamento é o último item. */
  readonly turns = signal<Turn[]>([]);
  readonly conversationId = signal<number | null>(null);

  // Formulário: esvazia quando as fontes chegam.
  readonly text = signal('');
  readonly pdfPaths = signal<string[]>([]);
  readonly forceRefresh = signal(false);

  // Da consulta que terminou sem fontes e saiu da lista; valem até o próximo envio.
  readonly failed = signal<Request | null>(null);
  readonly error = signal<AppError | null>(null);
  /** Códigos entre os quais o usuário precisa escolher. */
  readonly options = signal<string[]>([]);

  /** `ticker` só quando o usuário escolheu uma das opções. */
  async search(text: string, pdfPaths: string[], forceRefresh: boolean, ticker: string | null = null): Promise<void> {
    const request = { text, pdfPaths, forceRefresh };
    // Sem a primeira resposta gravada não há o que continuar.
    if (this.conversationId() === null) this.turns.set([]);
    this.turns.update((list) => [
      ...list,
      { request, understood: null, dataset: null, analysisText: '', result: null, error: null },
    ]);
    this.failed.set(null);
    this.error.set(null);
    this.options.set([]);
    this.stage.set(null);
    this.running.set(true);
    try {
      const result = await this.backend.researchAsset(
        text,
        ticker,
        pdfPaths,
        forceRefresh,
        this.conversationId(),
        (e) => {
          switch (e.type) {
            case 'stage':
              this.stage.set(e.stage);
              break;
            case 'understood':
              this.patch({ understood: { asset: e.asset, searches: e.searches } });
              break;
            case 'options':
              this.options.set(e.tickers);
              break;
            case 'data':
              this.receive(e.dataset);
              break;
            case 'delta':
              this.patch({ analysisText: this.turns().at(-1)!.analysisText + e.text });
              break;
          }
        },
      );
      this.receive(result.dataset);
      this.patch({ result, analysisText: result.analysisText });
      this.conversationId.set(result.conversationId);
    } catch (e) {
      const err = e as Partial<AppError>;
      const error =
        err?.code === 'cancelled' ? null : { code: err?.code ?? 'unknown', message: err?.message ?? String(e) };
      if (this.turns().at(-1)!.dataset) {
        this.patch({ error });
      } else {
        this.turns.update((list) => list.slice(0, -1));
        this.text.set(text);
        this.pdfPaths.set(pdfPaths);
        this.forceRefresh.set(forceRefresh);
        this.failed.set(request);
        this.error.set(error);
      }
    } finally {
      this.running.set(false);
      this.stage.set(null);
      void this.history.reload();
    }
  }

  cancel(): Promise<void> {
    return this.backend.cancelResearch();
  }

  /** Conversa vazia, sem apagar nada do histórico. */
  reset(): void {
    this.turns.set([]);
    this.conversationId.set(null);
    this.failed.set(null);
    this.error.set(null);
    this.options.set([]);
    this.clearForm();
  }

  /** Retoma uma conversa gravada. */
  load(results: ResearchResult[]): void {
    this.reset();
    this.turns.set(results.map(savedTurn));
    this.conversationId.set(results.at(-1)?.conversationId ?? null);
  }

  private clearForm(): void {
    this.text.set('');
    this.pdfPaths.set([]);
    this.forceRefresh.set(false);
  }

  private receive(dataset: Dataset): void {
    if (!this.turns().at(-1)!.dataset) this.clearForm();
    this.patch({ dataset });
  }

  private patch(changes: Partial<Turn>): void {
    this.turns.update((list) => [...list.slice(0, -1), { ...list.at(-1)!, ...changes }]);
  }
}
