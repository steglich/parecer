import { ComponentFixture, TestBed } from '@angular/core/testing';
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { Backend } from '../../core/backend';
import { ResearchEvent, ResearchResult } from '../../core/models';
import { Research } from './research';

const result: ResearchResult = {
  analysisId: 1,
  conversationId: 1,
  dataset: {
    asset: { ticker: 'PETR4', assetType: 'acao', typeFromUser: false },
    sources: [],
    gaps: [],
    fromCache: false,
    stale: false,
    oldestCollectedAt: '2026-11-15T17:30:00Z',
    queriedAt: '2026-11-15T17:30:00Z',
    searches: ['data', 'news'],
  },
  question: 'q',
  analysisText: 'Texto da análise',
  aiStatus: 'ok',
  aiError: null,
  aiModel: 'm',
  createdAt: '2026-11-15T17:30:00Z',
};

async function settle(fixture: ComponentFixture<Research>): Promise<void> {
  await new Promise((r) => setTimeout(r));
  fixture.detectChanges();
  await fixture.whenStable();
}

async function render() {
  // A consulta fica pendente até o teste resolver ou rejeitar.
  const query = {
    resolve: (_: ResearchResult) => {},
    reject: (_: unknown) => {},
    emit: (_: ResearchEvent) => {},
  };
  const calls: unknown[][] = [];
  const backend: Partial<Backend> = {
    listHistory: async () => [],
    researchAsset: (text, ticker, paths, refresh, conversationId, emit) => {
      calls.push([text, ticker, paths, refresh, conversationId]);
      return new Promise<ResearchResult>((resolve, reject) => Object.assign(query, { resolve, reject, emit }));
    },
    cancelResearch: async () => query.reject({ code: 'cancelled', message: 'Pesquisa cancelada.' }),
  };
  TestBed.configureTestingModule({
    imports: [Research],
    providers: [{ provide: Backend, useValue: backend }],
  });
  const fixture = TestBed.createComponent(Research);
  await settle(fixture);
  const el = fixture.nativeElement as HTMLElement;
  const text = () => el.querySelector('textarea')!;
  const refresh = () => el.querySelector<HTMLInputElement>('input[type="checkbox"]')!;
  const button = (label: string) =>
    [...el.querySelectorAll('button')].find((b) => b.textContent?.trim() === label);
  const attached = () => [...el.querySelectorAll('.anexos li span')].map((s) => s.textContent);
  const fill = async (field: HTMLInputElement | HTMLTextAreaElement, value: string) => {
    field.value = value;
    field.dispatchEvent(new Event('input'));
    await settle(fixture);
  };
  const click = async (label: string) => {
    button(label)!.click();
    await settle(fixture);
  };
  return { fixture, el, query, calls, text, refresh, button, attached, fill, click };
}

function pick(...paths: string[]): void {
  mockIPC((cmd) => (cmd === 'plugin:dialog|open' ? paths : undefined));
}

