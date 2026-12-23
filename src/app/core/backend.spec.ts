import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { Backend } from './backend';

describe('Backend', () => {
  afterEach(() => clearMocks());

  it('envia os argumentos de research_asset', async () => {
    const calls: [string, Record<string, unknown>][] = [];
    mockIPC((cmd, args) => void calls.push([cmd, args as Record<string, unknown>]));
    await new Backend().researchAsset('dividendos da Petrobras', 'PETR4', ['/d/a.pdf'], true, () => {});
    const [cmd, args] = calls[0];
    expect(cmd).toBe('research_asset');
    expect(Object.keys(args).sort()).toEqual(['forceRefresh', 'onEvent', 'pdfPaths', 'text', 'ticker']);
    expect(args).toMatchObject({
      text: 'dividendos da Petrobras',
      ticker: 'PETR4',
      pdfPaths: ['/d/a.pdf'],
      forceRefresh: true,
    });
  });
});
