import { Injectable } from '@angular/core';
import { Channel, invoke } from '@tauri-apps/api/core';
import {
  HistoryItem,
  ResearchEvent,
  ResearchResult,
  SecretKind,
  Settings,
  SettingsView,
} from './models';

/** Único ponto da interface que conversa com o núcleo via IPC. */
@Injectable({ providedIn: 'root' })
export class Backend {
  appReady(): Promise<void> {
    return invoke<void>('app_ready');
  }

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

  researchAsset(
    text: string,
    ticker: string | null,
    pdfPaths: string[],
    forceRefresh: boolean,
    conversationId: number | null,
    onEvent: (event: ResearchEvent) => void,
  ): Promise<ResearchResult> {
    const channel = new Channel<ResearchEvent>();
    channel.onmessage = onEvent;
    return invoke<ResearchResult>('research_asset', {
      text,
      ticker,
      pdfPaths,
      forceRefresh,
      conversationId,
      onEvent: channel,
    });
  }

  cancelResearch(): Promise<void> {
    return invoke<void>('cancel_research');
  }

  listHistory(limit: number): Promise<HistoryItem[]> {
    return invoke<HistoryItem[]>('list_history', { limit });
  }

  getConversation(id: number): Promise<ResearchResult[]> {
    return invoke<ResearchResult[]>('get_conversation', { id });
  }

  clearLocalData(): Promise<void> {
    return invoke<void>('clear_local_data');
  }
}
