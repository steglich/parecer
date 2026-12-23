import { TestBed } from '@angular/core/testing';
import { AssetInfo, SearchKind } from '../../core/models';
import { RequestBubble } from './request-bubble';

const asset: AssetInfo = { ticker: 'PETR4', assetType: 'acao', typeFromUser: false };

async function render(text: string, info?: AssetInfo, searches?: SearchKind[] | null) {
  const fixture = TestBed.createComponent(RequestBubble);
  fixture.componentRef.setInput('text', text);
  fixture.componentRef.setInput('asset', info);
  fixture.componentRef.setInput('searches', searches);
  await fixture.whenStable();
  return fixture.nativeElement as HTMLElement;
}

describe('RequestBubble', () => {
  it('mostra só o texto, sem espaços sobrando, antes da interpretação', async () => {
    const el = await render('  Como estão os dividendos?  ');
    expect(el.querySelector('.pergunta')?.textContent).toBe('Como estão os dividendos?');
    expect(el.querySelector('.ativo')).toBeNull();
  });

  for (const [searches, esperado] of [
    [['data'], 'PETR4 · Ação · dados'],
    [['data', 'news'], 'PETR4 · Ação · dados e notícias'],
    [['data', 'news', 'question'], 'PETR4 · Ação · dados, notícias e pergunta'],
    [[], 'PETR4 · Ação'],
    [null, 'PETR4 · Ação'],
  ] as [SearchKind[] | null, string][]) {
    it(`mostra "${esperado}" com as buscas ${JSON.stringify(searches)}`, async () => {
      const el = await render('x', asset, searches);
      expect(el.querySelector('.ativo')?.textContent).toBe(esperado);
    });
  }

  it('exibe marcação como texto literal', async () => {
    const el = await render('<b>x</b>');
    expect(el.querySelector('.pergunta')?.textContent).toBe('<b>x</b>');
    expect(el.querySelector('b')).toBeNull();
  });
});
