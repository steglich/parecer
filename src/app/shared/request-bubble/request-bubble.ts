import { Component, computed, input } from '@angular/core';
import { typeLabel } from '../../core/format';
import { AssetInfo, SearchKind } from '../../core/models';

const SEARCH_LABELS: Record<SearchKind, string> = { data: 'dados', news: 'notícias', question: 'pergunta' };
const list = new Intl.ListFormat('pt-BR');

/** Pedido do usuário acima do resultado: usado na Pesquisa e no detalhe do Histórico. */
@Component({
  selector: 'app-request-bubble',
  styleUrl: './request-bubble.scss',
  templateUrl: './request-bubble.html',
})
export class RequestBubble {
  readonly text = input.required<string>();
  /** Ausente até o pedido ser interpretado. */
  readonly asset = input<AssetInfo>();
  readonly searches = input<SearchKind[] | null>();

  protected readonly summary = computed(() => {
    const asset = this.asset();
    if (!asset) return '';
    const searches = list.format((this.searches() ?? []).map((s) => SEARCH_LABELS[s]));
    return [asset.ticker, typeLabel(asset.assetType), searches].filter(Boolean).join(' · ');
  });
}
