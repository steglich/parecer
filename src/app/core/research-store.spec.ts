import { TestBed } from '@angular/core/testing';
import { Backend } from './backend';
import { Dataset, ResearchEvent, ResearchResult } from './models';
import { ResearchStore } from './research-store';

const dataset: Dataset = {
  asset: { ticker: 'PETR4', assetType: 'acao', typeFromUser: false },
  sources: [],
  gaps: [],
  fromCache: false,
  stale: false,
  oldestCollectedAt: '2026-11-15T17:30:00Z',
  queriedAt: '2026-11-15T17:30:00Z',
  searches: ['data'],
};

class FakeBackend {
  stages: string[] = [];
  fail: unknown = null;
  sources = true;
  historyCalls = 0;
  async listHistory() {
    this.historyCalls++;
    return [];
  }
  async researchAsset(
    _text: string,
    _t: string | null,
    _p: string[],
    _f: boolean,
    onEvent: (e: ResearchEvent) => void,
  ): Promise<ResearchResult> {
    onEvent({ type: 'stage', stage: 'collecting' });
    this.stages.push(TestBed.inject(ResearchStore).stage() ?? '');
    if (this.sources) {
      onEvent({ type: 'data', dataset });
      onEvent({ type: 'delta', text: 'Olá' });
      onEvent({ type: 'delta', text: ' mundo' });
    }
    if (this.fail) throw this.fail;
    return {
      analysisId: 1,
      dataset,
      question: 'q',
      analysisText: 'Olá mundo',
      aiStatus: 'ok',
      aiError: null,
      aiModel: 'm',
      createdAt: '2026-11-15T17:30:00Z',
    };
  }
}

describe('ResearchStore', () => {
  let fake: FakeBackend;
  let store: ResearchStore;

  beforeEach(() => {
    fake = new FakeBackend();
    TestBed.configureTestingModule({ providers: [{ provide: Backend, useValue: fake }] });
    store = TestBed.inject(ResearchStore);
  });

  it('trata os eventos', async () => {
    const p = store.search('PETR4', [], false);
    expect(store.running()).toBe(true);
    expect(store.dataset()).toEqual(dataset);
    expect(store.analysisText()).toBe('Olá mundo');
    await p;
    expect(fake.stages).toEqual(['collecting']);
    expect(store.running()).toBe(false);
    expect(store.result()?.analysisId).toBe(1);
    expect(store.error()).toBeNull();
  });

  it('não guarda o cancelamento como erro', async () => {
    fake.fail = { code: 'cancelled', message: 'Pesquisa cancelada.' };
    await store.search('PETR4', [], false);
    expect(store.error()).toBeNull();
    expect(store.running()).toBe(false);
  });

  it('guarda outros erros', async () => {
    fake.fail = { code: 'network', message: 'Sem conexão' };
    await store.search('PETR4', [], false);
    expect(store.error()?.code).toBe('network');
  });

  it('guarda o pedido durante a consulta e depois do fim', async () => {
    const pedido = { text: ' Dividendos de PETR4? ', pdfPaths: ['/d/a.pdf'], forceRefresh: true };
    const p = store.search(' Dividendos de PETR4? ', ['/d/a.pdf'], true);
    expect(store.request()).toEqual(pedido);
    await p;
    expect(store.request()).toEqual(pedido);
  });

  for (const [nome, code, sources, mantido] of [
    ['mantém o pedido depois de um erro', 'network', false, true],
    ['descarta o pedido cancelado sem fontes', 'cancelled', false, false],
    ['mantém o pedido cancelado com fontes', 'cancelled', true, true],
  ] as const) {
    it(nome, async () => {
      fake.fail = { code, message: 'x' };
      fake.sources = sources;
      await store.search('PETR4', [], false);
      expect(store.request()).toEqual(mantido ? { text: 'PETR4', pdfPaths: [], forceRefresh: false } : null);
    });
  }

  for (const fim of [null, { code: 'network', message: 'Sem conexão' }, { code: 'cancelled', message: 'x' }]) {
    it(`recarrega o histórico ao fim da consulta (${fim?.code ?? 'sucesso'})`, async () => {
      fake.fail = fim;
      const p = store.search('PETR4', [], false);
      expect(fake.historyCalls).toBe(0);
      await p;
      expect(fake.historyCalls).toBe(1);
    });
  }

  it('guarda a interpretação e as opções, e limpa na consulta seguinte', async () => {
    fake.researchAsset = async (_text, _t, _p, _f, onEvent) => {
      onEvent({ type: 'understood', asset: dataset.asset, searches: ['data', 'news'] });
      onEvent({ type: 'options', tickers: ['PETR3', 'PETR4'] });
      throw { code: 'asset_ambiguous', message: 'Qual destes ativos você quer pesquisar?' };
    };
    await store.search('Petrobras', [], false);
    expect(store.understood()).toEqual({ asset: dataset.asset, searches: ['data', 'news'] });
    expect(store.options()).toEqual(['PETR3', 'PETR4']);
    fake.researchAsset = () => new Promise(() => {});
    void store.search('VALE3', [], false);
    expect(store.understood()).toBeNull();
    expect(store.options()).toEqual([]);
  });
});
