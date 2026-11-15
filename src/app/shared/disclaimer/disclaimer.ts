import { Component } from '@angular/core';

export const DISCLAIMER_TEXT =
  'Este conteúdo é informação geral gerada por IA com base em dados públicos. Não é recomendação de investimento. A IA pode errar ou usar dados desatualizados. Confira as fontes antes de decidir.';

@Component({
  imports: [],
  selector: 'app-disclaimer',
  styleUrl: './disclaimer.scss',
  templateUrl: './disclaimer.html',
})
export class Disclaimer {
  protected readonly text = DISCLAIMER_TEXT;
}
