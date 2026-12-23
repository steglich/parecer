import { Component, computed, inject, input, linkedSignal } from '@angular/core';
import { SourceDoc } from '../../core/models';
import { PanelPreference } from '../../core/panel-preference';
import { SourcesList } from '../sources-list/sources-list';

/** Fontes do resultado, ao lado da análise: usado na Pesquisa e no detalhe do Histórico. */
@Component({
  imports: [SourcesList],
  selector: 'app-references-panel',
  styleUrl: './references-panel.scss',
  templateUrl: './references-panel.html',
})
export class ReferencesPanel {
  readonly sources = input<SourceDoc[]>([]);
  /** Abre o painel mesmo escondido, sem mudar a preferência. */
  readonly forceOpen = input(false);
  /** Objeto novo a cada "Ver referências": abre como `forceOpen`, mesmo depois de fechado. */
  readonly request = input<object | null>(null);
  /** De qual pergunta são as fontes. */
  readonly label = input('');

  private readonly preference = inject(PanelPreference);
  private readonly dismissed = linkedSignal({
    source: () => [this.sources(), this.forceOpen(), this.request()],
    computation: () => false,
  });

  private readonly forced = computed(() => this.forceOpen() || !!this.request());
  protected readonly visible = computed(() => this.preference.open() || (this.forced() && !this.dismissed()));

  protected toggle(): void {
    if (!this.visible()) {
      this.preference.setOpen(true);
      return;
    }
    if (this.forced()) this.dismissed.set(true);
    if (this.preference.open()) this.preference.setOpen(false);
  }
}
