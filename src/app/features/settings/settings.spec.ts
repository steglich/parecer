import { ComponentFixture, TestBed } from '@angular/core/testing';
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { Backend } from '../../core/backend';
import { SettingsView } from '../../core/models';
import { ResearchStore } from '../../core/research-store';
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
    providers: [{ provide: Backend, useValue: { getSettings: async () => view, listHistory: async () => [], ...backend } }],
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
  afterEach(() => clearMocks());

  it('tem um só h1, no cabeçalho', async () => {
    const { el } = await render();
    expect(el.querySelectorAll('h1').length).toBe(1);
    expect(el.querySelector('.pagina-cabecalho h1')?.textContent).toBe('Configurações');
  });

  for (const resposta of ['Apagar', 'Cancelar']) {
    it(`limpeza com a resposta "${resposta}"`, async () => {
      mockIPC((cmd) => (cmd === 'plugin:dialog|message' ? resposta : undefined));
      const chamadas: string[] = [];
      const { fixture, el } = await render({
        clearLocalData: async () => void chamadas.push('clearLocalData'),
        listHistory: async () => (chamadas.push('listHistory'), []),
      });
      const research = TestBed.inject(ResearchStore);
      research.conversationId.set(1);
      research.text.set('rascunho');
      [...el.querySelectorAll('button')].find((b) => b.textContent?.trim() === 'Limpar cache e histórico')!.click();
      await settle(fixture);
      expect(research.conversationId()).toBe(resposta === 'Apagar' ? null : 1);
      expect(research.text()).toBe(resposta === 'Apagar' ? '' : 'rascunho');
      expect(chamadas).toEqual(resposta === 'Apagar' ? ['clearLocalData', 'listHistory'] : []);
    });
  }

  it('não deixa limpar durante uma consulta', async () => {
    const { fixture, el } = await render();
    TestBed.inject(ResearchStore).running.set(true);
    await settle(fixture);
    const botao = [...el.querySelectorAll('button')].find((b) => b.textContent?.trim() === 'Limpar cache e histórico')!;
    expect(botao.disabled).toBe(true);
  });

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
