import { TestBed } from '@angular/core/testing';
import { PanelPreference } from './panel-preference';

describe('PanelPreference', () => {
  beforeEach(() => localStorage.clear());
  afterEach(() => vi.unstubAllGlobals());

  it('começa aberto', () => {
    expect(TestBed.inject(PanelPreference).open()).toBe(true);
  });

  it('uma nova instância lê a escolha gravada', () => {
    TestBed.inject(PanelPreference).setOpen(false);
    expect(localStorage.getItem('parecer.referencias')).toBe('escondido');
    TestBed.resetTestingModule();
    expect(TestBed.inject(PanelPreference).open()).toBe(false);
  });

  it('funciona quando o localStorage lança erro', () => {
    const fail = () => {
      throw new Error('indisponível');
    };
    vi.stubGlobal('localStorage', { getItem: fail, setItem: fail });
    const preference = TestBed.inject(PanelPreference);
    expect(preference.open()).toBe(true);
    preference.setOpen(false);
    expect(preference.open()).toBe(false);
  });
});
