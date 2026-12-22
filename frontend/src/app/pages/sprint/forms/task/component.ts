import { Component, computed, inject, input, output, signal } from '@angular/core';
import { NgIcon, provideIcons } from '@ng-icons/core';
import { matDeleteOutline } from '@ng-icons/material-icons/outline';
import { toast } from '@spartan-ng/brain/sonner';
import { HlmButtonImports } from '@spartan-ng/helm/button';
import { HlmCheckboxImports } from '@spartan-ng/helm/checkbox';
import { HlmDialogImports } from '@spartan-ng/helm/dialog';
import { HlmTabsImports } from '@spartan-ng/helm/tabs';
import { firstValueFrom } from 'rxjs';
import type { NewTask, TaskOut } from '../../../../api/model';
import { TaskService } from '../../../../api/task/task.service';
import { ValidationPointService } from '../../../../api/validation-point/validation-point.service';
import { toastApiError } from '../../../../services/error';
import { TASK_STATUS_LABEL } from '../../../../services/task-status';
import { TaskForm } from '../../../backlog/forms/task/component';

/**
 * Content of a task modal on the Sprint page.
 * Creation if `task` is `null` ("+" card), edit otherwise.
 * Read-only (closed sprint), shows the task as it was at closing.
 */
@Component({
  selector: 'app-sprint-task',
  host: { class: 'flex flex-1 flex-col gap-4' },
  imports: [HlmButtonImports, HlmCheckboxImports, HlmDialogImports, HlmTabsImports, NgIcon, TaskForm],
  providers: [provideIcons({ matDeleteOutline })],
  templateUrl: './template.html',
  styleUrl: './template.scss',
})
export class SprintTask {
  private taskApi = inject(TaskService);
  private pointApi = inject(ValidationPointService);
  readonly task = input<TaskOut | null>(null);
  readonly userStoryId = input.required<number>();
  readonly readonly = input(false);
  /** Task created, edited or deleted: the parent closes the modal and reloads. */
  readonly saved = output();
  /** Point checked or unchecked: the parent reloads, the modal stays open. */
  readonly changed = output();
  /** "Annuler" in edit mode: the parent closes the modal. */
  readonly dismissed = output();

  protected statusLabel = TASK_STATUS_LABEL;
  /** Open tab: validation points first, since that is mostly why a task is opened during a sprint. */
  protected tab = signal('points');
  protected formValue = computed<NewTask | null>(() => {
    const t = this.task();
    return t ? { title: t.title, description: t.description, validation_points: t.validation_points.map((p) => p.label) } : null;
  });

  protected async submit(body: NewTask) {
    const t = this.task();
    try {
      if (t) {
        await firstValueFrom(this.taskApi.updateTask(t.id, body));
      } else {
        await firstValueFrom(this.taskApi.createTask(this.userStoryId(), body));
      }
      this.saved.emit();
    } catch (err) {
      toastApiError(err);
    }
  }

  protected async check(pointId: number, checked: boolean) {
    try {
      await firstValueFrom(this.pointApi.updateValidationPoint(pointId, { checked }));
    } catch (err) {
      toastApiError(err);
    }
    this.changed.emit();
  }

  protected async remove() {
    const t = this.task();
    if (!t) return;
    try {
      await firstValueFrom(this.taskApi.deleteTask(t.id));
      toast.success(`Tâche « ${t.title} » supprimée`);
      this.saved.emit();
    } catch (err) {
      toastApiError(err);
    }
  }
}
