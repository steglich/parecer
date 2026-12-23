import { Component, inject, OnInit, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { ask } from '@tauri-apps/plugin-dialog';
import { Backend } from '../../core/backend';
import { HistoryStore } from '../../core/history-store';
import { AppError, SecretKind, Settings as SettingsModel, SettingsView } from '../../core/models';
import { ResearchStore } from '../../core/research-store';

type Aviso = { tipo: 'ok' | 'erro'; texto: string } | null;

function mensagem(e: unknown): string {
  const erro = e as Partial<AppError> | undefined;
  return erro?.message ?? String(e);
}

@Component({
  imports: [FormsModule],
  selector: 'app-settings',
  styleUrl: './settings.scss',
  templateUrl: './settings.html',
})
export class Settings implements OnInit {
  private readonly backend = inject(Backend);
  private readonly history = inject(HistoryStore);
  protected readonly research = inject(ResearchStore);

  protected readonly form = signal<SettingsModel>({
    aiBaseUrl: '',
    aiModel: '',
    aiTimeoutSecs: 60,
    searchMaxResults: 5,
  });
  protected readonly view = signal<SettingsView | null>(null);
  protected readonly avisoProvedor = signal<Aviso>(null);
  protected readonly avisoDados = signal<Aviso>(null);
  protected readonly avisoChave = signal<Record<SecretKind, Aviso>>({
    ai_api_key: null,
    search_api_key: null,
  });
  protected readonly chave = signal<Record<SecretKind, string>>({
    ai_api_key: '',
    search_api_key: '',
  });

  protected readonly chaves: { kind: SecretKind; rotulo: string }[] = [
    { kind: 'ai_api_key', rotulo: 'Chave da API de IA' },
    { kind: 'search_api_key', rotulo: 'Chave da busca na web (Tavily)' },
  ];

  async ngOnInit(): Promise<void> {
    try {
      this.aplicar(await this.backend.getSettings());
    } catch (e) {
      this.avisoProvedor.set({ tipo: 'erro', texto: mensagem(e) });
    }
  }

  private aplicar(v: SettingsView): void {
    this.view.set(v);
    this.form.set({ ...v.settings });
  }

  protected campo<K extends keyof SettingsModel>(k: K, valor: SettingsModel[K]): void {
    this.form.update((f) => ({ ...f, [k]: valor }));
  }

  protected async salvar(): Promise<void> {
    this.avisoProvedor.set(null);
    try {
      this.aplicar(await this.backend.saveSettings(this.form()));
      this.avisoProvedor.set({ tipo: 'ok', texto: 'Configurações salvas' });
    } catch (e) {
      this.avisoProvedor.set({ tipo: 'erro', texto: mensagem(e) });
    }
  }

  protected async testarConexao(): Promise<void> {
    this.avisoProvedor.set(null);
    try {
      await this.backend.testAiConnection();
      this.avisoProvedor.set({ tipo: 'ok', texto: 'Conexão bem-sucedida' });
    } catch (e) {
      this.avisoProvedor.set({ tipo: 'erro', texto: mensagem(e) });
    }
  }

  protected digitarChave(kind: SecretKind, valor: string): void {
    this.chave.update((c) => ({ ...c, [kind]: valor }));
  }

  private avisarChave(kind: SecretKind, aviso: Aviso): void {
    this.avisoChave.update((a) => ({ ...a, [kind]: aviso }));
  }

  protected async gravarChave(kind: SecretKind): Promise<void> {
    this.avisarChave(kind, null);
    try {
      const v = await this.backend.setSecret(kind, this.chave()[kind]);
      this.view.set(v);
      this.digitarChave(kind, '');
      this.avisarChave(kind, { tipo: 'ok', texto: 'Chave gravada' });
    } catch (e) {
      this.avisarChave(kind, { tipo: 'erro', texto: mensagem(e) });
    }
  }

  protected async removerChave(kind: SecretKind): Promise<void> {
    this.avisarChave(kind, null);
    try {
      this.view.set(await this.backend.deleteSecret(kind));
    } catch (e) {
      this.avisarChave(kind, { tipo: 'erro', texto: mensagem(e) });
    }
  }

  protected async limparDados(): Promise<void> {
    this.avisoDados.set(null);
    const ok = await ask('Apagar o cache e todo o histórico de pesquisas? As configurações e as chaves continuam gravadas.', {
      title: 'Limpar cache e histórico',
      kind: 'warning',
      okLabel: 'Apagar',
      cancelLabel: 'Cancelar',
    });
    if (!ok) return;
    try {
      await this.backend.clearLocalData();
      this.research.reset();
      void this.history.reload();
      this.avisoDados.set({ tipo: 'ok', texto: 'Cache e histórico apagados' });
    } catch (e) {
      this.avisoDados.set({ tipo: 'erro', texto: mensagem(e) });
    }
  }

  protected temChave(kind: SecretKind): boolean {
    const v = this.view();
    return kind === 'ai_api_key' ? !!v?.hasAiKey : !!v?.hasSearchKey;
  }
}
