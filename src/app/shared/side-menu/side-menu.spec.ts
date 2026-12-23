import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { Backend } from '../../core/backend';
import { HistoryStore } from '../../core/history-store';
import { HistoryItem } from '../../core/models';
import { SideMenu } from './side-menu';

const items = (n: number): HistoryItem[] =>
  Array.from({ length: n }, (_, i) => ({
    id: n - i,
    ticker: `ATIVO${n - i}`,
    assetType: 'acao',
    question: `Pergunta ${n - i}`,
    aiStatus: 'ok',
    createdAt: '2026-11-15T17:30:00Z',
    turns: 1,
  }));

async function render(listHistory: Backend['listHistory']): Promise<HTMLElement> {
  TestBed.configureTestingModule({
    imports: [SideMenu],
    providers: [provideRouter([]), { provide: Backend, useValue: { listHistory } }],
  });
  const fixture = TestBed.createComponent(SideMenu);
  await TestBed.inject(HistoryStore).reload();
  fixture.detectChanges();
  await fixture.whenStable();
  return fixture.nativeElement as HTMLElement;
}

const menu = (el: HTMLElement) =>
  [...el.querySelectorAll('a.item')].map((a) => [a.textContent?.trim(), a.getAttribute('href')]);

const itensDoMenu = [
  ['Pesquisa', '/'],
  ['Histórico', '/historico'],
  ['Configurações', '/configuracoes'],
];

describe('SideMenu', () => {
  it('mostra os três itens, cada um com um ícone escondido do leitor de tela', async () => {
    const el = await render(async () => []);
    expect(menu(el)).toEqual(itensDoMenu);
    expect(el.querySelectorAll('a.item svg[aria-hidden="true"]').length).toBe(3);
  });

  it('mostra só as 20 primeiras pesquisas, na ordem recebida', async () => {
    const el = await render(async () => items(25));
    const links = [...el.querySelectorAll('li a')];
    const esperados = items(25).slice(0, 20);
    expect(links.map((a) => a.querySelector('.codigo')?.textContent)).toEqual(esperados.map((i) => i.ticker));
    expect(links.map((a) => a.getAttribute('href'))).toEqual(esperados.map((i) => `/historico/${i.id}`));
    expect(links[0].getAttribute('title')).toBe('Pergunta 25');
    expect(links[0].textContent).toContain('15/11/2026 14:30');
  });

  it('leva a conversa continuada ao topo, sem repetir', async () => {
    let list = items(3);
    const el = await render(async () => list);
    const [a, b, c] = list;
    list = [{ ...c, turns: 2 }, a, b];
    await TestBed.inject(HistoryStore).reload();
    await new Promise((r) => setTimeout(r));
    const codigos = [...el.querySelectorAll('li a .codigo')].map((x) => x.textContent);
    expect(codigos).toEqual([c.ticker, a.ticker, b.ticker]);
  });

  it('avisa da lista vazia', async () => {
    expect((await render(async () => [])).textContent).toContain('Nenhuma pesquisa ainda');
  });

  it('mostra o erro e mantém os itens do menu', async () => {
    const el = await render(async () => Promise.reject({ code: 'db', message: 'Falha no banco.' }));
    expect(el.querySelector('[role="alert"]')?.textContent).toContain('Falha no banco.');
    expect(el.textContent).not.toContain('Nenhuma pesquisa ainda');
    expect(menu(el)).toEqual(itensDoMenu);
  });
});
