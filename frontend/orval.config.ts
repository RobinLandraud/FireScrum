import { defineConfig } from 'orval';

/** Generates the API client of src/app/api/ from contracts/openapi.json (run by `just contracts`). */
export default defineConfig({
  firescrum: {
    input: { target: '../contracts/openapi.json' },
    output: {
      client: 'angular',
      // One folder per OpenAPI tag (the entity): reads as httpResource functions, writes as a service.
      mode: 'tags-split',
      target: 'src/app/api/api.ts',
      schemas: { type: 'zod', path: 'src/app/api/model' },
      clean: true,
      override: {
        angular: { retrievalClient: 'httpResource', runtimeValidation: true },
      },
    },
  },
});
