import { TestBed } from '@angular/core/testing';
import { GapsList } from './gaps-list';

describe('GapsList', () => {
  it('oculta com lista vazia', async () => {
    const fixture = TestBed.createComponent(GapsList);
    fixture.componentRef.setInput('gaps', []);
    fixture.detectChanges();
    await fixture.whenStable();
    expect((fixture.nativeElement as HTMLElement).textContent).not.toContain('Não foi possível coletar');
  });

  it('mostra as lacunas', async () => {
    const fixture = TestBed.createComponent(GapsList);
    fixture.componentRef.setInput('gaps', [{ label: 'Notícias', reason: 'falhou' }]);
    fixture.detectChanges();
    await fixture.whenStable();
    const text = (fixture.nativeElement as HTMLElement).textContent ?? '';
    expect(text).toContain('Não foi possível coletar');
    expect(text).toContain('Notícias: falhou');
  });
});
