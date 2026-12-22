import { Component, effect, ElementRef, inject, input, OnDestroy, signal, ViewEncapsulation } from '@angular/core';
import { DomSanitizer, SafeHtml } from '@angular/platform-browser';
import { openUrl } from '@tauri-apps/plugin-opener';
import DOMPurify from 'dompurify';
import { marked } from 'marked';

const MIN_INTERVAL_MS = 100;

/** Converte Markdown em HTML limpo. Durante o streaming, reconverte no máximo a cada 100 ms. */
export function renderMarkdown(text: string): string {
  return DOMPurify.sanitize(marked.parse(text, { async: false }));
}

@Component({
  imports: [],
  selector: 'app-markdown-view',
  styleUrl: './markdown-view.scss',
  templateUrl: './markdown-view.html',
  host: { '(click)': 'onClick($event)' },
  // O HTML entra por innerHTML e não recebe o atributo de encapsulamento.
  encapsulation: ViewEncapsulation.None,
})
export class MarkdownView implements OnDestroy {
  readonly text = input('');

  private readonly sanitizer = inject(DomSanitizer);
  protected readonly html = signal<SafeHtml>('');
  private lastRender = 0;
  private timer: ReturnType<typeof setTimeout> | null = null;

  constructor() {
    effect(() => {
      this.text();
      this.schedule();
    });
  }

  private schedule(): void {
    if (this.timer) return;
    const wait = MIN_INTERVAL_MS - (Date.now() - this.lastRender);
    if (wait <= 0) {
      this.render();
    } else {
      this.timer = setTimeout(() => {
        this.timer = null;
        this.render();
      }, wait);
    }
  }

  private render(): void {
    this.lastRender = Date.now();
    // O HTML já passou pelo DOMPurify.
    this.html.set(this.sanitizer.bypassSecurityTrustHtml(renderMarkdown(this.text())));
  }

  protected onClick(event: MouseEvent): void {
    const a = (event.target as HTMLElement | null)?.closest('a');
    if (!a) return;
    event.preventDefault();
    const href = a.getAttribute('href');
    if (href) void openUrl(href);
  }

  ngOnDestroy(): void {
    if (this.timer) clearTimeout(this.timer);
  }
}
