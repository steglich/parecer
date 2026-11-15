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
});
