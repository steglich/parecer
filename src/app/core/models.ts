// Espelho de src-tauri/src/models.rs. Mesmos nomes de campo, em camelCase.

export type AssetType = 'acao' | 'fii' | 'etf' | 'bdr' | 'outro';

export interface AssetInfo {
  ticker: string;
  assetType: AssetType;
  typeFromUser: boolean;
}

export type SourceKind = 'web' | 'news' | 'pdf';

export interface SourceDoc {
  id: number;
  kind: SourceKind;
  title: string;
  url: string;
  publisher: string;
  publishedAt: string | null;
  excerpt: string;
  collectedAt: string;
}

export interface Gap {
  label: string;
  reason: string;
}

export type SectionKind = 'data' | 'news';

export interface SectionData {
  docs: SourceDoc[];
  collectedAt: string;
}

export type SearchKind = 'data' | 'news' | 'question';

export interface Dataset {
  asset: AssetInfo;
  sources: SourceDoc[];
  gaps: Gap[];
  fromCache: boolean;
  stale: boolean;
  oldestCollectedAt: string;
  queriedAt: string;
  /** null em pesquisas gravadas antes da escolha das buscas. */
  searches: SearchKind[] | null;
}

export type AiStatus = 'ok' | 'partial' | 'failed' | 'cancelled' | 'not_configured';

export interface AppError {
  code: string;
  message: string;
}

export interface ResearchResult {
  /** null quando a gravação no histórico falhou. */
  analysisId: number | null;
  /** null só quando a gravação da primeira resposta falhou. */
  conversationId: number | null;
  dataset: Dataset;
  question: string;
  analysisText: string;
  aiStatus: AiStatus;
  aiError: AppError | null;
  aiModel: string;
  createdAt: string;
}

export interface HistoryItem {
  /** Identificador da conversa. */
  id: number;
  ticker: string;
  assetType: AssetType;
  question: string;
  aiStatus: AiStatus;
  createdAt: string;
  /** Quantidade de perguntas da conversa. */
  turns: number;
}

export interface Settings {
  aiBaseUrl: string;
  aiModel: string;
  aiTimeoutSecs: number;
  searchMaxResults: number;
}

export interface SettingsView {
  settings: Settings;
  hasAiKey: boolean;
  hasSearchKey: boolean;
  vaultAvailable: boolean;
}

export type SecretKind = 'ai_api_key' | 'search_api_key';

export type Stage = 'interpreting' | 'cache' | 'collecting' | 'reading_pdfs' | 'analyzing';

export type ResearchEvent =
  | { type: 'stage'; stage: Stage }
  | { type: 'understood'; asset: AssetInfo; searches: SearchKind[] }
  | { type: 'options'; tickers: string[] }
  | { type: 'data'; dataset: Dataset }
  | { type: 'delta'; text: string };
