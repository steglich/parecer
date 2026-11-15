import { Injectable } from '@angular/core';
import { invoke } from '@tauri-apps/api/core';
import { SecretKind, Settings, SettingsView } from './models';

/** Único ponto da interface que conversa com o núcleo via IPC. */
@Injectable({ providedIn: 'root' })
export class Backend {
  getSettings(): Promise<SettingsView> {
    return invoke<SettingsView>('get_settings');
  }

  saveSettings(settings: Settings): Promise<SettingsView> {
    return invoke<SettingsView>('save_settings', { settings });
  }

  setSecret(kind: SecretKind, value: string): Promise<SettingsView> {
    return invoke<SettingsView>('set_secret', { kind, value });
  }

  deleteSecret(kind: SecretKind): Promise<SettingsView> {
    return invoke<SettingsView>('delete_secret', { kind });
  }

  testAiConnection(): Promise<void> {
    return invoke<void>('test_ai_connection');
  }
}
