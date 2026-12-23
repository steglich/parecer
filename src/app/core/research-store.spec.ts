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
  conversations: (number | null)[] = [];
  saved: number | null = 1;
  async listHistory() {
    this.historyCalls++;
    return [];
  }
  async researchAsset(
    _text: string,
    _t: string | null,
    _p: string[],
    _f: boolean,
    conversationId: number | null,
    onEvent: (e: ResearchEvent) => void,
  ): Promise<ResearchResult> {
    this.conversations.push(conversationId);
    onEvent({ type: 'stage', stage: 'collecting' });
    this.stages.push(TestBed.inject(ResearchStore).stage() ?? '');
    if (this.sources) {
      onEvent({ type: 'data', dataset });
      onEvent({ type: 'delta', text: 'Olá' });
      onEvent({ type: 'delta', text: ' mundo' });
    }
    if (this.fail) throw this.fail;
    return {
      analysisId: this.saved,
      conversationId: this.saved,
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

  const textos = () => store.turns().map((t) => t.request.text);
  const last = () => store.turns().at(-1)!;

  it('trata os eventos', async () => {
    const p = store.search('PETR4', [], false);
    expect(store.running()).toBe(true);
    expect(last().dataset).toEqual(dataset);
    expect(last().analysisText).toBe('Olá mundo');
    await p;
    expect(fake.stages).toEqual(['collecting']);
    expect(store.running()).toBe(false);
    expect(last().result?.analysisId).toBe(1);
    expect(store.conversationId()).toBe(1);
    expect(store.error()).toBeNull();
  });

  it('acumula duas perguntas na mesma conversa', async () => {
    await store.search('PETR4', [], false);
    await store.search('e os dividendos?', [], false);
    expect(textos()).toEqual(['PETR4', 'e os dividendos?']);
    expect(fake.conversations).toEqual([null, 1]);
  });

  for (const code of ['network', 'cancelled']) {
    it(`devolve o pedido ao formulário (${code} antes das fontes)`, async () => {
      await store.search('PETR4', [], false);
      fake.fail = { code, message: 'x' };
      fake.sources = false;
      store.text.set('e os dividendos?');
      await store.search('e os dividendos?', ['/d/a.pdf'], true);
      expect(textos()).toEqual(['PETR4']);
      expect([store.text(), store.pdfPaths(), store.forceRefresh()]).toEqual(['e os dividendos?', ['/d/a.pdf'], true]);
      expect(store.error()?.code ?? null).toBe(code === 'network' ? 'network' : null);
    });

    it(`mantém o turno (${code} depois das fontes)`, async () => {
      await store.search('PETR4', [], false);
      fake.fail = { code, message: 'x' };
      store.text.set('e os dividendos?');
      await store.search('e os dividendos?', ['/d/a.pdf'], false);
      expect(textos()).toEqual(['PETR4', 'e os dividendos?']);
      expect(last().error?.code ?? null).toBe(code === 'network' ? 'network' : null);
      expect(store.error()).toBeNull();
      expect(store.text()).toBe('');
      expect(store.pdfPaths()).toEqual([]);
    });
  }

  it('começa outra conversa se a primeira resposta não foi gravada', async () => {
    fake.saved = null;
    await store.search('PETR4', [], false);
    await store.search('VALE3', [], false);
    expect(textos()).toEqual(['VALE3']);
    expect(fake.conversations).toEqual([null, null]);
  });

  it('load retoma a conversa e reset esvazia tudo', async () => {
    const saved = await fake.researchAsset('a', null, [], false, null, () => {});
    store.load([saved]);
    expect(textos()).toEqual(['q']);
    expect(store.conversationId()).toBe(1);
    store.text.set('rascunho');
    store.reset();
    expect(store.turns()).toEqual([]);
    expect(store.conversationId()).toBeNull();
    expect(store.text()).toBe('');
  });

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
    fake.researchAsset = async (_text, _t, _p, _f, _c, onEvent) => {
      onEvent({ type: 'understood', asset: dataset.asset, searches: ['data', 'news'] });
      expect(last().understood).toEqual({ asset: dataset.asset, searches: ['data', 'news'] });
      onEvent({ type: 'options', tickers: ['PETR3', 'PETR4'] });
      throw { code: 'asset_ambiguous', message: 'Qual destes ativos você quer pesquisar?' };
    };
    await store.search('Petrobras', [], false);
    expect(store.turns()).toEqual([]);
    expect(store.failed()?.text).toBe('Petrobras');
    expect(store.options()).toEqual(['PETR3', 'PETR4']);
    fake.researchAsset = () => new Promise(() => {});
    void store.search('VALE3', [], false);
    expect(store.options()).toEqual([]);
    expect(store.failed()).toBeNull();
    expect(store.error()).toBeNull();
  });
});
