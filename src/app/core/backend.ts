import { Injectable } from '@angular/core';
import { Channel, invoke } from '@tauri-apps/api/core';
import {
  AssetType,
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
    ticker: string,
    assetType: AssetType | null,
    question: string,
    pdfPaths: string[],
    forceRefresh: boolean,
    onEvent: (event: ResearchEvent) => void,
  ): Promise<ResearchResult> {
    const channel = new Channel<ResearchEvent>();
    channel.onmessage = onEvent;
    return invoke<ResearchResult>('research_asset', {
      ticker,
      assetType,
      question,
      pdfPaths,
      forceRefresh,
      onEvent: channel,
    });
  }

  cancelResearch(): Promise<void> {
    return invoke<void>('cancel_research');
  }

  listHistory(limit: number): Promise<HistoryItem[]> {
    return invoke<HistoryItem[]>('list_history', { limit });
  }

  getHistoryItem(id: number): Promise<ResearchResult> {
    return invoke<ResearchResult>('get_history_item', { id });
  }

  clearLocalData(): Promise<void> {
    return invoke<void>('clear_local_data');
  }
}
