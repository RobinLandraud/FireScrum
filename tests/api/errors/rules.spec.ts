import { test, expect } from '../../fixtures';
import type { APIResponse } from '@playwright/test';

/** Checks the status code and that the body is the usual `{ "error": "Invalid request: …" }`. */
async function expectRejected(res: APIResponse, status: number, what: string) {
  expect(res.status(), what).toBe(status);
  expect(res.headers()['content-type'], `${what} : corps JSON`).toContain('application/json');
  const body = await res.json();
  expect(body.error, `${what} : message`).toMatch(/^Invalid request: /);
}

// Spec 014-contrats-api-partages: R114
test.describe('rejected inputs answer with an ErrorBody', () => {
  test('R114 JSON mal formé → 400', async ({ request }) => {
    const res = await request.fetch('/api/tasks/1/status', {
      method: 'PATCH',
      headers: { 'content-type': 'application/json' },
      // Raw bytes: with a JSON content type, Playwright would encode a string as a JSON string.
      data: Buffer.from('{"status":'),
    });
    await expectRejected(res, 400, 'JSON mal formé');
  });

  test('R114 statut inconnu → 422', async ({ call }) => {
    await expectRejected(await call('PATCH', '/tasks/1/status', { status: 'blocked' }), 422, 'statut inconnu');
  });

  test('R114 sans Content-Type JSON → 415', async ({ request }) => {
    const res = await request.fetch('/api/tasks/1/status', {
      method: 'PATCH',
      headers: { 'content-type': 'text/plain' },
      data: '{"status":"done"}',
    });
    await expectRejected(res, 415, 'sans Content-Type JSON');
  });

  test('R114 id non numérique → 400', async ({ call }) => {
    await expectRejected(await call('GET', '/sprints/abc'), 400, 'id non numérique');
  });
});
