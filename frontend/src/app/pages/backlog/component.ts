import { Component, computed, signal } from '@angular/core';
import { HlmButtonImports } from '@spartan-ng/helm/button';
import { HlmCardImports } from '@spartan-ng/helm/card';
import { HlmDialogImports } from '@spartan-ng/helm/dialog';
import { HlmTabsImports } from '@spartan-ng/helm/tabs';
import { AppProgress } from '../../components/progress/component';
import { listFeaturesResource } from '../../api/feature/feature.service';
import type { UserStoryOut } from '../../api/model';
import { listUserStoriesResource } from '../../api/user-story/user-story.service';
import { toastOnError } from '../../services/error';
import { storyProgress } from '../../services/progress';
import { UserStoryEditor } from './forms/user-story/component';

/** Backlog tabs: to validate, validated (not finished yet), finished. */
const TABS = [
  { id: 'sandbox', label: 'Sandbox', empty: 'Aucune US à valider.', match: (s: UserStoryOut) => !s.validated },
  { id: 'accepted', label: 'Accepted', empty: 'Aucune US acceptée.', match: (s: UserStoryOut) => s.validated && !s.done },
  { id: 'done', label: 'Done', empty: 'Aucune US terminée.', match: (s: UserStoryOut) => s.done },
];

@Component({
  selector: 'app-backlog-page',
  imports: [HlmButtonImports, HlmCardImports, HlmDialogImports, HlmTabsImports, AppProgress, UserStoryEditor],
  templateUrl: './template.html',
  styleUrl: './template.scss',
})
export class BacklogPage {
  protected progress = storyProgress;
  protected stories = listUserStoriesResource();
  protected features = listFeaturesResource();

  protected tab = signal('sandbox');
  protected tabs = computed(() => {
    const stories = this.stories.value() ?? [];
    return TABS.map((t) => ({ ...t, stories: stories.filter(t.match) }));
  });
  private featureTitles = computed(() => new Map((this.features.value() ?? []).map((f) => [f.id, f.title])));

  protected featureTitle(story: UserStoryOut) {
    return story.feature_id === null ? null : (this.featureTitles().get(story.feature_id) ?? null);
  }

  constructor() {
    toastOnError(this.stories);
    toastOnError(this.features);
  }

  protected onCreated() {
    this.tab.set('sandbox');
    this.stories.reload();
  }
}
