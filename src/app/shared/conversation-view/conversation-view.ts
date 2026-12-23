import { Component, computed, input, linkedSignal, output, Signal } from '@angular/core';
import { isAiUnavailable } from '../../core/format';
import { Turn } from '../../core/research-store';
import { RequestBubble } from '../request-bubble/request-bubble';
import { ResultView } from '../result-view/result-view';

/**
 * Qual resposta o painel de referências mostra (design D72). Volta à mais recente quando chegam
 * as fontes de uma nova. Chamar no contexto de injeção do componente.
 */
export function referencesSelection(turns: Signal<Turn[]>) {
  // Só o último turno pode estar sem fontes, então os índices são os mesmos de `turns`.
  const answered = computed(() => turns().filter((t) => t.dataset));
  const count = computed(() => answered().length);
  /** Objeto novo a cada clique em "Ver referências", para reabrir o painel. */
  const picked = linkedSignal<number, { index: number } | null>({ source: count, computation: () => null });
  const index = computed(() => picked()?.index ?? count() - 1);
  const turn = computed(() => answered()[index()]);
  return {
    picked,
    turn,
    label: computed(() => (count() > 1 ? `Pergunta ${index() + 1} de ${count()}` : '')),
    forceOpen: computed(() => isAiUnavailable(turn()?.result?.aiStatus ?? null)),
  };
}

/** Balões e resultados de uma conversa: usado na Pesquisa e no detalhe do Histórico. */
@Component({
  imports: [RequestBubble, ResultView],
  selector: 'app-conversation-view',
  styleUrl: './conversation-view.scss',
  templateUrl: './conversation-view.html',
})
export class ConversationView {
  readonly turns = input.required<Turn[]>();
  /** Deixa o último turno com a altura da área visível, para o balão dele poder rolar até o topo. */
  readonly roomBelow = input(false);
  /** Índice da resposta cujas referências foram pedidas. */
  readonly references = output<number>();
}
