import { Component, computed } from '@angular/core';
import { HlmButtonImports } from '@spartan-ng/helm/button';
import { HlmCardImports } from '@spartan-ng/helm/card';
import { HlmDialogImports } from '@spartan-ng/helm/dialog';
import { AppProgress } from '../../components/progress/component';
import { listFeaturesResource } from '../../api/feature/feature.service';
import { listUserStoriesResource } from '../../api/user-story/user-story.service';
import { toastOnError } from '../../services/error';
import { featureProgress } from '../../services/progress';
import { FeatureEditor } from './forms/feature/component';

@Component({
  selector: 'app-features-page',
  imports: [HlmButtonImports, HlmCardImports, HlmDialogImports, AppProgress, FeatureEditor],
  templateUrl: './template.html',
  styleUrl: './template.scss',
})
export class FeaturesPage {
  protected progress = featureProgress;
  protected features = listFeaturesResource();
  private stories = listUserStoriesResource();
  /** USs that can be added to a feature: those without one. */
  protected unassigned = computed(() => (this.stories.value() ?? []).filter((s) => s.feature_id === null && !s.done));

  constructor() {
    toastOnError(this.features);
    toastOnError(this.stories);
  }

  protected reload() {
    this.features.reload();
    this.stories.reload();
  }
}
