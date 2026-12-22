import { ComponentFixture, TestBed } from '@angular/core/testing';
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { Backend } from '../../core/backend';
import { ResearchEvent, ResearchResult } from '../../core/models';
import { Research } from './research';

const result: ResearchResult = {
  analysisId: 1,
  dataset: {
    asset: { ticker: 'PETR4', assetType: 'acao', typeFromUser: false },
    sources: [],
    gaps: [],
    fromCache: false,
    stale: false,
    oldestCollectedAt: '2026-11-15T17:30:00Z',
    queriedAt: '2026-11-15T17:30:00Z',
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
  const backend: Partial<Backend> = {
    listHistory: async () => [],
    researchAsset: (_ticker, _type, _question, _paths, _refresh, emit) =>
      new Promise<ResearchResult>((resolve, reject) => Object.assign(query, { resolve, reject, emit })),
    cancelResearch: async () => query.reject({ code: 'cancelled', message: 'Pesquisa cancelada.' }),
  };
  TestBed.configureTestingModule({
    imports: [Research],
    providers: [{ provide: Backend, useValue: backend }],
  });
  const fixture = TestBed.createComponent(Research);
  await settle(fixture);
  const el = fixture.nativeElement as HTMLElement;
  const code = () => el.querySelector<HTMLInputElement>('input[name="ticker"]')!;
  const type = () => el.querySelector('select')!;
  const question = () => el.querySelector('textarea')!;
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
  return { fixture, el, query, code, type, question, refresh, button, attached, fill, click };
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
    await ui.fill(ui.code(), 'PETR4');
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
    await ui.fill(ui.code(), 'PETR4');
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

  it('botão desabilitado sem código', async () => {
    const ui = await render();
    expect(ui.button('Pesquisar')!.disabled).toBe(true);
    await ui.fill(ui.code(), '   ');
    expect(ui.button('Pesquisar')!.disabled).toBe(true);
    await ui.fill(ui.code(), 'PETR4');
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
      await ui.fill(ui.code(), 'PETR4');
      await ui.fill(ui.question(), 'Dividendos?');
      ui.type().selectedIndex = 2;
      ui.type().dispatchEvent(new Event('change'));
      ui.refresh().click();
      await settle(ui.fixture);
      const fields = () => [
        ui.code(),
        ui.type(),
        ui.question(),
        ui.refresh(),
        ui.button('Anexar PDF')!,
        ui.button('Remover')!,
      ];

      await ui.click('Pesquisar');
      expect(fields().map((f) => f.disabled)).toEqual(Array(6).fill(true));
      expect(ui.button('Pesquisar')).toBeUndefined();
      expect(ui.button('Cancelar')).toBeDefined();

      if (fim === 'terminar') ui.query.resolve(result);
      if (fim === 'falhar') ui.query.reject({ code: 'x', message: 'falhou' });
      if (fim === 'cancelar') ui.button('Cancelar')!.click();
      await settle(ui.fixture);

      expect(fields().map((f) => f.disabled)).toEqual(Array(6).fill(false));
      expect(ui.button('Cancelar')).toBeUndefined();
      expect(ui.button('Pesquisar')).toBeDefined();
      expect(ui.code().value).toBe('PETR4');
      expect(ui.question().value).toBe('Dividendos?');
      expect(ui.type().selectedIndex).toBe(2);
      expect(ui.refresh().checked).toBe(true);
      expect(ui.attached()).toEqual(['a.pdf']);
    });
  }

  it('esvazia os anexos ao trocar o código depois de cancelar', async () => {
    const ui = await render();
    pick('/d/a.pdf');
    await ui.click('Anexar PDF');
    await ui.fill(ui.code(), 'PETR4');
    await ui.click('Pesquisar');
    await ui.click('Cancelar');
    expect(ui.attached()).toEqual(['a.pdf']);
    await ui.fill(ui.code(), 'VALE3');
    expect(ui.attached()).toEqual([]);
  });

  for (const analysisId of [null, 7]) {
    it(`aviso de histórico com analysisId ${analysisId}`, async () => {
      const ui = await render();
      await ui.fill(ui.code(), 'PETR4');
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
  const orientacao = 'Digite o código de um ativo para começar.';

  it('mantém o balão com o pedido enviado depois de alterar o formulário', async () => {
    const ui = await render();
    await ui.fill(ui.code(), 'petr4');
    await ui.click('Pesquisar');
    expect(balao(ui.el)!.textContent).toContain('PETR4');
    ui.query.resolve(result);
    await settle(ui.fixture);
    await ui.fill(ui.code(), 'VALE3');
    expect(balao(ui.el)!.textContent).toContain('PETR4');
    expect(balao(ui.el)!.textContent).not.toContain('VALE3');
    expect(balao(ui.el)!.closest('[aria-live]')).toBeNull();
  });

  it('mostra o balão ao recriar a tela com a consulta no store', async () => {
    const ui = await render();
    await ui.fill(ui.code(), 'PETR4');
    await ui.fill(ui.question(), 'Dividendos?');
    await ui.click('Pesquisar');
    ui.fixture.destroy();
    const fixture = TestBed.createComponent(Research);
    await settle(fixture);
    const bubble = balao(fixture.nativeElement)!;
    expect(bubble.textContent).toContain('PETR4');
    expect(bubble.textContent).toContain('Dividendos?');
  });

  it('mostra a etapa no painel do formulário, fora do resultado', async () => {
    const ui = await render();
    const etapa = () => ui.el.querySelector('form [role="status"]')!;
    expect(etapa().textContent).toBe('');
    await ui.fill(ui.code(), 'PETR4');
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
    await ui.fill(ui.code(), 'PETR4');
    await ui.click('Pesquisar');
    expect(ui.el.textContent).not.toContain(orientacao);
  });

  it('não orienta quando a consulta falha', async () => {
    const ui = await render();
    await ui.fill(ui.code(), 'PETR4');
    await ui.click('Pesquisar');
    ui.query.reject({ code: 'x', message: 'falhou' });
    await settle(ui.fixture);
    expect(ui.el.textContent).not.toContain(orientacao);
    expect(balao(ui.el)).not.toBeNull();
  });

  it('volta a orientar ao cancelar antes das fontes', async () => {
    const ui = await render();
    await ui.fill(ui.code(), 'PETR4');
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
});
