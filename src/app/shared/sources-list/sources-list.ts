import { Component, input } from '@angular/core';
import { openUrl } from '@tauri-apps/plugin-opener';
import { formatDateTime, formatPublished, kindLabel } from '../../core/format';
import { SourceDoc } from '../../core/models';

@Component({
  imports: [],
  selector: 'app-sources-list',
  styleUrl: './sources-list.scss',
  templateUrl: './sources-list.html',
})
export class SourcesList {
  readonly sources = input<SourceDoc[]>([]);

  protected readonly kindLabel = kindLabel;
  protected readonly formatDateTime = formatDateTime;
  protected readonly formatPublished = formatPublished;

  protected open(event: Event, url: string): void {
    event.preventDefault();
    void openUrl(url);
  }
}
