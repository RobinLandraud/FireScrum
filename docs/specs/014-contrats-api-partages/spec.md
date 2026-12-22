# 014 — Contrats d'API partagés entre le back et le front

**Statut** : Livrée

Ticket : [#26](https://github.com/RobinLandraud/FireScrum/issues/26)

## Contexte

Aujourd'hui, seuls les **types** sont partagés : ts-rs génère `contracts/*.ts` depuis le Rust. Les **routes** (URL, méthode, paramètres, codes d'erreur) sont réécrites à la main dans les `*.api.ts` du front. Rien ne dit quelle route demande d'être connecté, et rien ne vérifie les réponses à l'exécution.

Les comptes (ticket #14) exigent que chaque route déclare son accès, et le MCP (#13) aura besoin d'une description lisible par une machine de chaque action.

Chaque route est donc déclarée **une seule fois, en Rust**. On en tire le routage axum, un document OpenAPI, puis les schémas zod et le client Angular du front.

## Comportement attendu

**Pour l'utilisateur**, rien ne change : toutes les pages (Backlog, Features, Planning, Sprint) fonctionnent comme avant. Deux détails sont visibles :
- un corps ou un paramètre invalide renvoie maintenant un message lisible dans le toast, au lieu du texte brut d'axum ;
- si le serveur renvoie une réponse qui ne respecte pas son contrat, un toast « Réponse inattendue du serveur » s'affiche, avec le détail dans la console.

**Pour le développeur** :
- **Déclarer une route** : le handler porte `#[utoipa::path(...)]` avec la méthode, l'URL, l'`operation_id` (verbe + entité : `closeSprint`, `setTaskStatus`… ; c'est le nom de la fonction générée côté front), le `tag` (l'entité ; c'est le dossier et le service générés), les paramètres, le corps, chaque réponse avec sa `description`, et l'accès. Un commentaire `///` donne le résumé et la description. Les types échangés dérivent `ToSchema` et gardent leur nom Rust.
- **Déclarer l'accès**, toujours explicitement, sous l'une de ces trois formes :

  | Annotation | Dans `openapi.json` | Accès |
  |---|---|---|
  | `security(("session" = []))` | `[{ "session": [] }]` | connecté |
  | `security(())` | `[{}]` | public (seulement `/api/health` dans cette spec) |
  | `security(("session" = ["sprint:close"]))` | `[{ "session": ["sprint:close"] }]` | connecté + permission (à partir de #23) |

- **Monter les routes** : chaque module monte ses handlers avec `ApiRouter`, une ligne par handler (`.routes(routes!(view::close))`), sans réécrire l'URL. `ApiRouter` lit l'accès dans l'annotation et attache à la route le middleware correspondant. Dans cette spec, `connecté` laisse encore passer : #14 branchera la vérification de session dans `ApiRouter` sans toucher aux modules.
- **Générer** : `just contracts` (qui remplace `scripts/gen-contracts.sh`) écrit `contracts/openapi.json`, puis Orval génère `frontend/src/app/api/` :
  ```
  frontend/src/app/api/
    sprint/sprint.service.ts    ← écritures (HttpClient) : launchSprint(), closeSprint()
    sprint/sprint.resource.ts   ← lectures (httpResource) : listSprintsResource(), getSprintResource(id)…
    task/ …  feature/ …  user-story/ …  validation-point/ …  project/ …  health/ …
    model/                      ← un schéma zod par type
  ```
  Ces fichiers et `openapi.json` sont gardés dans le dépôt : le front se construit sans Rust. Ils ne sont jamais modifiés à la main. Régénérer après un changement de route ou de type relève de la discipline, comme pour les migrations.
- **Appeler l'API depuis le front** : les lectures passent par les `…Resource()` (signals ; `.reload()` après une écriture), les écritures par le service de l'entité. Aucune URL n'est écrite à la main dans le front.
- **Erreurs** : chaque route liste ses codes d'erreur avec le schéma `ErrorBody { error: string }`. `toastApiError` ne change pas.

## Règles métier

- Une annotation sans `security(...)`, qui mélange plusieurs exigences (`security((), ("session" = []))`), avec un schéma inconnu ou avec une permission (avant #23) → **le backend refuse de démarrer** et nomme la route fautive.
- Deux handlers d'accès différents regroupés dans un même `routes!` → le backend refuse de démarrer.
- Toutes les routes passent par `ApiRouter` : il n'y a pas d'autre moyen d'en monter une.
- Corps ou paramètre invalide → le code d'axum (400 pour un JSON mal formé ou un paramètre de chemin invalide, 415 sans `Content-Type: application/json`, 422 pour un champ manquant ou une valeur inconnue), avec `{ "error": "Invalid request: <détail>" }`.
- Les réponses JSON des lectures sont validées par zod côté front, en dev comme en prod. Les corps envoyés ne sont pas validés côté front : le back reste le seul juge.
- L'API ne sert pas `/api/openapi.json`.

## Hors périmètre

- La vérification de session (#14) et les permissions (#23) : seule la déclaration est posée ici.
- Une Swagger UI : les commentaires et descriptions sont écrits pour pouvoir la brancher plus tard.
- La collection Bruno, qui reste écrite à la main.
- Le typage des tests API Playwright (le TODO de `tests/fixtures.ts` reste).
- Une vérification automatique des fichiers générés.

## Questions ouvertes

- Aucune.

## Recettes

Scénarios de validation, chacun avec son ID du [cahier de recettes](../../cahier-de-recettes.md) :

- [ ] **R107** — Ouvrir `contracts/openapi.json` → chaque route existante y figure avec sa méthode, son URL, ses paramètres, son corps, ses réponses, ses codes d'erreur et sa sécurité.
- [ ] **R108** — `just tests` → toutes les recettes existantes passent, les pages fonctionnent à travers le client généré.
- [ ] **R109** — Retirer `security(...)` d'une annotation → le backend refuse de démarrer et nomme la route (test négatif).
- [ ] **R110** — Annoter une route avec `security((), ("session" = []))` ou un schéma inconnu → le backend refuse de démarrer (test négatif).
- [ ] **R112** — Renommer un champ d'un type de réponse Rust puis lancer `just contracts` → `openapi.json` change, et le build du front échoue là où le champ est utilisé.
- [ ] **R113** — Le serveur renvoie une réponse non conforme à son schéma → toast « Réponse inattendue du serveur », détail dans la console (test négatif).
- [ ] **R114** — Envoyer un JSON mal formé, un statut inconnu, aucun `Content-Type` ou un id non numérique → 400 / 422 / 415 / 400 avec `{ "error": "Invalid request: …" }`.
- [ ] **R115** — `ts-rs`, `scripts/gen-contracts.sh` et les `*.api.ts` ont disparu ; aucune URL `/api/…` n'est écrite à la main dans le front hors de `api/`.

R111 (route montée hors du contrat) a été retirée : avec `ApiRouter` comme seul point de montage, il n'y a plus de table d'accès pour la refuser.

## Décisions

- **utoipa + utoipa-axum + Orval plutôt que ts-rs** : ts-rs ne partage que les types ; le contrat complet (routes, erreurs, accès) donne aussi le client Angular, la validation à l'exécution et une description utilisable par le MCP.
- **Un seul `openapi.json`** : c'est un fichier généré, lu en diff comme un fichier de verrouillage de dépendances. Le contrat lisible par entité est le code Rust, et le front généré est rangé par entité.
- **Accès dans l'annotation, toujours explicite** : déclaré au même endroit que le reste du contrat et lisible sans connaître de valeur par défaut. Un oubli empêche le démarrage au lieu d'ouvrir la route.
- **Un middleware par route, attaché par `ApiRouter`** : l'accès appartient à la route, sans table consultée à chaque requête. `ApiRouter` étant le seul point de montage, aucune route ne peut l'oublier.
- **`httpResource` pour les lectures** : réactif, en signals. Les écritures restent des services `HttpClient`, comme le génère Orval.
- **Rejets d'axum au format `ErrorBody`, code d'axum conservé** : le contrat dit vrai, et le toast affiche un vrai message.
- **Pas de `/api/openapi.json` en production** : rien ne l'utilise pour l'instant, et ça évite d'exposer le plan des routes. À réévaluer avec #13.
- **Pas de vérification automatique** : pas de CI pour l'instant, on compte sur la discipline, comme pour les migrations.

Décisions de réalisation (reprises du plan à la livraison) :

- **Une façade `api::build()`** (`backend/src/api/mod.rs`) assemble les modules, `ErrorBody` et le schéma de sécurité `session`, puis découpe avec `split_for_parts()`. `main.rs` et le test d'export l'appellent tous les deux : le document exporté est celui des routes servies.
- **`ApiRouter` (`api/router.rs`), une ligne par URL** : `.routes(routes!(…))` lit l'accès de l'annotation et attache le middleware à la route (rien pour `Public` ; pour `SignedIn`, #14 y branche `require_session`). Écartés : une table d'accès avec un middleware global, l'enum en argument de chaque ligne, une macro procédurale maison (trop lourde à maintenir).
- **`Access::try_from(&Paths)` (`api/access.rs`)** traduit la `security` OpenAPI en `enum Access { Public, SignedIn }`. Une annotation absente, mélangée, avec un schéma inconnu ou une permission (avant #23), ou deux accès différents dans un même `routes!`, arrête le démarrage avec la méthode et l'URL.
- **Extracteurs `AppJson` et `AppPath` (`extract.rs`)** : ils transforment les rejets d'axum en `AppError::Rejected(code, msg)`, avec le code d'axum (400, 415 ou 422) et le message `Invalid request: …`.
- **`IdPath<T: ToSchema>` générique (`api/params.rs`)** décrit le `{id}` de l'URL, lu à la fois par le handler (`AppPath<IdPath<i64>>`) et par l'annotation (`params(IdPath<i64>)`). Une struct dédiée n'apparaît que pour une route aux paramètres différents.
- **Export par un test** : `export_openapi` écrit `contracts/openapi.json` à chaque `cargo test`. `just contracts` lance `cargo test` dans Docker, puis Orval (`frontend/orval.config.ts` : `tags-split`, schémas zod rangés par tag avec `splitByTags`, `httpResource`, `runtimeValidation`). Le code généré est commité, exclu d'ESLint et de Prettier.
- **Champs requis** : utoipa rend facultatif tout champ `Option` ou `#[serde(default)]`. Sur les sorties que le back envoie toujours (`UserStoryOut.feature_id`, `UserStoryOut.status`, `SprintUserStoryOut.outcome`), `#[schema(required = true)]` le corrige. Les entrées restent facultatives, comme le back les accepte : un formulaire qui veut tous les champs remplit lui-même les valeurs par défaut (`TaskForm` émet un `Required<NewTask>`).
- **`toastOnError(resource)` (`services/error.ts`)** pose un `effect` qui fait un toast quand `resource.error()` change. L'appel au toast est `untracked` : le toaster lit et écrit ses propres signaux, qui relançaient l'effet en boucle (trouvé par le test R113). Une erreur zod affiche « Réponse inattendue du serveur », le détail va dans la console.
- **Écartés aussi** : un wrapper CRUD écrit à la main (il recopierait le code généré), `AppState` (arrive avec #14).
