import { Component, inject, OnInit } from '@angular/core';
import { RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';
import { Backend } from './core/backend';

@Component({
  imports: [RouterOutlet, RouterLink, RouterLinkActive],
  selector: 'app-root',
  styleUrl: './app.scss',
  templateUrl: './app.html',
})
export class App implements OnInit {
  private readonly backend = inject(Backend);

  ngOnInit(): void {
    // Marca o fim da abertura (medição de desempenho, design D18).
    this.backend.appReady().catch(() => undefined);
  }
}
