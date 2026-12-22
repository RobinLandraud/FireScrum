# FireScrum — API (lot 1)

Toutes les routes sont sous `/api`, en JSON. Les erreurs renvoient `{ "error": "<message>" }` (`ErrorBody`).

## Contrat

Les routes, leurs paramètres, corps, réponses, codes d'erreur et accès sont décrits dans [`contracts/openapi.json`](../contracts/openapi.json), généré depuis les annotations Rust par `just contracts` (voir [stack.md](stack.md#contrats-partagés-back--front-openapi)). Ce fichier fait foi : il n'est pas recopié ici.

## Codes d'erreur

| Code | Signification |
|------|---------------|
| 400 | Donnée invalide (titre vide, vélocité hors Fibonacci…), JSON mal formé ou id non numérique dans l'URL |
| 404 | Élément introuvable |
| 409 | Règle métier non respectée (points de validation non cochés, sprint déjà en cours, US terminée…) |
| 415 | Corps sans `Content-Type: application/json` |
| 422 | JSON bien formé mais non conforme (champ manquant, valeur inconnue, ex. statut de tâche hors liste) |

Les rejets d'axum, avant le handler (400, 415, 422), ont un message `Invalid request: …`. Les erreurs métier gardent leur message en français, affiché tel quel dans les toasts du front.

## Valeurs

- `velocity` : 1, 2, 3, 5, 8, 13 ou 21.
- `Task.status` : `todo` (À faire), `in_progress` (En cours), `in_review` (En validation), `done` (Terminé).
- `UserStory.status`, calculé : `done` (Terminé) si terminée, sinon `in_progress` (En cours) si dans le sprint en cours, sinon `planned` (Planifié) si validée, sinon `pending` (En attente). Dans la photo d'un sprint clos, c'est le statut à la clôture (`pending` pour les sprints clos avant son ajout).
- `outcome` : `null` pendant le sprint, puis le sort choisi par le PO à la clôture : `closed` (Close), `carried` (Reportée), `returned` (Retournée au backlog).

## Règles métier

- `/health` répond 503 `{ status: "unavailable", db: false }` si la base ne répond pas : il sert au healthcheck de la stack de test. C'est la seule route publique ; les autres demandent d'être connecté (vérifié à partir de #14).
- Une feature se crée avec les US à lui rattacher, dans la même transaction : 400 si une US n'existe pas, a déjà une feature ou est terminée.
- Une US se crée avec au moins une tâche, dans la même transaction. `PATCH /user-stories/{id}/feature` avec `feature_id: null` la retire de sa feature.
- `PUT /tasks/{id}` prend le même corps que la création : les points sont synchronisés par libellé (un point conservé garde son état coché) ; 409 si on ajoute un point à une tâche terminée. Supprimer une tâche supprime ses points.
- Une tâche ne passe en `done` qu'avec tous ses points cochés (409). On ne décoche pas un point d'une tâche `done` : 409 « Sors d'abord la tâche de Terminé. ».
- Une US `done` ne se modifie plus, ni ses tâches : 409 « cette US est terminée : elle ne se modifie plus » sur `PUT /user-stories/{id}`, `PATCH /user-stories/{id}/feature`, `POST /user-stories/{id}/tasks`, `PUT` / `DELETE /tasks/{id}`, `PATCH /tasks/{id}/status` et `PATCH /validation-points/{id}`.

## Règles de sprint

- Un seul sprint en cours à la fois.
- `GET /sprints` va du plus récent au plus ancien ; `GET /sprints/current` répond 404 si aucun sprint n'est en cours.
- Au lancement, le sprint reçoit seulement les US choisies (validées, non terminées, au moins une). Le back n'ajoute pas les US reportées : le front les pré-coche dans la modal de lancement.
- À la clôture, les US `closed` passent `done = true` ; les autres gardent leurs tâches et leurs statuts. Les US absentes des deux listes sont `returned`. 400 si une US est dans les deux listes ou hors du sprint, 409 si le sprint est déjà clos.
- À la clôture, une photo de chaque US et de ses tâches est enregistrée : un sprint clos affiche toujours cette photo, même si une US reportée a avancé depuis.
