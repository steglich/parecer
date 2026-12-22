import { TestBed } from '@angular/core/testing';
import { RequestBubble } from './request-bubble';

async function render(question: string) {
  const fixture = TestBed.createComponent(RequestBubble);
  fixture.componentRef.setInput('ticker', 'PETR4');
  fixture.componentRef.setInput('question', question);
  await fixture.whenStable();
  return fixture.nativeElement as HTMLElement;
}

describe('RequestBubble', () => {
  it('mostra o código e a pergunta, sem espaços sobrando', async () => {
    const el = await render('  Como estão os dividendos?  ');
    expect(el.querySelector('strong')?.textContent).toBe('PETR4');
    expect(el.querySelector('.pergunta')?.textContent).toBe('Como estão os dividendos?');
  });

  it('mostra "Análise geral" sem pergunta', async () => {
    const el = await render('   ');
    expect(el.querySelector('.pergunta')?.textContent).toBe('Análise geral');
  });

  it('exibe marcação como texto literal', async () => {
    const el = await render('<b>x</b>');
    expect(el.querySelector('.pergunta')?.textContent).toBe('<b>x</b>');
    expect(el.querySelector('b')).toBeNull();
  });
});
