import { Component, inject, OnInit } from '@angular/core';
import { RouterOutlet } from '@angular/router';
import { Backend } from './core/backend';
import { HistoryStore } from './core/history-store';
import { SideMenu } from './shared/side-menu/side-menu';

@Component({
  imports: [RouterOutlet, SideMenu],
  selector: 'app-root',
  styleUrl: './app.scss',
  templateUrl: './app.html',
})
export class App implements OnInit {
  private readonly backend = inject(Backend);
  private readonly history = inject(HistoryStore);

  ngOnInit(): void {
    // Marca o fim da abertura (medição de desempenho, design D18).
    this.backend.appReady().catch(() => undefined);
    void this.history.reload();
  }
}
