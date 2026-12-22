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
};

class FakeBackend {
  stages: string[] = [];
  fail: unknown = null;
  historyCalls = 0;
  async listHistory() {
    this.historyCalls++;
    return [];
  }
  async researchAsset(
    _t: string,
    _a: unknown,
    _q: string,
    _p: string[],
    _f: boolean,
    onEvent: (e: ResearchEvent) => void,
  ): Promise<ResearchResult> {
    onEvent({ type: 'stage', stage: 'collecting' });
    this.stages.push(TestBed.inject(ResearchStore).stage() ?? '');
    onEvent({ type: 'data', dataset });
    onEvent({ type: 'delta', text: 'Olá' });
    onEvent({ type: 'delta', text: ' mundo' });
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
    const p = store.search('PETR4', null, '', [], false);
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
    await store.search('PETR4', null, '', [], false);
    expect(store.error()).toBeNull();
    expect(store.running()).toBe(false);
  });

  it('guarda outros erros', async () => {
    fake.fail = { code: 'network', message: 'Sem conexão' };
    await store.search('PETR4', null, '', [], false);
    expect(store.error()?.code).toBe('network');
  });

  for (const fim of [null, { code: 'network', message: 'Sem conexão' }, { code: 'cancelled', message: 'x' }]) {
    it(`recarrega o histórico ao fim da consulta (${fim?.code ?? 'sucesso'})`, async () => {
      fake.fail = fim;
      const p = store.search('PETR4', null, '', [], false);
      expect(fake.historyCalls).toBe(0);
      await p;
      expect(fake.historyCalls).toBe(1);
    });
  }
});
