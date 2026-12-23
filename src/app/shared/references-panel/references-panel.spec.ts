import { ComponentFixture, TestBed } from '@angular/core/testing';
import { SourceDoc } from '../../core/models';
import { ReferencesPanel } from './references-panel';

const KEY = 'parecer.referencias';

const sources = (n: number): SourceDoc[] =>
  Array.from({ length: n }, (_, i) => ({
    id: i + 1,
    kind: 'web',
    title: `Fonte ${i + 1}`,
    url: 'https://exemplo.com/a',
    publisher: 'exemplo.com',
    publishedAt: null,
    excerpt: 'trecho',
    collectedAt: '2026-11-15T17:30:00Z',
  }));

async function render(forceOpen = false) {
  const fixture: ComponentFixture<ReferencesPanel> = TestBed.createComponent(ReferencesPanel);
  const set = async (name: string, value: unknown) => {
    fixture.componentRef.setInput(name, value);
    fixture.detectChanges();
    await fixture.whenStable();
  };
  await set('sources', sources(6));
  await set('forceOpen', forceOpen);
  const el = fixture.nativeElement as HTMLElement;
  const button = () => el.querySelector('button')!;
  const list = () => el.querySelector<HTMLElement>('.lista')!;
  const expanded = () => button().getAttribute('aria-expanded') === 'true';
  const click = async () => {
    button().click();
    fixture.detectChanges();
    await fixture.whenStable();
  };
  return { el, set, button, list, expanded, click };
}

describe('ReferencesPanel', () => {
  beforeEach(() => localStorage.clear());

  it('mostra a quantidade e começa aberto', async () => {
    const ui = await render();
    expect(ui.el.querySelector('.quantidade')?.textContent).toBe('6');
    expect(ui.el.querySelector('h2')?.textContent).toBe('Referências');
    expect(ui.expanded()).toBe(true);
    expect(ui.list().hidden).toBe(false);
    expect(ui.button().getAttribute('aria-controls')).toBe(ui.list().id);
  });

  it('esconde e mostra com o mesmo botão, sem perder o foco', async () => {
    const ui = await render();
    const button = ui.button();
    button.focus();

    await ui.click();
    expect(ui.button()).toBe(button);
    expect(document.activeElement).toBe(button);
    expect(ui.expanded()).toBe(false);
    expect(ui.list().hidden).toBe(true);
    expect(getComputedStyle(ui.list()).display).toBe('none');
    expect(button.getAttribute('aria-label')).toBe('Mostrar referências');
    expect(button.title).toBe('Mostrar referências');
    expect(ui.el.querySelector('h2')).toBeNull();
    expect(ui.el.querySelector('.quantidade')?.textContent).toBe('6');
    expect(localStorage.getItem(KEY)).toBe('escondido');

    await ui.click();
    expect(document.activeElement).toBe(button);
    expect(ui.expanded()).toBe(true);
    expect(ui.list().hidden).toBe(false);
    expect(button.getAttribute('aria-label')).toBe('Esconder referências');
    expect(localStorage.getItem(KEY)).toBe('aberto');
  });

  it('abre à força sem gravar', async () => {
    localStorage.setItem(KEY, 'escondido');
    const ui = await render(true);
    expect(ui.expanded()).toBe(true);
    expect(localStorage.getItem(KEY)).toBe('escondido');
  });

  for (const stored of ['escondido', 'aberto']) {
    it(`esconde durante a abertura forçada com preferência "${stored}"`, async () => {
      localStorage.setItem(KEY, stored);
      const setItem = vi.spyOn(Storage.prototype, 'setItem');
      const ui = await render(true);
      await ui.click();
      expect(ui.expanded()).toBe(false);
      expect(localStorage.getItem(KEY)).toBe('escondido');
      expect(setItem).toHaveBeenCalledTimes(stored === 'aberto' ? 1 : 0);
      setItem.mockRestore();
    });
  }

  it('reabre a cada pedido, sem gravar, e mostra a pergunta', async () => {
    localStorage.setItem(KEY, 'escondido');
    const ui = await render();
    await ui.set('label', 'Pergunta 1 de 2');
    await ui.set('request', { index: 0 });
    expect(ui.expanded()).toBe(true);
    expect(ui.el.querySelector('.posicao')?.textContent).toBe('Pergunta 1 de 2');
    await ui.click();
    expect(ui.expanded()).toBe(false);
    await ui.set('request', { index: 0 });
    expect(ui.expanded()).toBe(true);
    expect(localStorage.getItem(KEY)).toBe('escondido');
  });

  it('volta ao normal quando as fontes ou a abertura forçada mudam', async () => {
    localStorage.setItem(KEY, 'escondido');
    const ui = await render(true);
    await ui.click();
    await ui.set('sources', sources(2));
    expect(ui.expanded()).toBe(true);
    await ui.click();
    await ui.set('forceOpen', false);
    expect(ui.expanded()).toBe(false);
    await ui.set('forceOpen', true);
    expect(ui.expanded()).toBe(true);
  });
});
