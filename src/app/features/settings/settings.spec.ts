import { ComponentFixture, TestBed } from '@angular/core/testing';
import { Backend } from '../../core/backend';
import { SettingsView } from '../../core/models';
import { Settings } from './settings';

const view: SettingsView = {
  settings: { aiBaseUrl: 'https://api.exemplo.com/v1', aiModel: 'm', aiTimeoutSecs: 60, searchMaxResults: 5 },
  hasAiKey: false,
  hasSearchKey: false,
  vaultAvailable: true,
};

async function settle(fixture: ComponentFixture<Settings>): Promise<void> {
  await new Promise((r) => setTimeout(r));
  fixture.detectChanges();
  await fixture.whenStable();
}

async function render(backend: Partial<Backend> = {}) {
  TestBed.configureTestingModule({
    imports: [Settings],
    providers: [{ provide: Backend, useValue: { getSettings: async () => view, ...backend } }],
  });
  const fixture = TestBed.createComponent(Settings);
  await settle(fixture);
  const el = fixture.nativeElement as HTMLElement;
  const input = () => el.querySelector<HTMLInputElement>('input[type="password"]')!;
  const gravar = async (valor: string) => {
    input().value = valor;
    input().dispatchEvent(new Event('input'));
    await settle(fixture);
    [...el.querySelectorAll('button')].find((b) => b.textContent?.trim() === 'Gravar chave')!.click();
    await settle(fixture);
  };
  return { fixture, el, input, gravar };
}

const cofre = 'Cofre do sistema indisponível. A chave vale só até fechar o aplicativo.';

describe('Settings', () => {
  it('should create', async () => {
    expect((await render()).fixture.componentInstance).toBeTruthy();
  });

  it('avisa do cofre ao abrir, sem chave gravada', async () => {
    const { el } = await render({ getSettings: async () => ({ ...view, vaultAvailable: false }) });
    expect(el.querySelector('[role="alert"]')?.textContent).toContain(cofre);
    expect(el.textContent).toContain('Nenhuma chave gravada');
  });

  it('sem aviso com o cofre disponível', async () => {
    expect((await render()).el.textContent).not.toContain(cofre);
  });

  it('mostra a mensagem de chave vazia', async () => {
    const { el, gravar } = await render({
      setSecret: async () => Promise.reject({ code: 'empty_secret', message: 'Digite a chave antes de gravar.' }),
    });
    await gravar('   ');
    expect(el.querySelector('[role="alert"]')?.textContent).toContain('Digite a chave antes de gravar.');
  });

  it('esvazia o campo depois de gravar', async () => {
    const { el, input, gravar } = await render({ setSecret: async () => ({ ...view, hasAiKey: true }) });
    await gravar('chave-falsa');
    expect(input().value).toBe('');
    expect(el.textContent).toContain('Chave gravada');
  });
});
