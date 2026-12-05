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
- `variant-syntax`, `flag-syntax`, `attr-syntax`, `slot-syntax`, `children-syntax`, `host-syntax` : ligne que kachi ne sait pas lire (`@variant tone`, `@flag`, `@slot header` sans composant, `@children` suivi de texte, `@host` seul).
- `slots-and-children` : `@slot` et `@children` sur le même composant.
- `unknown-component` : un slot ou un `@host` cite un composant qui n'existe pas (did you mean).
- `slot-without-host` : le composant d'un slot ne déclare pas cet hôte.
- `host-without-slot` : l'hôte n'a pas de slot pour ce composant.
- Ordre : `tokens.css`, puis la syntaxe de chaque composant par nom de fichier, puis les liens slot/host.

## Fichiers lus

- `tokens.css` : obligatoire.
- `components/*.css` : un fichier par composant ; le reste du dossier est ignoré.
- `global.css`, `index.css` : pas lus, à décider.
- Fichier illisible : `kachi: <chemin>: <erreur>`, code 2, pas de panic.

## Tokens

- Un token = une ligne `--nom: valeur;`.
- Lu : nom, valeur (sans le `;`), propriétés du groupe, numéro de ligne.
- Groupe : `/** @for padding, gap */` sur une ligne ; vaut pour les tokens suivants, jusqu'au prochain `@for`.
- Lecture ligne par ligne, pas un vrai parseur CSS : une déclaration sur plusieurs lignes n'est pas lue.

## Composants

- Commentaire de doc = le premier `/** … */` du fichier.
- Lu en lignes : texte sans le `*` du début, numéro de ligne ; lignes vides ignorées.
- `@variant tone info|danger` : nom, valeurs séparées par `|`. `@variant size? sm|lg` : optionnel.
- `@flag strong` : nom.
- Le texte libre après (`The severity.`) n'est pas gardé pour l'instant.
- Ligne incomplète ou tag inconnu : une erreur (voir Erreurs), la ligne n'est pas gardée.
- `@attr value string`, `@attr placeholder? string`, `@attr loading? lazy|eager` : nom, optionnel ou non, type tel qu'écrit.
- `@host Card` ou `@host Card|Dialog` : les seuls composants qui le rendent (il est privé).
- `@children` : tout contenu, sans texte après. `@children text` : texte seul. Sans ligne `@children` : rien.
- `@slot header CardHeader` : une place nommée. `header?` : peut rester vide. `CardBody+` : en prend plusieurs. Les deux ensemble (`@slot items? ListItem+`) : zéro ou plus. Ordre des lignes = ordre de rendu.
- Slots ou contenu libre, pas les deux. Contenu libre au milieu de slots = un slot dont le composant prend `@children`.
- Garde-fou : tout composant dans un slot déclare `@host`, et tout `@host` a son slot. Pas de composant public dans un slot.
- `@example` et son HTML : pas lus.
- `check` lit chaque composant ; seule la syntaxe du commentaire est vérifiée, pas encore le CSS.

## JSON

- `{ "version": 1, "tokens": […], "components": […] }`.
- Token : `name`, `value`, `properties`, `line`.
- Composant : `name` (`Badge`), `file`, `variants`, `flags`, `attrs`, `slots`, `children`, `hosts`.
- Attribut : `name`, `optional`, `type`, `line`.
- `children` : `"none"`, `"any"` ou `"text"`.
- Slot : `name`, `optional`, `component`, `multiple`, `line`.
- Les numéros de ligne sont dans le JSON (utile pour pointer vers la source).
- Manque encore : le tag (`span`), les styles, le texte de doc. Viendront avec la lecture du CSS.
- Le format découle des `struct` (`derive(Serialize)`) : changer une `struct` change le format.

## Code

- `src/main.rs` : les paramètres, `load` (lit, vérifie, s'arrête s'il y a des erreurs), `check`, `json`.
- `src/model.rs` : `Model` (tokens + composants), `build_model`.
- `src/sources.rs` : `read_sources` donne des `Sources` : le texte de `tokens.css` + les fichiers de composants (`file`, `source`), triés.
- `src/tokens.rs` : `Token`, `parse_tokens`, `check_tokens`, les tests.
- `src/component.rs` : `Component`, `Variant`, `Flag`, `Attr`, `Slot`, `Children`, `Count`, `parse_component` ; `doc_lines` en interne ; les tests.
- `src/slots.rs` : `check_slots`, les liens slot/host entre composants.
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
- `@slot` au lieu de `@children champ: Composant` ; `@children` ne sert qu'au contenu libre.
- `@host Card|Dialog` au lieu de `Card or Dialog`.
- Un slot ne prend que des composants privés (jig accepte aussi un composant sans `@parent`).
- Mots : « tag » = `@variant`… ; le tag HTML s'appellera `element`.
- Exemple : `example/design`, copie de celui de jig avec `@slot`. Celui de jig ne passe plus tel quel.
- `@host` au lieu de `@parent` : le mot qui va avec « slot » (Web Components). Vue/Svelte appellent « parent » celui qui fournit le contenu : l'inverse.
- Séparateurs : `|` entre des choix (`info|danger`, `Card|Dialog`), `,` entre les éléments d'une liste (`@for padding, gap`, comme en CSS). jig : espaces pour `@for`.
- `?` toujours sur le nom (`size?`, `placeholder?`, `header?`) ; pas de `:` ni de `*` dans `@slot`. jig : `@children header: CardHeader?`, `ListItem*`.
