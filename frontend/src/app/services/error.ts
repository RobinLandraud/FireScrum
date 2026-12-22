import { HttpErrorResponse } from '@angular/common/http';
import { Resource, effect, untracked } from '@angular/core';
import { toast } from '@spartan-ng/brain/sonner';
import { ZodError } from 'zod';

/**
 * Shows the message returned by the API (`{ "error": "..." }`).
 * A response that does not match its contract (zod) gets a generic message, its detail goes to the console.
 */
export function toastApiError(err: unknown) {
  if (err instanceof ZodError) {
    console.error('Response does not match the API contract', err);
    toast.error('Réponse inattendue du serveur');
    return;
  }
  const message = err instanceof HttpErrorResponse ? (err.error?.error ?? err.message) : String(err);
  toast.error(message);
}

/** Toasts the error of a resource each time it fails. Call it in an injection context (field or constructor). */
export function toastOnError(resource: Resource<unknown>) {
  effect(() => {
    const err = resource.error();
    // Untracked: the toaster reads and writes its own signals, which would rerun this effect in a loop.
    if (err) untracked(() => toastApiError(err));
  });
}
