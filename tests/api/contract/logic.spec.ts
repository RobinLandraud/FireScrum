import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test, expect } from '../../fixtures';

/** The contract, mounted read-only by docker-compose.test.yml (`just contracts` writes it). */
const doc = JSON.parse(readFileSync(join(__dirname, '../../../contracts/openapi.json'), 'utf8'));

/** Codes axum answers for any route when the body or the path parameter is refused (R114). */
const REJECTED = ['400', '415', '422'];

const operations = Object.entries(doc.paths as Record<string, Record<string, any>>).flatMap(([path, item]) =>
  Object.entries(item).map(([method, op]) => ({ path, method: method.toUpperCase(), op })),
);

// Spec 014-contrats-api-partages: R107
test.describe('every route of the contract is served', () => {
  test('R107 le contrat décrit des routes', () => {
    expect(operations.length, 'opérations dans openapi.json').toBeGreaterThan(0);
  });

  for (const { path, method, op } of operations) {
    test(`R107 ${method} ${path}`, async ({ call }) => {
      expect(op.security, 'accès déclaré').toBeDefined();
      expect(Object.keys(op.responses ?? {}).length, 'réponses décrites').toBeGreaterThan(0);

      // Empty database: id 1 does not exist, an empty body is incomplete. The route still has to answer
      // with one of its documented codes, never with axum's "no route" (404 without body) or 405.
      const res = await call(method, path.replace('{id}', '1').replace(/^\/api/, ''), op.requestBody ? {} : undefined);
      const status = String(res.status());
      expect([...Object.keys(op.responses), ...REJECTED], `${method} ${path} → ${status}`).toContain(status);
      if (status !== '200' && status !== '201' && status !== '204') {
        expect((await res.json()).error, 'corps ErrorBody').toEqual(expect.any(String));
      }
    });
  }
});
