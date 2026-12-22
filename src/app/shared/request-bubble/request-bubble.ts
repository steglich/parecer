import { Component, input } from '@angular/core';

/** Pedido do usuário acima do resultado: usado na Pesquisa e no detalhe do Histórico. */
@Component({
  selector: 'app-request-bubble',
  styleUrl: './request-bubble.scss',
  templateUrl: './request-bubble.html',
})
export class RequestBubble {
  readonly ticker = input.required<string>();
  readonly question = input('');
}
