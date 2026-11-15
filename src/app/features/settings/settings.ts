import { Component, inject, signal } from '@angular/core';
import { Backend } from '../../core/backend';

@Component({
  imports: [],
  selector: 'app-settings',
  styleUrl: './settings.scss',
  templateUrl: './settings.html',
})
export class Settings {
  private readonly backend = inject(Backend);
  protected readonly resposta = signal('');

  // Bloco temporário de diagnóstico da ponte IPC (fase 1).
  protected async testarIpc(): Promise<void> {
    try {
      this.resposta.set(await this.backend.ping('olá'));
    } catch (e) {
      const erro = e as { message?: string };
      this.resposta.set(`Erro: ${erro?.message ?? String(e)}`);
    }
  }
}
