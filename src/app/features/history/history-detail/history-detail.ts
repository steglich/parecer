import { Component, computed, effect, ElementRef, inject, input, signal, untracked, viewChild } from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { Backend } from '../../../core/backend';
import { AppError, ResearchResult } from '../../../core/models';
import { ResearchStore, savedTurn } from '../../../core/research-store';
import { ConversationView, referencesSelection } from '../../../shared/conversation-view/conversation-view';
import { ReferencesPanel } from '../../../shared/references-panel/references-panel';

@Component({
  imports: [ConversationView, ReferencesPanel, RouterLink],
  selector: 'app-history-detail',
  styleUrl: './history-detail.scss',
  templateUrl: './history-detail.html',
})
export class HistoryDetail {
  /** Parâmetro `:id` da rota. */
  readonly id = input.required<string>();

  private readonly backend = inject(Backend);
  private readonly router = inject(Router);
  protected readonly store = inject(ResearchStore);
  private readonly results = signal<ResearchResult[]>([]);
  protected readonly turns = computed(() => this.results().map(savedTurn));
  protected readonly selection = referencesSelection(this.turns);
  protected readonly error = signal('');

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
    this.results.set([]);
    this.selection.picked.set(null);
    this.error.set('');
    const body = this.body()?.nativeElement;
    if (body) body.scrollTop = 0;
    try {
      const results = await this.backend.getConversation(id);
      if (!stale()) this.results.set(results);
    } catch (e) {
      if (!stale()) this.error.set((e as AppError)?.message ?? String(e));
    }
  }

  protected resume(): void {
    this.store.load(this.results());
    void this.router.navigate(['/']);
  }
}
