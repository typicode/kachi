# Notes

Ce que kachi fait aujourd'hui. Ce qui reste à faire : [PLAN.md](PLAN.md).

## Commande

- `kachi check [dir]` : `dir` = le design system, dossier courant par défaut.
- `kachi json [dir]` : écrit le modèle en JSON sur la sortie standard. S'il y a des erreurs : les erreurs, pas de JSON, code 1.
- Autre commande ou rien : message d'usage, code 2.
- `check` sans erreur : `ok: 43 components, 30 tokens`, code 0.
- Avec erreurs : chacune sur deux lignes, puis `N error(s)`, code 1.

## Erreurs

- Format : `fichier:ligne  message [code]` puis `  fix: …`.
- `token-without-for` : token sans `@for` au-dessus de lui.
- `unknown-tag` : tag inconnu dans un commentaire de doc (`@varient`) ; propose le plus proche à 2 lettres près.
- `variant-syntax`, `flag-syntax`, `attr-syntax`, `parent-syntax`, `children-syntax` : ligne incomplète (`@variant tone`, `@flag`…).
- Ordre : `tokens.css` d'abord, puis les composants par nom de fichier.

## Fichiers lus

- `tokens.css` : obligatoire.
- `components/*.css` : un fichier par composant ; le reste du dossier est ignoré.
- `global.css`, `index.css` : pas lus, à décider.
- Fichier illisible : `kachi: <chemin>: <erreur>`, code 2, pas de panic.

## Tokens

- Un token = une ligne `--nom: valeur;`.
- Lu : nom, valeur (sans le `;`), propriétés du groupe, numéro de ligne.
- Groupe : `/** @for padding gap */` sur une ligne ; vaut pour les tokens suivants, jusqu'au prochain `@for`.
- Lecture ligne par ligne, pas un vrai parseur CSS : une déclaration sur plusieurs lignes n'est pas lue.

## Composants

- Commentaire de doc = le premier `/** … */` du fichier.
- Lu en lignes : texte sans le `*` du début, numéro de ligne ; lignes vides ignorées.
- `@variant tone info|danger` : nom, valeurs séparées par `|`. `@variant size? sm|lg` : optionnel.
- `@flag strong` : nom.
- Le texte libre après (`The severity.`) n'est pas gardé pour l'instant.
- Ligne incomplète ou tag inconnu : une erreur (voir Erreurs), la ligne n'est pas gardée.
- `@attr value string`, `@attr placeholder? string`, `@attr loading? lazy|eager` : nom, optionnel ou non, type tel qu'écrit.
- `@parent Card` ou `@parent Card or Dialog` : la liste des parents.
- `@children` : tout contenu. `@children text` : texte seul. Sans ligne `@children` : rien.
- `@children header: CardHeader?` : une part (champ, composant, combien : rien = 1, `?` = 0 ou 1, `+` = 1 ou plus, `*` = 0 ou plus). Une ligne par part.
- `@example` et son HTML : pas lus.
- `check` lit chaque composant ; seule la syntaxe du commentaire est vérifiée, pas encore le CSS.

## JSON

- `{ "version": 1, "tokens": […], "components": […] }`.
- Token : `name`, `value`, `properties`, `line`.
- Composant : `name` (`Badge`), `file`, `variants`, `flags`, `attrs`, `children`, `parents`.
- `children` : `{ "kind": "nothing" | "any" | "text" }` ou `{ "kind": "parts", "parts": […] }`.
- Part : `field`, `component`, `count` (`one`, `zeroOrOne`, `oneOrMore`, `zeroOrMore`), `line`.
- Les numéros de ligne sont dans le JSON (utile pour pointer vers la source).
- Manque encore : le tag (`span`), les styles, le texte de doc. Viendront avec la lecture du CSS.
- Le format découle des `struct` (`derive(Serialize)`) : changer une `struct` change le format.

## Code

- `src/main.rs` : les paramètres, `load` (lit, vérifie, s'arrête s'il y a des erreurs), `check`, `json`.
- `src/model.rs` : `Model` (tokens + composants), `build_model`.
- `src/design.rs` : `read_design` donne une `Design` : le texte de `tokens.css` + les fichiers de composants (`file`, `source`), triés.
- `src/tokens.rs` : `Token`, `parse_tokens`, `check_tokens`, les tests.
- `src/component.rs` : `Component`, `Variant`, `Flag`, `Attr`, `Children`, `Part`, `Count`, `parse_component` ; `doc_lines` en interne ; les tests.
- `src/diag.rs` : `Diag`, une erreur et son affichage.
- `src/suggest.rs` : `distance` entre deux mots, `did_you_mean`.

## Direction

- Rust : lire, vérifier, puis écrire un format intermédiaire (JSON).
- JS : lit ce format pour les types React, Vite, Next.
- Pas de `kachi types` ni `kachi gen` en Rust.
- Dépendances : `serde`, `serde_json`.

## Écarts avec jig

- `tokens.css` manquant : erreur immédiate (jig : un diagnostic parmi d'autres).
- `index.css` : peut-être écrit par kachi au lieu d'être vérifié.
