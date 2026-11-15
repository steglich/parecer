import { TestBed } from '@angular/core/testing';
import { SourceDoc } from '../../core/models';
import { SourcesList } from './sources-list';

function doc(over: Partial<SourceDoc>): SourceDoc {
  return {
    id: 1,
    kind: 'web',
    title: 'Título da página',
    url: 'https://exemplo.com/a',
    publisher: 'exemplo.com',
    publishedAt: null,
    excerpt: 'trecho',
    collectedAt: '2026-11-15T17:30:00Z',
    ...over,
  };
}

async function render(sources: SourceDoc[]): Promise<HTMLElement> {
  const fixture = TestBed.createComponent(SourcesList);
  fixture.componentRef.setInput('sources', sources);
  fixture.detectChanges();
  await fixture.whenStable();
  return fixture.nativeElement as HTMLElement;
}

describe('SourcesList', () => {
  it('fonte web', async () => {
    const el = await render([doc({})]);
    const text = el.textContent ?? '';
    expect(text).toContain('[1]');
    expect(text).toContain('Página da web');
    expect(text).toContain('exemplo.com');
    expect(text).toContain('Coletado em 15/11/2026 14:30');
    expect(el.querySelector('a.titulo')?.textContent).toContain('Título da página');
  });

  it('fonte pdf sem link', async () => {
    const el = await render([doc({ kind: 'pdf', title: 'relatorio.pdf', url: 'relatorio.pdf', publisher: 'PDF anexado' })]);
    expect(el.textContent).toContain('PDF anexado');
    expect(el.textContent).toContain('relatorio.pdf');
    expect(el.querySelector('a')).toBeNull();
  });

  it('trecho como texto literal', async () => {
    const el = await render([doc({ excerpt: '<b>x</b>' })]);
    expect(el.querySelector('pre b')).toBeNull();
    expect(el.querySelector('pre')?.textContent).toBe('<b>x</b>');
  });
});
