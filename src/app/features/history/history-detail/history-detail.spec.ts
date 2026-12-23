import { ComponentFixture, TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { Backend } from '../../../core/backend';
import { ResearchResult } from '../../../core/models';
import { HistoryDetail } from './history-detail';

const result = (id: number): ResearchResult => ({
  analysisId: id,
  dataset: {
    asset: { ticker: `ATIVO${id}`, assetType: 'acao', typeFromUser: false },
    sources: [
      {
        id: 1,
        kind: 'web',
        title: `Fonte do item ${id}`,
        url: 'https://exemplo.com/a',
        publisher: 'exemplo.com',
        publishedAt: null,
        excerpt: 'trecho',
        collectedAt: '2026-11-15T17:30:00Z',
      },
    ],
    gaps: [],
    fromCache: false,
    stale: false,
    oldestCollectedAt: '2026-11-15T17:30:00Z',
    queriedAt: '2026-11-15T17:30:00Z',
    searches: ['data', 'news'],
  },
  question: `Pergunta ${id}`,
  analysisText: '',
  aiStatus: 'ok',
  aiError: null,
  aiModel: 'm',
  createdAt: '2026-11-15T17:30:00Z',
});

async function settle(fixture: ComponentFixture<HistoryDetail>): Promise<void> {
  await new Promise((r) => setTimeout(r));
  fixture.detectChanges();
  await fixture.whenStable();
}

async function render() {
  const pending: Record<number, { resolve: (r: ResearchResult) => void; reject: (e: unknown) => void }> = {};
  const backend: Partial<Backend> = {
    getHistoryItem: (id) => new Promise((resolve, reject) => (pending[id] = { resolve, reject })),
  };
  TestBed.configureTestingModule({
    imports: [HistoryDetail],
    providers: [provideRouter([]), { provide: Backend, useValue: backend }],
  });
  const fixture = TestBed.createComponent(HistoryDetail);
  const open = async (id: string) => {
    fixture.componentRef.setInput('id', id);
    await settle(fixture);
  };
  await open('1');
  return { fixture, el: fixture.nativeElement as HTMLElement, pending, open };
}

describe('HistoryDetail', () => {
  beforeEach(() => localStorage.clear());

  it('mostra no painel as fontes do item aberto', async () => {
    const ui = await render();
    const panel = () => ui.el.querySelector('app-references-panel');
    expect(panel()).toBeNull();
    ui.pending[1].resolve(result(1));
    await settle(ui.fixture);
    expect(panel()!.textContent).toContain('Fonte do item 1');
    await ui.open('2');
    ui.pending[2].resolve(result(2));
    await settle(ui.fixture);
    expect(panel()!.textContent).toContain('Fonte do item 2');
    expect(panel()!.textContent).not.toContain('Fonte do item 1');
  });

  it('tem um só h1, no cabeçalho', async () => {
    const { el } = await render();
    expect(el.querySelectorAll('h1').length).toBe(1);
    expect(el.querySelector('.pagina-cabecalho h1')?.textContent).toBe('Pesquisa gravada');
  });

  it('mostra o pedido gravado no balão, acima do resultado', async () => {
    const ui = await render();
    ui.pending[1].resolve(result(1));
    await settle(ui.fixture);
    const balao = ui.el.querySelector('app-request-bubble')!;
    expect(balao.querySelector('.pergunta')?.textContent).toBe('Pergunta 1');
    expect(balao.querySelector('.ativo')?.textContent).toBe('ATIVO1 · Ação · dados e notícias');
    expect(balao.nextElementSibling?.tagName).toBe('APP-RESULT-VIEW');
  });

  it('mostra só código e tipo em pesquisa antiga, sem buscas', async () => {
    const ui = await render();
    const antiga = result(1);
    antiga.dataset.searches = null;
    ui.pending[1].resolve(antiga);
    await settle(ui.fixture);
    expect(ui.el.querySelector('app-request-bubble .ativo')?.textContent).toBe('ATIVO1 · Ação');
  });

  it('limpa o item anterior ao trocar o id', async () => {
    const ui = await render();
    ui.pending[1].resolve(result(1));
    await settle(ui.fixture);
    expect(ui.el.textContent).toContain('Pergunta 1');
    await ui.open('2');
    expect(ui.el.textContent).not.toContain('Pergunta 1');
  });

  for (const fim of ['resposta', 'erro']) {
    it(`ignora ${fim} do id antigo que chega por último`, async () => {
      const ui = await render();
      await ui.open('2');
      ui.pending[2].resolve(result(2));
      await settle(ui.fixture);
      if (fim === 'resposta') ui.pending[1].resolve(result(1));
      else ui.pending[1].reject({ code: 'db', message: 'Falha do item 1' });
      await settle(ui.fixture);
      expect(ui.el.textContent).toContain('Pergunta 2');
      expect(ui.el.textContent).not.toContain('Pergunta 1');
      expect(ui.el.querySelector('[role="alert"]')).toBeNull();
    });
  }
});
