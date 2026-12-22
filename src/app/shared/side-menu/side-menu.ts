import { Component, computed, inject } from '@angular/core';
import { RouterLink, RouterLinkActive } from '@angular/router';
import { formatDateTime } from '../../core/format';
import { HistoryStore } from '../../core/history-store';

const MAX_RECENT = 20;

@Component({
  imports: [RouterLink, RouterLinkActive],
  selector: 'app-side-menu',
  styleUrl: './side-menu.scss',
  templateUrl: './side-menu.html',
})
export class SideMenu {
  private readonly store = inject(HistoryStore);

  protected readonly error = this.store.error;
  protected readonly recent = computed(() => this.store.items()?.slice(0, MAX_RECENT) ?? null);
  protected readonly formatDateTime = formatDateTime;
}
