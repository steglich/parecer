import { afterNextRender, Component, computed, ElementRef, inject, signal, viewChild } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { open } from '@tauri-apps/plugin-dialog';
import { fileName, isAiUnavailable } from '../../core/format';
import { Stage } from '../../core/models';
import { ResearchStore } from '../../core/research-store';
import { ReferencesPanel } from '../../shared/references-panel/references-panel';
import { RequestBubble } from '../../shared/request-bubble/request-bubble';
import { ResultView } from '../../shared/result-view/result-view';

const MAX_PDFS = 5;

const STAGE_LABELS: Record<Stage, string> = {
  interpreting: 'Entendendo o pedido…',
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

  protected readonly text = signal('');
  protected readonly pdfPaths = signal<string[]>([]);
  protected readonly forceRefresh = signal(false);
  /** Anexos enviados na consulta que teve resultado ou foi cancelada: saem quando o texto mudar. */
  private sentPaths: string[] = [];

  protected readonly maxPdfs = MAX_PDFS;
  protected readonly fileName = fileName;
  protected readonly isAiUnavailable = isAiUnavailable;
  protected readonly stageLabel = computed(() => {
    const s = this.store.stage();
    return s ? STAGE_LABELS[s] : '';
  });

  private readonly textInput = viewChild<ElementRef<HTMLTextAreaElement>>('textInput');
  private readonly body = viewChild<ElementRef<HTMLElement>>('corpo');

  constructor() {
    afterNextRender(() => this.textInput()?.nativeElement.focus());
  }

  protected setText(value: string): void {
    this.text.set(value);
    if (this.sentPaths.length && !this.store.running()) {
      const sent = this.sentPaths;
      this.pdfPaths.update((list) => list.filter((p) => !sent.includes(p)));
      this.sentPaths = [];
    }
  }

  protected async attach(): Promise<void> {
    const picked = await open({ multiple: true, filters: [{ name: 'PDF', extensions: ['pdf'] }] });
    const list = picked == null ? [] : Array.isArray(picked) ? picked : [picked];
    // Escolhido de novo, o arquivo é da próxima consulta.
    this.sentPaths = this.sentPaths.filter((p) => !list.includes(p));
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

  /** Enter envia e Shift+Enter quebra a linha (o filtro `keydown.enter` ignora teclas modificadoras). */
  protected onEnter(event: Event): void {
    if ((event as KeyboardEvent).isComposing) return;
    event.preventDefault();
    void this.submit();
  }

  protected async submit(): Promise<void> {
    if (!this.text().trim()) return;
    await this.run(this.text(), this.pdfPaths(), this.forceRefresh());
  }

  /** Refaz o pedido guardado, não o que está no formulário (design D64). */
  protected async choose(ticker: string): Promise<void> {
    const p = this.store.request();
    if (p) await this.run(p.text, p.pdfPaths, p.forceRefresh, ticker);
  }

  private async run(text: string, pdfPaths: string[], forceRefresh: boolean, ticker?: string): Promise<void> {
    if (this.store.running()) return;
    this.sentPaths = [];
    const body = this.body()?.nativeElement;
    if (body) body.scrollTop = 0;
    await this.store.search(text, pdfPaths, forceRefresh, ticker);
    this.sentPaths = this.store.error() ? [] : pdfPaths;
  }

  protected cancel(): void {
    void this.store.cancel();
  }
}
