import { afterNextRender, Component, computed, ElementRef, inject, signal, viewChild } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { open } from '@tauri-apps/plugin-dialog';
import { fileName, isAiUnavailable } from '../../core/format';
import { AssetType, Stage } from '../../core/models';
import { ResearchStore } from '../../core/research-store';
import { ReferencesPanel } from '../../shared/references-panel/references-panel';
import { RequestBubble } from '../../shared/request-bubble/request-bubble';
import { ResultView } from '../../shared/result-view/result-view';

const MAX_PDFS = 5;

const STAGE_LABELS: Record<Stage, string> = {
  cache: 'Consultando o cache…',
  collecting: 'Pesquisando na web…',
  reading_pdfs: 'Lendo PDFs…',
  analyzing: 'Gerando análise…',
};

@Component({
  imports: [FormsModule, ReferencesPanel, RequestBubble, ResultView],
  selector: 'app-research',
  styleUrl: './research.scss',
  templateUrl: './research.html',
})
export class Research {
  protected readonly store = inject(ResearchStore);

  protected readonly ticker = signal('');
  protected readonly assetType = signal<AssetType | null>(null);
  protected readonly question = signal('');
  protected readonly pdfPaths = signal<string[]>([]);
  protected readonly forceRefresh = signal(false);
  private lastTicker: string | null = null;

  protected readonly maxPdfs = MAX_PDFS;
  protected readonly fileName = fileName;
  protected readonly isAiUnavailable = isAiUnavailable;
  protected readonly types: { value: AssetType | null; label: string }[] = [
    { value: null, label: 'Automático' },
    { value: 'acao', label: 'Ação' },
    { value: 'fii', label: 'FII' },
    { value: 'etf', label: 'ETF' },
    { value: 'bdr', label: 'BDR' },
  ];

  protected readonly stageLabel = computed(() => {
    const s = this.store.stage();
    return s ? STAGE_LABELS[s] : '';
  });

  private readonly tickerInput = viewChild<ElementRef<HTMLInputElement>>('tickerInput');
  private readonly body = viewChild<ElementRef<HTMLElement>>('corpo');

  constructor() {
    afterNextRender(() => this.tickerInput()?.nativeElement.focus());
  }

  protected setTicker(value: string): void {
    this.ticker.set(value);
    if (!this.store.running() && this.lastTicker !== null && value.trim().toUpperCase() !== this.lastTicker) {
      this.pdfPaths.set([]);
      this.lastTicker = null;
    }
  }

  protected async attach(): Promise<void> {
    const picked = await open({ multiple: true, filters: [{ name: 'PDF', extensions: ['pdf'] }] });
    const list = picked == null ? [] : Array.isArray(picked) ? picked : [picked];
    this.pdfPaths.update((current) => {
      const next = [...current];
      for (const p of list) {
        if (!next.includes(p)) next.push(p);
      }
      return next.slice(0, MAX_PDFS);
    });
  }

  protected remove(path: string): void {
    this.pdfPaths.update((list) => list.filter((p) => p !== path));
  }

  protected async submit(): Promise<void> {
    if (this.store.running() || !this.ticker().trim()) return;
    this.lastTicker = this.ticker().trim().toUpperCase();
    const body = this.body()?.nativeElement;
    if (body) body.scrollTop = 0;
    await this.store.search(this.ticker(), this.assetType(), this.question(), this.pdfPaths(), this.forceRefresh());
  }

  protected cancel(): void {
    void this.store.cancel();
  }
}
