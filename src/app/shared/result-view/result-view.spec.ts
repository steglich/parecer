import { TestBed } from '@angular/core/testing';
import { Dataset } from '../../core/models';
import { ResultView } from './result-view';

const dataset: Dataset = {
  asset: { ticker: 'PETR4', assetType: 'acao', typeFromUser: false },
  sources: [],
  gaps: [],
  fromCache: true,
  stale: false,
  oldestCollectedAt: '2026-11-15T17:30:00Z',
  queriedAt: '2026-11-15T17:30:00Z',
  searches: null,
};

describe('ResultView', () => {
  it('mostra cabeçalho, selo de cache e aviso de IA indisponível', async () => {
    const fixture = TestBed.createComponent(ResultView);
    fixture.componentRef.setInput('dataset', dataset);
    fixture.componentRef.setInput('aiStatus', 'not_configured');
    fixture.detectChanges();
    await fixture.whenStable();
    const text = (fixture.nativeElement as HTMLElement).textContent ?? '';
    expect(text).toContain('PETR4 · Ação');
    expect(text).toContain('Dados do cache · coleta mais antiga em 15/11/2026 14:30');
    expect(text).toContain('A análise por IA não está disponível agora. Veja as fontes coletadas no painel Referências.');
    expect(text).toContain('Data de referência: 15/11/2026 14:30');
  });
});
