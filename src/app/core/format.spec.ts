import { fileName, formatDateTime, formatPublished, isAiUnavailable, kindLabel, typeLabel } from './format';

describe('format', () => {
  it('formatDateTime', () => {
    expect(formatDateTime('2026-11-15T17:30:00Z')).toBe('15/11/2026 14:30');
  });

  it('formatPublished', () => {
    expect(formatPublished('Mon, 09 Nov 2026 12:00:00 GMT')).toBe('09/11/2026');
    expect(formatPublished('semana passada')).toBe('semana passada');
    expect(formatPublished(null)).toBe('');
  });

  it('fileName', () => {
    expect(fileName('/home/u/docs/relatorio.pdf')).toBe('relatorio.pdf');
    expect(fileName('C:\\docs\\relatorio.pdf')).toBe('relatorio.pdf');
  });

  it('IA indisponível', () => {
    expect((['failed', 'not_configured'] as const).map(isAiUnavailable)).toEqual([true, true]);
    expect((['ok', 'partial', 'cancelled', null] as const).map(isAiUnavailable)).toEqual([false, false, false, false]);
  });

  it('rótulos', () => {
    expect(kindLabel('pdf')).toBe('PDF anexado');
    expect(typeLabel('outro')).toBe('Tipo não identificado');
  });
});
