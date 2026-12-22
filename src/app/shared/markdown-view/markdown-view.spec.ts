import { TestBed } from '@angular/core/testing';
import { MarkdownView, renderMarkdown } from './markdown-view';

describe('MarkdownView', () => {
  it('converte e remove script', () => {
    const html = renderMarkdown('**oi** [1] <script>alert(1)</script>');
    expect(html).toContain('<strong>oi</strong>');
    expect(html).toContain('[1]');
    expect(html).not.toContain('<script');
  });

  it('renderiza no componente', async () => {
    const fixture = TestBed.createComponent(MarkdownView);
    fixture.componentRef.setInput('text', '**oi** [1] <script>alert(1)</script>');
    fixture.detectChanges();
    await fixture.whenStable();
    const inner = (fixture.nativeElement as HTMLElement).innerHTML;
    expect(inner).toContain('<strong>oi</strong>');
    expect(inner).not.toContain('<script');
  });

  it('aplica os estilos ao HTML inserido', async () => {
    const fixture = TestBed.createComponent(MarkdownView);
    fixture.componentRef.setInput('text', '| a |\n| - |\n| 1 |');
    fixture.detectChanges();
    await fixture.whenStable();
    const table = (fixture.nativeElement as HTMLElement).querySelector('table')!;
    expect(getComputedStyle(table).borderCollapse).toBe('collapse');
  });

  it('dá rolagem própria às tabelas', async () => {
    const fixture = TestBed.createComponent(MarkdownView);
    fixture.componentRef.setInput('text', '| a |\n| - |\n| 1 |');
    fixture.detectChanges();
    await fixture.whenStable();
    const el = fixture.nativeElement as HTMLElement;
    const table = getComputedStyle(el.querySelector('table')!);
    expect(table.display).toBe('block');
    expect(table.overflowX).toBe('auto');
    expect(getComputedStyle(el.querySelector('td')!).overflowWrap).toBe('break-word');
  });
});
