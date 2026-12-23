import { afterNextRender, Component, computed, ElementRef, inject, Injector, viewChild } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { open } from '@tauri-apps/plugin-dialog';
import { fileName } from '../../core/format';
import { Stage } from '../../core/models';
import { ResearchStore } from '../../core/research-store';
import { ReferencesPanel } from '../../shared/references-panel/references-panel';
import { ConversationView, referencesSelection } from '../../shared/conversation-view/conversation-view';

const MAX_PDFS = 5;

const STAGE_LABELS: Record<Stage, string> = {
  interpreting: 'Entendendo o pedido…',
  cache: 'Consultando o cache…',
  collecting: 'Pesquisando na web…',
  reading_pdfs: 'Lendo PDFs…',
  analyzing: 'Gerando análise…',
};

@Component({
  imports: [ConversationView, FormsModule, ReferencesPanel],
  selector: 'app-research',
  styleUrl: './research.scss',
  templateUrl: './research.html',
})
export class Research {
  protected readonly store = inject(ResearchStore);

  protected readonly selection = referencesSelection(this.store.turns);
  private readonly injector = inject(Injector);

  protected readonly maxPdfs = MAX_PDFS;
  protected readonly fileName = fileName;
  protected readonly placeholder = computed(() => {
    const ticker = [...this.store.turns()].reverse().find((t) => t.dataset)?.dataset?.asset.ticker;
    return ticker ? `Continue perguntando sobre ${ticker}` : 'PETR4, ou: como estão os dividendos do MXRF11?';
  });
  protected readonly stageLabel = computed(() => {
    const s = this.store.stage();
    return s ? STAGE_LABELS[s] : '';
  });

  private readonly textInput = viewChild<ElementRef<HTMLTextAreaElement>>('textInput');
  private readonly body = viewChild<ElementRef<HTMLElement>>('corpo');

  constructor() {
    afterNextRender(() => this.textInput()?.nativeElement.focus());
  }

  protected async attach(): Promise<void> {
    const picked = await open({ multiple: true, filters: [{ name: 'PDF', extensions: ['pdf'] }] });
    const list = picked == null ? [] : Array.isArray(picked) ? picked : [picked];
    this.store.pdfPaths.update((current) => {
      const next = [...current];
      for (const p of list) {
        if (!next.includes(p)) next.push(p);
      }
      return next.slice(0, MAX_PDFS);
    });
  }

  protected remove(path: string): void {
    this.store.pdfPaths.update((list) => list.filter((p) => p !== path));
  }

  /** Enter envia e Shift+Enter quebra a linha (o filtro `keydown.enter` ignora teclas modificadoras). */
  protected onEnter(event: Event): void {
    if ((event as KeyboardEvent).isComposing) return;
    event.preventDefault();
    void this.submit();
  }

  protected async submit(): Promise<void> {
    const text = this.store.text();
    if (!text.trim()) return;
    await this.run(text, this.store.pdfPaths(), this.store.forceRefresh());
  }

  /** Refaz o pedido guardado, não o que está no formulário (design D64). */
  protected async choose(ticker: string): Promise<void> {
    const p = this.store.failed();
    if (p) await this.run(p.text, p.pdfPaths, p.forceRefresh, ticker);
  }

  private async run(text: string, pdfPaths: string[], forceRefresh: boolean, ticker?: string): Promise<void> {
    if (this.store.running()) return;
    const done = this.store.search(text, pdfPaths, forceRefresh, ticker);
    // Uma vez por envio: o balão novo vai ao topo; o texto que chega depois não rola a tela.
    afterNextRender(() => this.scrollToLastTurn(), { injector: this.injector });
    await done;
  }

  private scrollToLastTurn(): void {
    const body = this.body()?.nativeElement;
    const turns = body?.querySelectorAll<HTMLElement>('.turno');
    if (body && turns?.length) body.scrollTop = turns[turns.length - 1].offsetTop - turns[0].offsetTop;
  }

  protected newResearch(): void {
    this.store.reset();
    this.textInput()?.nativeElement.focus();
  }

  protected cancel(): void {
    void this.store.cancel();
  }
}