describe('Research', () => {
  beforeEach(() => localStorage.clear());
  afterEach(() => clearMocks());

  it('mostra o painel só com resultado, desde o evento data', async () => {
    const ui = await render();
    const panel = () => ui.el.querySelector('app-references-panel');
    await ui.fill(ui.text(), 'PETR4');
    await ui.click('Pesquisar');
    expect(panel()).toBeNull();
    ui.query.emit({ type: 'data', dataset: result.dataset });
    await settle(ui.fixture);
    expect(panel()).not.toBeNull();
    expect(ui.button('Cancelar')).toBeDefined();
    expect(panel()!.closest('[aria-live]')).toBeNull();
  });

  it('abre o painel escondido quando a IA falha', async () => {
    localStorage.setItem('parecer.referencias', 'escondido');
    const ui = await render();
    const expanded = () => ui.el.querySelector('app-references-panel button')!.getAttribute('aria-expanded');
    await ui.fill(ui.text(), 'PETR4');
    await ui.click('Pesquisar');
    ui.query.emit({ type: 'data', dataset: result.dataset });
    await settle(ui.fixture);
    expect(expanded()).toBe('false');
    ui.query.resolve({ ...result, aiStatus: 'failed' });
    await settle(ui.fixture);
    expect(expanded()).toBe('true');
    expect(localStorage.getItem('parecer.referencias')).toBe('escondido');
  });

  it('tem um só h1, no cabeçalho', async () => {
    const { el } = await render();
    expect(el.querySelectorAll('h1').length).toBe(1);
    expect(el.querySelector('.pagina-cabecalho h1')?.textContent).toBe('Pesquisa');
  });

  it('botão desabilitado sem texto', async () => {
    const ui = await render();
    expect(ui.button('Pesquisar')!.disabled).toBe(true);
    await ui.fill(ui.text(), '   ');
    expect(ui.button('Pesquisar')!.disabled).toBe(true);
    await ui.fill(ui.text(), 'PETR4');
    expect(ui.button('Pesquisar')!.disabled).toBe(false);
  });

  it('limita a 5 anexos', async () => {
    const ui = await render();
    pick('/d/1.pdf', '/d/2.pdf', '/d/3.pdf', '/d/4.pdf', '/d/5.pdf', '/d/6.pdf');
    await ui.click('Anexar PDF');
    expect(ui.attached()).toEqual(['1.pdf', '2.pdf', '3.pdf', '4.pdf', '5.pdf']);
    expect(ui.button('Anexar PDF')!.disabled).toBe(true);
  });

  for (const fim of ['terminar', 'falhar', 'cancelar']) {
    it(`desabilita os campos durante a consulta e reabilita ao ${fim}`, async () => {
      const ui = await render();
      pick('/d/a.pdf');
      await ui.click('Anexar PDF');
      await ui.fill(ui.text(), 'Dividendos de PETR4?');
      ui.refresh().click();
      await settle(ui.fixture);
      const fields = () => [
        ui.text(),
        ui.refresh(),
        ui.button('Anexar PDF')!,
        ui.button('Remover')!,
      ];

      await ui.click('Pesquisar');
      expect(fields().map((f) => f.disabled)).toEqual(Array(4).fill(true));
      expect(ui.button('Pesquisar')).toBeUndefined();
      expect(ui.button('Cancelar')).toBeDefined();

      if (fim === 'terminar') ui.query.resolve(result);
      if (fim === 'falhar') ui.query.reject({ code: 'x', message: 'falhou' });
      if (fim === 'cancelar') ui.button('Cancelar')!.click();
      await settle(ui.fixture);

      expect([ui.text(), ui.refresh(), ui.button('Anexar PDF')!].map((f) => f.disabled)).toEqual(Array(3).fill(false));
      expect(ui.button('Cancelar')).toBeUndefined();
      expect(ui.button('Pesquisar')).toBeDefined();
      const vazio = fim === 'terminar';
      expect(ui.text().value).toBe(vazio ? '' : 'Dividendos de PETR4?');
      expect(ui.refresh().checked).toBe(!vazio);
      expect(ui.attached()).toEqual(vazio ? [] : ['a.pdf']);
    });
  }

  for (const analysisId of [null, 7]) {
    it(`aviso de histórico com analysisId ${analysisId}`, async () => {
      const ui = await render();
      await ui.fill(ui.text(), 'PETR4');
      await ui.click('Pesquisar');
      ui.query.resolve({ ...result, analysisId });
      await settle(ui.fixture);
      expect(ui.el.textContent).toContain('Texto da análise');
      const aviso = ui.el.querySelector('.resultado > [role="status"]');
      if (analysisId === null) {
        expect(aviso?.textContent).toContain('Não foi possível gravar esta pesquisa no histórico.');
      } else {
        expect(aviso).toBeNull();
      }
    });
  }

  const balao = (el: HTMLElement) => el.querySelector('app-request-bubble');
  const orientacao = 'Digite o código de um ativo ou faça uma pergunta sobre ele.';

  it('mantém o balão com o pedido enviado depois de alterar o formulário', async () => {
    const ui = await render();
    await ui.fill(ui.text(), 'petr4');
    await ui.click('Pesquisar');
    expect(balao(ui.el)!.textContent).toContain('petr4');
    ui.query.emit({ type: 'understood', asset: result.dataset.asset, searches: ['data', 'news'] });
    await settle(ui.fixture);
    expect(balao(ui.el)!.textContent).toContain('PETR4 · Ação · dados e notícias');
    ui.query.resolve(result);
    await settle(ui.fixture);
    await ui.fill(ui.text(), 'VALE3');
    expect(balao(ui.el)!.textContent).toContain('PETR4');
    expect(balao(ui.el)!.textContent).not.toContain('VALE3');
    expect(balao(ui.el)!.closest('[aria-live]')).toBeNull();
  });

  it('mostra o balão ao recriar a tela com a consulta no store', async () => {
    const ui = await render();
    await ui.fill(ui.text(), 'Dividendos de PETR4?');
    await ui.click('Pesquisar');
    ui.fixture.destroy();
    const fixture = TestBed.createComponent(Research);
    await settle(fixture);
    const bubble = balao(fixture.nativeElement)!;
    expect(bubble.textContent).toContain('Dividendos de PETR4?');
  });

  it('mostra a etapa no painel do formulário, fora do resultado', async () => {
    const ui = await render();
    const etapa = () => ui.el.querySelector('form [role="status"]')!;
    expect(etapa().textContent).toBe('');
    await ui.fill(ui.text(), 'PETR4');
    await ui.click('Pesquisar');
    ui.query.emit({ type: 'stage', stage: 'analyzing' });
    await settle(ui.fixture);
    expect(etapa().textContent).toBe('Gerando análise…');
    expect(etapa().closest('.resultado')).toBeNull();
    ui.query.resolve(result);
    await settle(ui.fixture);
    expect(etapa().textContent).toBe('');
  });

  it('deixa os botões de ação fora da área que rola', async () => {
    const ui = await render();
    for (const label of ['Anexar PDF', 'Pesquisar']) {
      expect(ui.button(label)!.closest('form')).not.toBeNull();
      expect(ui.button(label)!.closest('.campos')).toBeNull();
    }
  });

  it('orienta na primeira abertura e não durante a consulta', async () => {
    const ui = await render();
    expect(ui.el.textContent).toContain(orientacao);
    await ui.fill(ui.text(), 'PETR4');
    await ui.click('Pesquisar');
    expect(ui.el.textContent).not.toContain(orientacao);
  });

  it('não orienta quando a consulta falha', async () => {
    const ui = await render();
    await ui.fill(ui.text(), 'PETR4');
    await ui.click('Pesquisar');
    ui.query.reject({ code: 'x', message: 'falhou' });
    await settle(ui.fixture);
    expect(ui.el.textContent).not.toContain(orientacao);
    expect(ui.el.textContent).toContain('falhou');
    expect(balao(ui.el)).toBeNull();
  });

  it('volta a orientar ao cancelar antes das fontes', async () => {
    const ui = await render();
    await ui.fill(ui.text(), 'PETR4');
    await ui.click('Pesquisar');
    await ui.click('Cancelar');
    expect(ui.el.textContent).toContain(orientacao);
    expect(balao(ui.el)).toBeNull();
  });

  it('mostra o aviso de envio antes da lista, só quando há anexo', async () => {
    const ui = await render();
    const aviso = () => ui.el.querySelector('.anexos .ajuda');
    expect(aviso()).toBeNull();
    pick('/d/a.pdf');
    await ui.click('Anexar PDF');
    expect(aviso()?.textContent).toContain('O texto dos PDFs anexados é enviado');
    expect(aviso()?.nextElementSibling?.tagName).toBe('UL');
  });

  const enter = async (ui: Awaited<ReturnType<typeof render>>, init: KeyboardEventInit = {}) => {
    const event = new KeyboardEvent('keydown', { key: 'Enter', cancelable: true, bubbles: true, ...init });
    ui.text().dispatchEvent(event);
    await settle(ui.fixture);
    return event;
  };

  it('foca o campo de texto ao abrir', async () => {
    const ui = await render();
    expect(document.activeElement).toBe(ui.text());
  });

  it('envia com Enter', async () => {
    const ui = await render();
    await ui.fill(ui.text(), 'MXRF11');
    expect((await enter(ui)).defaultPrevented).toBe(true);
    expect(ui.calls).toEqual([['MXRF11', null, [], false, null]]);
  });

  for (const [nome, init] of [
    ['Shift+Enter', { shiftKey: true }],
    ['composição de acentos', { isComposing: true }],
  ] as const) {
    it(`não envia com ${nome}`, async () => {
      const ui = await render();
      await ui.fill(ui.text(), 'MXRF11');
      expect((await enter(ui, init)).defaultPrevented).toBe(false);
      expect(ui.calls).toEqual([]);
    });
  }

  it('não envia com Enter o campo só com espaços', async () => {
    const ui = await render();
    await ui.fill(ui.text(), '   ');
    await enter(ui);
    expect(ui.calls).toEqual([]);
  });

  it('esvazia o formulário quando as fontes chegam', async () => {
    const ui = await render();
    pick('/d/a.pdf');
    await ui.click('Anexar PDF');
    await ui.fill(ui.text(), 'PETR4');
    ui.refresh().click();
    await ui.click('Pesquisar');
    expect(ui.text().value).toBe('PETR4');
    ui.query.emit({ type: 'data', dataset: result.dataset });
    await settle(ui.fixture);
    expect(ui.text().value).toBe('');
    expect(ui.refresh().checked).toBe(false);
    expect(ui.attached()).toEqual([]);
  });

  for (const code of ['asset_unknown', 'asset_ambiguous', 'network']) {
    it(`mantém os anexos ao mudar o texto depois de ${code}`, async () => {
      const ui = await render();
      pick('/d/a.pdf');
      await ui.click('Anexar PDF');
      await ui.fill(ui.text(), 'o que é dividend yield?');
      await ui.click('Pesquisar');
      ui.query.reject({ code, message: 'x' });
      await settle(ui.fixture);
      await ui.fill(ui.text(), 'PETR4');
      expect(ui.attached()).toEqual(['a.pdf']);
    });
  }

  it('oferece as opções e refaz o pedido guardado, não o do formulário', async () => {
    const ui = await render();
    pick('/d/a.pdf');
    await ui.click('Anexar PDF');
    await ui.fill(ui.text(), 'dividendos da Petrobras');
    ui.refresh().click();
    await ui.click('Pesquisar');
    ui.query.emit({ type: 'options', tickers: ['PETR3', 'PETR4'] });
    ui.query.reject({ code: 'asset_ambiguous', message: 'Qual destes ativos você quer pesquisar?' });
    await settle(ui.fixture);

    expect(ui.el.textContent).toContain('Qual destes ativos você quer pesquisar?');
    expect(ui.el.querySelector('.resultado .erro')).toBeNull();
    await ui.fill(ui.text(), 'outra coisa');
    ui.refresh().click();
    await ui.click('Remover');

    // Botão nativo: Enter e espaço viram clique no navegador; o jsdom não simula isso.
    const opcao = ui.button('PETR4')!;
    expect(opcao.type).toBe('button');
    expect(opcao.tabIndex).toBe(0);
    await ui.click('PETR4');

    expect(ui.calls[1]).toEqual(['dividendos da Petrobras', 'PETR4', ['/d/a.pdf'], true, null]);
    expect(ui.button('PETR3')).toBeUndefined();
    expect(ui.button('PETR4')).toBeUndefined();
  });

  it('mostra a etapa de interpretação', async () => {
    const ui = await render();
    await ui.fill(ui.text(), 'dividendos da Petrobras');
    await ui.click('Pesquisar');
    ui.query.emit({ type: 'stage', stage: 'interpreting' });
    await settle(ui.fixture);
    expect(ui.el.querySelector('form [role="status"]')!.textContent).toBe('Entendendo o pedido…');
  });

  const ask = async (ui: Awaited<ReturnType<typeof render>>, question: string, answer?: Partial<ResearchResult>) => {
    await ui.fill(ui.text(), question);
    await ui.click('Pesquisar');
    ui.query.resolve({ ...result, ...answer });
    await settle(ui.fixture);
  };
  const perguntas = (el: HTMLElement) =>
    [...el.querySelectorAll('app-request-bubble .pergunta')].map((p) => p.textContent);
  const comFonte = (title: string) => ({
    ...result.dataset,
    sources: [
      {
        id: 1,
        kind: 'web' as const,
        title,
        url: 'https://exemplo.com/a',
        publisher: 'exemplo.com',
        publishedAt: null,
        excerpt: 'trecho',
        collectedAt: '2026-11-15T17:30:00Z',
      },
    ],
  });

  it('mostra três perguntas em ordem, na mesma conversa', async () => {
    const ui = await render();
    for (const q of ['PETR4', 'e os dividendos?', 'por que caiu?']) await ask(ui, q);
    expect(perguntas(ui.el)).toEqual(['PETR4', 'e os dividendos?', 'por que caiu?']);
    expect(ui.calls.map((c) => c[4])).toEqual([null, 1, 1]);
    expect(ui.el.querySelectorAll('.resultado[aria-live]').length).toBe(1);
    expect(ui.text().placeholder).toBe('Continue perguntando sobre PETR4');
  });

  it('troca o painel em "Ver referências" e volta à mais recente com novas fontes', async () => {
    localStorage.setItem('parecer.referencias', 'escondido');
    const ui = await render();
    const panel = () => ui.el.querySelector('app-references-panel')!;
    await ask(ui, 'um', { dataset: comFonte('Fonte um') });
    expect(ui.button('Ver referências')).toBeUndefined();
    await ask(ui, 'dois', { dataset: comFonte('Fonte dois') });
    await ui.click('Ver referências');
    expect(panel().textContent).toContain('Fonte um');
    expect(panel().textContent).toContain('Pergunta 1 de 2');
    expect(panel().querySelector('button')!.getAttribute('aria-expanded')).toBe('true');
    expect(localStorage.getItem('parecer.referencias')).toBe('escondido');

    await ui.fill(ui.text(), 'três');
    await ui.click('Pesquisar');
    ui.query.reject({ code: 'x', message: 'falhou' });
    await settle(ui.fixture);
    expect(panel().textContent).toContain('Fonte um');

    await ui.click('Pesquisar');
    ui.query.emit({ type: 'data', dataset: comFonte('Fonte três') });
    await settle(ui.fixture);
    expect(panel().textContent).toContain('Fonte três');
    expect(panel().querySelector('button')!.getAttribute('aria-expanded')).toBe('false');
    // Recolhido, o painel não mostra o rótulo.
    panel().querySelector('button')!.click();
    await settle(ui.fixture);
    expect(panel().textContent).toContain('Pergunta 3 de 3');
  });

  it('mostra "Ver referências" já no envio da segunda pergunta e o tira se ela for cancelada', async () => {
    const ui = await render();
    await ask(ui, 'um');
    await ui.fill(ui.text(), 'dois');
    await ui.click('Pesquisar');
    expect(ui.button('Ver referências')).toBeDefined();
    await ui.click('Cancelar');
    expect(ui.button('Ver referências')).toBeUndefined();
  });

  it('devolve texto e anexos quando a continuação falha, mantendo a conversa', async () => {
    const ui = await render();
    await ask(ui, 'PETR4');
    pick('/d/a.pdf');
    await ui.click('Anexar PDF');
    await ui.fill(ui.text(), 'e os dividendos?');
    await ui.click('Pesquisar');
    await ui.click('Cancelar');
    expect(perguntas(ui.el)).toEqual(['PETR4']);
    expect(ui.text().value).toBe('e os dividendos?');
    expect(ui.attached()).toEqual(['a.pdf']);
  });

  it('"Nova pesquisa" só com conversa, desabilitado durante a consulta, e esvazia a tela', async () => {
    const ui = await render();
    expect(ui.button('Nova pesquisa')).toBeUndefined();
    await ask(ui, 'PETR4');
    await ui.fill(ui.text(), 'x');
    await ui.click('Pesquisar');
    expect(ui.button('Nova pesquisa')!.disabled).toBe(true);
    ui.query.reject({ code: 'x', message: 'falhou' });
    await settle(ui.fixture);
    await ui.click('Nova pesquisa');
    expect(ui.button('Nova pesquisa')).toBeUndefined();
    expect(balao(ui.el)).toBeNull();
    expect(ui.text().value).toBe('');
    expect(ui.el.textContent).not.toContain('falhou');
    await ask(ui, 'dividendos');
    expect(ui.calls.at(-1)![4]).toBeNull();
  });

  it('rola até o balão novo ao enviar, e não a cada trecho', async () => {
    const ui = await render();
    await ask(ui, 'PETR4');
    // O jsdom não tem layout: a posição dos turnos e a rolagem são simuladas.
    Object.defineProperty(HTMLElement.prototype, 'offsetTop', {
      configurable: true,
      get(this: HTMLElement) {
        return [...ui.el.querySelectorAll('.turno')].indexOf(this) * 500;
      },
    });
    const body = ui.el.querySelector<HTMLElement>('.pagina-corpo')!;
    Object.defineProperty(body, 'scrollTop', { value: 0, writable: true });
    await ui.fill(ui.text(), 'e os dividendos?');
    await ui.click('Pesquisar');
    expect(body.scrollTop).toBe(500);
    body.scrollTop = 10;
    ui.query.emit({ type: 'delta', text: 'a' });
    await settle(ui.fixture);
    expect(body.scrollTop).toBe(10);
    delete (HTMLElement.prototype as { offsetTop?: number }).offsetTop;
  });
});
