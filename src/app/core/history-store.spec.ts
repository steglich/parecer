import { TestBed } from '@angular/core/testing';
import { Backend } from './backend';
import { HistoryStore } from './history-store';
import { HistoryItem } from './models';

const item = (id: number): HistoryItem => ({
  id,
  ticker: 'PETR4',
  assetType: 'acao',
  question: 'q',
  aiStatus: 'ok',
  createdAt: '2026-11-15T17:30:00Z',
  turns: 1,
});

describe('HistoryStore', () => {
  let pending: { resolve: (items: HistoryItem[]) => void; reject: (e: unknown) => void }[];
  let limits: number[];
  let store: HistoryStore;

  beforeEach(() => {
    pending = [];
    limits = [];
    const backend: Partial<Backend> = {
      listHistory: (limit) => {
        limits.push(limit);
        return new Promise((resolve, reject) => pending.push({ resolve, reject }));
      },
    };
    TestBed.configureTestingModule({ providers: [{ provide: Backend, useValue: backend }] });
    store = TestBed.inject(HistoryStore);
  });

  it('carrega a lista', async () => {
    const p = store.reload();
    pending[0].resolve([item(1)]);
    await p;
    expect(limits).toEqual([100]);
    expect(store.items()).toEqual([item(1)]);
    expect(store.error()).toBe('');
  });

  it('guarda o erro do núcleo sem rejeitar', async () => {
    const p = store.reload();
    pending[0].reject({ code: 'db', message: 'Falha no banco.' });
    await p;
    expect(store.items()).toBeNull();
    expect(store.error()).toBe('Falha no banco.');
  });

  it('vale a última recarga pedida, mesmo terminando antes', async () => {
    const primeira = store.reload();
    const segunda = store.reload();
    pending[1].resolve([item(2)]);
    pending[0].resolve([item(1)]);
    await Promise.all([primeira, segunda]);
    expect(store.items()).toEqual([item(2)]);

    const terceira = store.reload();
    const quarta = store.reload();
    expect(store.items()).toEqual([item(2)]);
    pending[3].resolve([item(4)]);
    pending[2].reject({ code: 'db', message: 'atrasado' });
    await Promise.all([terceira, quarta]);
    expect(store.items()).toEqual([item(4)]);
    expect(store.error()).toBe('');
  });
});
