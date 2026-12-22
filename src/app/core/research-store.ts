import { inject, Injectable, signal } from '@angular/core';
import { Backend } from './backend';
import { HistoryStore } from './history-store';
import { AppError, AssetType, Dataset, ResearchResult, Stage } from './models';

/** Estado da consulta em andamento. Vive fora das telas para sobreviver à troca de rota. */
@Injectable({ providedIn: 'root' })
export class ResearchStore {
  private readonly backend = inject(Backend);
  private readonly history = inject(HistoryStore);

  readonly stage = signal<Stage | null>(null);
  readonly running = signal(false);
  /** Pedido enviado, exibido com o resultado (design D54). */
  readonly request = signal<{ ticker: string; question: string } | null>(null);
  readonly dataset = signal<Dataset | null>(null);
  readonly analysisText = signal('');
  readonly result = signal<ResearchResult | null>(null);
  readonly error = signal<AppError | null>(null);

  async search(
    ticker: string,
    assetType: AssetType | null,
    question: string,
    pdfPaths: string[],
    forceRefresh: boolean,
  ): Promise<void> {
    this.request.set({ ticker: ticker.trim().toUpperCase(), question });
    this.stage.set(null);
    this.dataset.set(null);
    this.analysisText.set('');
    this.result.set(null);
    this.error.set(null);
    this.running.set(true);
    try {
      const result = await this.backend.researchAsset(ticker, assetType, question, pdfPaths, forceRefresh, (e) => {
        switch (e.type) {
          case 'stage':
            this.stage.set(e.stage);
            break;
          case 'data':
            this.dataset.set(e.dataset);
            break;
          case 'delta':
            this.analysisText.update((t) => t + e.text);
            break;
        }
      });
      this.result.set(result);
      this.dataset.set(result.dataset);
      this.analysisText.set(result.analysisText);
    } catch (e) {
      const err = e as Partial<AppError>;
      if (err?.code !== 'cancelled') {
        this.error.set({ code: err?.code ?? 'unknown', message: err?.message ?? String(e) });
      } else if (!this.dataset()) {
        this.request.set(null);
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
}
