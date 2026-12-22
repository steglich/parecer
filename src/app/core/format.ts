// Funções puras de formatação para a interface (pt-BR, horário de Brasília).

import { AiStatus, AssetType, SourceKind } from './models';

const TZ = 'America/Sao_Paulo';

function parts(date: Date, withTime: boolean): Record<string, string> {
  const opts: Intl.DateTimeFormatOptions = { timeZone: TZ, day: '2-digit', month: '2-digit', year: 'numeric' };
  if (withTime) {
    Object.assign(opts, { hour: '2-digit', minute: '2-digit', hourCycle: 'h23' });
  }
  const out: Record<string, string> = {};
  for (const p of new Intl.DateTimeFormat('pt-BR', opts).formatToParts(date)) {
    out[p.type] = p.value;
  }
  return out;
}

/** `dd/MM/aaaa HH:mm` no horário de Brasília. */
export function formatDateTime(iso: string): string {
  const p = parts(new Date(iso), true);
  return `${p['day']}/${p['month']}/${p['year']} ${p['hour']}:${p['minute']}`;
}

/** Data de publicação: `dd/MM/aaaa` quando for uma data válida, senão o texto como veio. */
export function formatPublished(text: string | null): string {
  if (text == null) return '';
  const d = new Date(text);
  if (isNaN(d.getTime())) return text;
  const p = parts(d, false);
  return `${p['day']}/${p['month']}/${p['year']}`;
}

export function fileName(path: string): string {
  return path.split(/[/\\]/).pop() ?? path;
}

export function kindLabel(kind: SourceKind): string {
  return { web: 'Página da web', news: 'Notícia', pdf: 'PDF anexado' }[kind];
}

export function typeLabel(type: AssetType): string {
  return { acao: 'Ação', fii: 'FII', etf: 'ETF', bdr: 'BDR', outro: 'Tipo não identificado' }[type];
}

/** Sem análise por falha ou falta de configuração da IA. */
export function isAiUnavailable(status: AiStatus | null): boolean {
  return status === 'failed' || status === 'not_configured';
}
