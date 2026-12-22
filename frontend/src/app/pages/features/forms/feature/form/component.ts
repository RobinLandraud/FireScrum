import { Component, computed, inject, input, linkedSignal, output } from '@angular/core';
import { FormField, form, required, submit } from '@angular/forms/signals';
import { toast } from '@spartan-ng/brain/sonner';
import { HlmButtonImports } from '@spartan-ng/helm/button';
import { HlmInputImports } from '@spartan-ng/helm/input';
import { HlmLabelImports } from '@spartan-ng/helm/label';
import { HlmTextareaImports } from '@spartan-ng/helm/textarea';
import { firstValueFrom } from 'rxjs';
import type { FeatureOut } from '../../../../../api/model';
import { FeatureService } from '../../../../../api/feature/feature.service';
import { toastApiError } from '../../../../../services/error';

const EMPTY = { title: '', description: '' };

/** Feature details: creation (with the chosen USs `userStoryIds`), or edit if `feature` is given. */
@Component({
  selector: 'app-feature-form',
  host: { class: 'block' },
  imports: [FormField, HlmButtonImports, HlmInputImports, HlmLabelImports, HlmTextareaImports],
  templateUrl: './template.html',
  styleUrl: './template.scss',
})
export class FeatureForm {
  private api = inject(FeatureService);
  readonly feature = input<FeatureOut | null>(null);
  /** USs to attach on creation (creation only). */
  readonly userStoryIds = input<number[]>([]);
  readonly saved = output();

  /** Field ids, unique per feature (for the `<label for>`). */
  protected idPrefix = computed(() => `feature-${this.feature()?.id ?? 'new'}`);

  private model = linkedSignal(() => {
    const f = this.feature();
    return f ? { title: f.title, description: f.description } : EMPTY;
  });
  protected form = form(this.model, (f) => required(f.title));

  protected save(event: Event) {
    event.preventDefault();
    submit(this.form, async () => {
      const feature = this.feature();
      try {
        if (feature) {
          await firstValueFrom(this.api.updateFeature(feature.id, this.model()));
          toast.success('Feature mise à jour');
        } else {
          await firstValueFrom(this.api.createFeature({ ...this.model(), user_story_ids: this.userStoryIds() }));
        }
        this.saved.emit();
      } catch (err) {
        toastApiError(err);
      }
    });
  }
}
