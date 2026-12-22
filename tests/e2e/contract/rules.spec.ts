import { test, expect } from '../../fixtures';

// Spec 014-contrats-api-partages: R113
test('R113 réponse non conforme au contrat → toast « Réponse inattendue du serveur »', async ({ page }) => {
  // The project name must be a string: a number breaks the contract of GET /api/project.
  await page.route('**/api/project', (route) => route.fulfill({ json: { id: 1, name: 42 } }));
  const errors: string[] = [];
  page.on('console', (msg) => msg.type() === 'error' && errors.push(msg.text()));

  await page.goto('/backlog');

  await expect(page.getByText('Réponse inattendue du serveur')).toBeVisible();
  expect(errors.join('\n'), 'détail dans la console').toContain('Response does not match the API contract');
});
