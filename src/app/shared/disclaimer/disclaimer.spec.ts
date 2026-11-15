import { TestBed } from '@angular/core/testing';
import { Disclaimer } from './disclaimer';

describe('Disclaimer', () => {
  it('mostra o texto exato do aviso legal', async () => {
    const fixture = TestBed.createComponent(Disclaimer);
    await fixture.whenStable();
    const el = fixture.nativeElement as HTMLElement;
    expect(el.textContent?.trim()).toBe(
      'Este conteúdo é informação geral gerada por IA com base em dados públicos. Não é recomendação de investimento. A IA pode errar ou usar dados desatualizados. Confira as fontes antes de decidir.',
    );
  });
});
