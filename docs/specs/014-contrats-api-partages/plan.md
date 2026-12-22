# 014 — Plan

Supprimé à la livraison : reporter d'abord les décisions utiles dans `spec.md`.

## Approche

**Une route est déclarée une fois, dans l'annotation de son handler.** `#[utoipa::path(...)]` porte la méthode, l'URL, `operation_id` (verbe + entité, nom de la fonction générée), `tag` (l'entité, dossier et service générés), les paramètres, le corps, les réponses avec leur description, et **l'accès** `security(...)`, toujours explicite :
- `(("session" = []))` → connecté ;
- `(())` → public ;
- `(("session" = ["x:y"]))` → permission, à partir de #23.

Patterns retenus :
- **Facade** : `api::build() -> (Router, OpenApi)` (`backend/src/api.rs`) assemble les modules, les composants communs (`ErrorBody`, schéma de sécurité `session`) et découpe avec `split_for_parts()`. `main.rs` et le test d'export l'appellent tous les deux, donc le document exporté est celui des routes servies.
- **Point de montage unique + décorateur par route** : `ApiRouter` enveloppe `OpenApiRouter`, et sa seule méthode est `.routes(routes!(handler))`, une ligne par handler. Il lit l'accès de l'annotation et attache **à la route** son middleware : rien pour `Public` ; pour `SignedIn`, rien dans #26 (#14 y branche `require_session`).
- **Adapter** : `Access::try_from(&Paths)` traduit la `security` OpenAPI en `enum Access { Public, SignedIn }`. Une annotation absente, mélangée, avec un schéma inconnu ou une permission (avant #23) arrête le démarrage avec la méthode et l'URL. Deux handlers d'accès différents dans un même `routes!` aussi.
- **Adapter** : les extracteurs `AppJson<T>` et `AppPath<T>` transforment les rejets d'axum en `AppError::Rejected(code, msg)`. Le code d'axum est conservé (400, 415 ou 422) et le corps devient `{ "error": "Invalid request: …" }`.
- **Struct de paramètres générique** (`IntoParams`) : `IdPath<T: ToSchema>` (`backend/src/api/params.rs`) décrit le `{id}` de l'URL, lue à la fois par le handler (`AppPath<IdPath<i64>>`) et par l'annotation (`params(IdPath<i64>)`) : nom, type et description écrits une seule fois. Une struct dédiée n'apparaît que pour une route aux paramètres différents.
- **Observer** (front) : `toastOnError(resource)` pose un `effect` qui fait un toast quand `resource.error()` change. Une erreur zod affiche « Réponse inattendue du serveur », et le détail va dans la console.
- **Export** : un test `export_openapi` écrit `contracts/openapi.json`, comme ts-rs avec `export_bindings`. `just contracts` lance `cargo test` dans Docker, puis Orval.
- **Front généré** (Orval, `tags-split`, `schemas.type: 'zod'`, `retrievalClient: 'httpResource'`, `runtimeValidation`) dans `frontend/src/app/api/` : `<entité>/…resource.ts` (lectures), `<entité>/…service.ts` (écritures), `model/` (zod).

```mermaid
flowchart LR
  A["#[utoipa::path(… security …)]<br/>handler"] --> R["routes!(handler)"]
  R --> AR["ApiRouter::routes<br/>Access::try_from → middleware"]
  AR --> B["api::build()<br/>split_for_parts"]
  B --> RT[Router axum<br/>main.rs]
  B --> D[OpenApi]
  D -->|test export_openapi| J[contracts/openapi.json]
  J -->|Orval| F["frontend/src/app/api/"]
```

```mermaid
sequenceDiagram
  participant P as Page
  participant Res as listSprintsResource()
  participant MW as middleware de la route
  participant H as handler
  P->>Res: lecture (signal)
  Res->>MW: GET /api/sprints
  MW->>H: SignedIn → passe (#14 : vérifie la session)
  H-->>Res: 200 JSON
  Res->>Res: zod parse
  alt non conforme
    Res-->>P: error()
    P->>P: toastOnError → « Réponse inattendue du serveur »
  else conforme
    Res-->>P: value()
  end
```

**Migration** : un module à la fois. Les modules pas encore migrés restent des `Router` axum, fusionnés après `split_for_parts()`, et gardent leurs types ts-rs. `cargo test` continue d'exporter ces types tant qu'ils existent. ts-rs disparaît à la fin.

**Écartés** :
- une table d'accès avec un middleware global : l'accès appartient à la route ;
- l'enum en argument de chaque ligne : l'accès vit dans l'annotation ;
- une macro procédurale maison : trop lourde à maintenir ;
- plusieurs fichiers OpenAPI : un script de recollage serait à maintenir ;
- servir `/api/openapi.json` : expose le plan des routes, attendra #13 ;
- les services `HttpClient` pour les lectures : on passe à `httpResource` ;
- un wrapper CRUD écrit à la main : il recopierait le code généré ;
- `AppState` : arrive avec #14 ;
- une vérification automatique des fichiers générés : discipline, comme pour les migrations.

**À vérifier en cours de route** :
- axum 0.8 garde le middleware de chaque méthode quand il réunit deux lignes de la même URL (T2) ;
- `i64` donne bien `number` en zod, et un `…Resource()` accepte un paramètre absent (T4, sinon adaptation en T9).

## Impacts

- **Base** : aucun.
- **API** :
  - aucune route ajoutée, modifiée ou supprimée ;
  - les rejets d'axum (corps ou paramètre invalide) renvoient `{ "error": … }` au lieu de texte brut ;
  - `/api/health` passe de `main.rs` à un module `health/`.
- **Contrats** :
  - `contracts/*.ts` (ts-rs) remplacés par `contracts/openapi.json` ;
  - `scripts/gen-contracts.sh` remplacé par `just contracts` ;
  - alias `@contracts/*`, `TS_RS_*` et `COPY contracts` du Dockerfile front supprimés.
- **Front** :
  - `frontend/src/app/api/` généré ;
  - les 6 `services/*.api.ts` supprimés ;
  - 12 composants passent des `rxResource` aux `…Resource()` et des `*Api` aux `*Service` ;
  - `services/error.ts` gagne le cas zod et `toastOnError` ;
  - `src/app/api/` est exclu de Prettier et d'ESLint.

## Tâches

Courtes, dans l'ordre : le code s'arrête après chaque tâche pour validation.

- [x] **T1 — Dépendances** : Claude propose les versions exactes (vérifiées au moment de la tâche) de `utoipa`, `utoipa-axum` (compatible axum 0.8), `orval` (dev) et `zod` ; **le développeur les ajoute et les épingle**. Aucun code.
  → vérif : `cargo build` (Docker), `npm run build`.
  → à regarder : `Cargo.toml`, `frontend/package.json`, les versions épinglées.
- [x] **T2 — Socle back** : `api.rs` (`ApiDoc` avec `ErrorBody` et le schéma `session`, `build()`), `api/access.rs` (`Access`, `try_from`), `api/router.rs` (`ApiRouter`), module `health/` annoté `security(())`. `main.rs` appelle `api::build()` ; les modules non migrés sont fusionnés tels quels. Tests unitaires Rust :
  - public ;
  - connecté ;
  - `security` absente → erreur (R109) ;
  - mélange ou schéma inconnu → erreur (R110) ;
  - permission avant #23 → erreur ;
  - deux handlers d'accès différents dans un même `routes!` → panic.

  → vérif : `cargo test` ; `just tests` (toutes les recettes existantes passent).
  → à regarder : `api.rs`, `api/router.rs`, l'annotation de `health/view.rs`, et le message d'arrêt (retirer `security(())` de health puis lancer le backend).
- [x] **T3 — Rejets au format `ErrorBody`** : `AppError::Rejected(StatusCode, String)`, `extract.rs` avec `AppJson` et `AppPath`, et remplacement de `Json(…)`/`Path(…)` **en entrée** dans tous les handlers. Tests API (R114) :
  - JSON mal formé → 400 ;
  - statut de tâche inconnu → 422 ;
  - sans `Content-Type` → 415 ;
  - id non numérique → 400 ;

  tous avec `{ "error": "Invalid request: …" }`.
  → vérif : `just tests --back`.
  → à regarder : `PATCH /api/tasks/1/status` avec `{"status":"blocked"}` dans Bruno.
- [x] **T4 — Génération** : test `export_openapi`, recette `just contracts` (`cargo test` dans Docker, puis `npx orval` dans `frontend/`) qui remplace `scripts/gen-contracts.sh`, `frontend/orval.config.ts`, exclusions Prettier/ESLint de `src/app/api/`. Points à vérifier sur le code produit pour health :
  - `i64` donne bien `number` en zod : oui, `zod.int()` ;
  - un `…Resource()` accepte un paramètre absent : oui, il prend un `Signal<number | undefined>` et n'envoie rien tant qu'il vaut `undefined` (pas d'adaptation en T9).

  → vérif : `just contracts` produit `contracts/openapi.json` et `frontend/src/app/api/health/` ; `npm run lint` + `npm run build`.
  → à regarder : `contracts/openapi.json` (health en `"security": [{}]`), l'arborescence de `src/app/api/`.
- [x] **T5 — Module project + `toastOnError`** :
  - back : annotation de `get`, `ToSchema` sur `ProjectOut` (TS retiré), monté par `ApiRouter` ;
  - front : `toastOnError` dans `services/error.ts` (cas zod + message API), et le cas zod ajouté à `toastApiError` ;
  - la sidebar utilise `getProjectResource()` ;
  - `project.api.ts` et `contracts/ProjectOut.ts` supprimés.

  → vérif : `just contracts`, lint + build, `just tests`.
  → à regarder : le nom du projet dans la sidebar, l'entrée `getProject` dans `openapi.json`.
- [x] **T6 — Module feature** : 3 handlers annotés avec leurs codes d'erreur ; `ToSchema` sur `FeatureOut`, `NewFeature`, `FeatureUpdate`, `FeatureDetails` ; page Features et ses formulaires migrés ; `feature.api.ts` et les contrats correspondants supprimés.
  → vérif : `just contracts`, lint + build, `just tests` (recettes features).
  → à regarder : créer et modifier une feature dans le navigateur.
- [x] **T7 — Module user story** : 5 handlers, types `NewUserStory`, `UserStoryOut`, `UserStoryUpdate`, `UserStoryStatus`… ; Backlog et formulaires d'US migrés ; `user-story.api.ts` supprimé.
  → vérif : `just contracts`, lint + build, `just tests`.
  → à regarder : le Backlog (créer, valider une US, l'associer à une feature).
- [x] **T8 — Modules task et validation point** : 4 + 1 handlers, types `NewTask`, `TaskOut`, `StatusUpdate`, `TaskStatus`, `PointUpdate`, `ValidationPointOut` ; formulaire de tâche et cases à cocher migrés ; `task.api.ts` et `validation-point.api.ts` supprimés.
  → vérif : `just contracts`, lint + build, `just tests`.
  → à regarder : déplacer une tâche, cocher un point, et la 409 « Sors d'abord la tâche de Terminé. » en toast.
- [x] **T9 — Module sprint** : 5 handlers, types `NewSprint`, `CloseSprint`, `SprintOut`, `SprintDetailOut`, `SprintOutcome`, `SprintStatus`, `SprintUserStoryOut` ; page Sprint (sprint affiché sans id, rechargements après une action) et formulaires de lancement et de clôture migrés ; `sprint.api.ts` supprimé.
  → vérif : `just contracts`, lint + build, `just tests`.
  → à regarder : lancer, consulter, puis clôturer un sprint ; la page Sprint sans aucun sprint.
- [x] **T10 — Retrait de ts-rs** : dépendance `ts-rs`, `backend/.cargo/config.toml` (`TS_RS_*`), alias `@contracts/*` du `tsconfig.json`, `COPY contracts` du Dockerfile front, `.dockerignore` si besoin, `contracts/*.ts` restants. Vérification R115 : aucune chaîne `'/api/` dans `frontend/src/app` hors de `api/`.
  → vérif : `cargo test`, `just contracts` (rien ne change), lint + build, `just tests`.
  → à regarder : `contracts/` ne contient plus que `openapi.json`, et le résultat de la recherche R115.
- [ ] **T11 — Tests des recettes restantes** :
  - test e2e R113 : une lecture interceptée par Playwright renvoie un corps non conforme → toast « Réponse inattendue du serveur » ;
  - test API R107 : chaque route servie est décrite dans `openapi.json`, en parcourant le fichier et en appelant les routes.

  → vérif : `just tests`.
  → à regarder : les deux nouveaux tests, et le rapport Playwright.
- [ ] **T12 — Documentation** :
  - `docs/api.md` : codes d'erreur (400, 415, 422 avec `ErrorBody`) et règles métier, routes renvoyées vers `contracts/openapi.json` ;
  - `docs/stack.md` : section « Contrats partagés » réécrite (annotation, `security`, `ApiRouter`, `just contracts`, code généré) ;
  - `docs/cahier-de-recettes.md` : R107–R110, R112–R115 ajoutées dans « Outillage » ;
  - `docs/specs/_modele/plan.md` : la ligne « Contrats : types ts-rs » devient « Contrats : `openapi.json` ».

  → vérif : relecture.
  → à regarder : la section de `docs/stack.md`, qui doit suffire pour déclarer une nouvelle route sans autre aide.
