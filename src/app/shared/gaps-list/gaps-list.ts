import { Component, input } from '@angular/core';
import { Gap } from '../../core/models';

@Component({
  imports: [],
  selector: 'app-gaps-list',
  styleUrl: './gaps-list.scss',
  templateUrl: './gaps-list.html',
})
export class GapsList {
  readonly gaps = input<Gap[]>([]);
}
