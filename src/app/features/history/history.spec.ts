import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { Backend } from '../../core/backend';
import { HistoryItem } from '../../core/models';
import { History } from './history';

async function render(items: HistoryItem[]): Promise<HTMLElement> {
  TestBed.configureTestingModule({
    imports: [History],
    providers: [provideRouter([]), { provide: Backend, useValue: { listHistory: async () => items } }],
  });
  const fixture = TestBed.createComponent(History);
  await fixture.whenStable();
  fixture.detectChanges();
  return fixture.nativeElement as HTMLElement;
}

describe('History', () => {
  it('lista vazia', async () => {
    expect((await render([])).textContent).toContain('Nenhuma pesquisa ainda');
  });

  it('tem um só h1, no cabeçalho', async () => {
    const el = await render([]);
    expect(el.querySelectorAll('h1').length).toBe(1);
    expect(el.querySelector('.pagina-cabecalho h1')?.textContent).toBe('Histórico');
  });

  it('mostra as linhas', async () => {
    const el = await render([
      { id: 2, ticker: 'PETR4', assetType: 'acao', question: 'q'.repeat(100), aiStatus: 'not_configured', createdAt: '2026-11-15T17:30:00Z', turns: 1 },
    ]);
    const text = el.textContent ?? '';
    expect(text).toContain('PETR4');
    expect(text).toContain('IA não configurada');
    expect(text).toContain('q'.repeat(80) + '…');
    expect(el.querySelector('.pagina-corpo a')?.getAttribute('href')).toContain('/historico/2');
    expect(text).not.toContain('perguntas');
  });

  it('mostra a quantidade de perguntas da conversa', async () => {
    const el = await render([
      { id: 2, ticker: 'PETR4', assetType: 'acao', question: 'q', aiStatus: 'ok', createdAt: '2026-11-15T17:30:00Z', turns: 3 },
    ]);
    expect(el.textContent).toContain('3 perguntas');
  });
});
