# Plan

kachi est la réécriture en Rust de [jig](../jig), étape par étape. jig sert de référence pour le
comportement et les messages d'erreur (son `README.md`, `src/` et `test/kachi.test.ts`), pas de
modèle à copier : chaque étape peut simplifier.

Le but : kachi (Rust) lit le CSS, le vérifie, puis écrit ce qu'il a compris dans un format
intermédiaire (JSON). Les types React, Vite, Next… lisent ce format, en JS. D'abord `check`,
ensuite le format.

Chaque étape donne quelque chose qui se lance, et introduit une ou deux notions de Rust. L'ordre
va du plus simple à écrire au plus difficile : d'abord du texte pur, le vrai parsing CSS à la
phase 5 (fait : `cssparser`).

## Phase 0 : les bases de la CLI

- [x] 1. Afficher les paramètres : `Vec`, `String`, `println!`.
- [x] 2. Lire le fichier passé en paramètre et l'afficher : `fs::read_to_string`, `Result`.
- [x] 3. Gérer les erreurs (pas de paramètre, fichier introuvable, code de sortie) : `Option`, `match`.
- [x] 4. Une sous-commande `kachi check <dir>` et un message d'usage : `match` sur du texte.

## Phase 1 : lire un design system sur disque

- [x] 5. Lister les `components/*.css` d'un dossier : `read_dir`, `Path`, itérateurs.
- [x] 6. Charger en mémoire `tokens.css` et les composants : `BTreeMap`, remplacé depuis par une `struct Design`. (`global.css` et `index.css` : plus tard, voir phase 6.)
- [x] 7. `kachi check` affiche `ok: N components` : fonctions, premier module (`mod`).

## Phase 2 : les tokens

- [x] 8. Extraire les `--nom: valeur;` de `tokens.css` : découpage de chaînes, premiers tests (`#[test]`).
- [x] 9. Lire les groupes `/** @for padding gap */` et rattacher chaque token à ses propriétés.
- [x] 10. Premier diagnostic, au format de jig (`fichier:ligne  message [code]` puis `fix:`) : `struct Diag`, `impl Display`.

## Phase 3 : le commentaire de doc d'un composant

- [x] 11. Trouver le `/** … */` avant la règle et le découper en lignes.
- [x] 12. Lire `@variant tone info|danger`, `@variant size? sm|lg`, `@flag strong` : `struct Component`, `.next()` et `Option`, tuples, `continue`.
- [x] 13. Lire `@attr`, `@children`, `@parent` : `enum`, `enum` avec données, `derive(PartialEq)`. (`@example` : pas lu, voir « plus tard ».)
- [x] 14. Erreurs de syntaxe avec « did you mean » (distance entre deux mots) : paramètre `&mut`, `const` tableau, garde `if` dans un `match`, `'static`.

## Phase 4 : le format intermédiaire (avancé avant le CSS)

- [x] 15. `kachi json [dir]` écrit en JSON ce que kachi a compris (tokens, composants : variants,
  flags, attrs, children, parents) : premières dépendances (`serde`, `serde_json`),
  `derive(Serialize)`, `struct Model`. Avec `"version": 1`. S'il y a des erreurs : pas de JSON, code 1.
- [x] 16. Un lecteur en JS : `readers/react.mjs` écrit `design.ts`, les types et les fonctions React
  (`kachi json design | node readers/react.mjs > design.ts`). Sans dépendance, tests avec
  `node --test`. Le JSON porte l'attribut d'un variant et d'un flag (`attribute`).
- [x] 16c. Les événements : `@event click` déclaré par le composant, tout nom en minuscules (`tag-syntax`, `invalid-name`), `events` dans le JSON, `onClick` typé dans `design.ts`. La liste des événements connus est dans le lecteur React, pas en Rust. À rediscuter : voir NOTES.
- [x] 17. Lire le CSS avec `cssparser` (le découpage de la norme, celui de Servo), isolé dans le module `css` qui ne rend que des commentaires, des déclarations et des blocs. Ce que kachi ne sait pas lire est une erreur (`css-syntax`), jamais une lecture approximative. Deux passes (vérifier, regrouper), une seule erreur de syntaxe par fichier. `tokens.css` et le commentaire de doc passent par lui : `impl`, méthodes, `find_map`.
- [x] 18. Lire la règle racine `span[data-component="Badge"]` : élément (`element` dans le JSON), nom, attributs fixes (`fixed`). Le nom : majuscule au début, lettres et chiffres seulement, et le même que le fichier. Une seule règle par composant : closures, `Result` rendu par `read_css`.
- [x] 19. Relever les styles `&[data-tone="info"]`, `&[data-strong]`, `&:not([data-tone])` ; les autres formes de sélecteur imbriqué sont bornées (`selector-syntax`). Pas dans le JSON pour l'instant : `Result<_, &str>`, `ok_or`, récursion.
- [x] 20. Vérification croisée : chaque valeur déclarée a un style, chaque `data-*` stylé est déclaré, avec une valeur qui existe ; un `@attr` n'est pas aussi fixé dans le sélecteur : module `style`, closure `mut`, `if let … else if`.
- [x] 21. Relever les `var(--x)` : le token existe, et son `@for` couvre la propriété. Pas de valeur de repli, pas de propriété locale (pour l'instant) : module `vars`, `matches!`, `while let`.

## Phase 6 : le projet entier

- [x] 22. Pas d'`index.css` à écrire ni à vérifier : `kachi css [dir]` écrit la feuille de style, tous les fichiers en un, dans les couches `kachi.tokens` et `kachi.components` : module `stylesheet`, fonction qui rend un tuple.
- [x] 23. Les slots : cohérence entre `@slot` et `@host` (fait en avance, avec la revue du vocabulaire : `@slot`, `@host` au lieu de `@parent`, `Card|Dialog`, `type`, `children` en simple mot) : module `slots`, durée de vie `'a`, `#[serde(skip)]`.
- [x] 24. Pas de `global.css` : le thème va dans `tokens.css` (`color-scheme` dans `:root`, et `:root[data-theme="dark"]`). `tokens.css` devient borné lui aussi (`file-syntax`) : `strip_prefix`, `and_then`, `or_else`. Le `body` et le reset restent à la page : à revoir avec une vraie application.
- [x] 25. Tests d'intégration (`tests/cli.rs`) : le vrai binaire lancé sur `example/design` et sur un design system cassé (`tests/broken`) : les trois commandes, ce qu'elles écrivent, les codes de sortie 0, 1, 2. Dossier `tests/`, `std::process::Command`, `env!`.

## Publication (npm)

Un seul paquet, `npm/kachi` : kachi compilé en WebAssembly, lancé par Node, avec les lecteurs.
Les étapes P1 à P6 racontent le premier essai, un paquet par plateforme avec le binaire natif,
abandonné à P7.

- [x] P1. Le paquet de plateforme de ce Mac : `npm/darwin-arm64`, binaire copié à la main.
- [x] P2. Le paquet principal `npm/kachi` et son script `bin/kachi.js`.
- [x] P3. Essai en local : les deux `.tgz` de `npm pack` dépliés dans un `node_modules`, puis `npx kachi check`. (Pas par `npm install` : `allow-file = none` dans `~/.npmrc`. Le choix du paquet par `os`/`cpu` se vérifiera à la première publication.)
- [x] P4. Les autres plateformes : darwin-x64, linux-x64 et linux-arm64 (musl), win32-x64. Sans binaire pour l'instant : la CI les compile (P5).
- [x] P5. Un workflow GitHub qui compile chaque cible à chaque tag `v*` : `.github/workflows/release.yml`. Lancé sur le tag d'essai `v0.1.0-test2` : cinq jobs verts, chaque binaire répond `ok` sur `example/design`, un artefact par paquet.
- [x] P5b. Le paquet `kachi` livre aussi les lecteurs (`readers/react.mjs`, `readers/vite.mjs` et ses types), copiés par le workflow. Essai en local comme P3 : `example/app` construite avec le plugin importé de `kachi/readers/vite.mjs`, sans `command`.
- [x] P6. Le workflow publie sur npm ; un seul numéro de version, celui de `Cargo.toml` (`npm/version.js`). Lancé à blanc sur GitHub (à la main, sans tag) avec les six paquets : vert. Jamais publié sous cette forme : remplacé par P8.
- [x] P7. Un seul paquet : kachi en WebAssembly, lancé par Node (`mise run wasm`, `npm/kachi/run.mjs`). Les cinq paquets de plateforme sont supprimés ; P1, P4, P5 et la liste de P6 ne valent plus. Les lecteurs sont dans `npm/kachi/readers/`, et le plugin Vite appelle kachi sans lancer de programme.
- [ ] P8. Le workflow en un seul job, pour ce paquet seul : écrit, essayé en local dans un clone neuf. Lancé à blanc sur GitHub (à la main, sans tag) : vert, `npm publish --dry-run` réussi. Reste, pour la première vraie version : `npm trust` pour `kachi`, puis le premier tag.

## Phase 6b : une vraie application

- [x] 26. `example/app` : une petite application Vite + React qui utilise `example/design` (`npm run design` écrit `src/design.css` et `src/design.ts`). Ce qu'elle a montré est dans NOTES.
- [x] 27. `@value progress number` : une valeur libre, posée sur l'élément comme `--progress`. Lue par un `var()` (`unstyled`), sans collision avec un token (`duplicate`) : module `values`. Le `@property` est facultatif.
- [x] 28. `base.css` : le reset et la page, un fichier optionnel et borné (`file-syntax`), dans sa couche `kachi.base`. Pas de `*` ni de reset global. Les cinq conditions pour qu'une forme entre dans kachi sont en tête de NOTES.
- [x] 29. Un plugin Vite (`readers/vite.mjs`) : écrit `design.css` et `design.ts` au démarrage, puis à chaque CSS modifié ; les erreurs de kachi s'affichent sur la page. `example/app` l'utilise.
- [x] 30. Un token déclaré deux fois est une erreur (`duplicate`).
- [x] 31. Plus de `data-theme` : `tokens.css` ne tient que `:root`. La page force un thème avec `color-scheme` sur sa racine.
- [x] 32. Moins de codes d'erreur : 33 → 21 (`tag-syntax`, `file-syntax`, `selector-syntax`, `slot-host`, `duplicate`). Les messages et les fix ne changent pas ; la liste est dans NOTES.
- [x] 33. Un `data-*` fixe dans le sélecteur est une erreur (`selector-syntax`) : c'est l'espace des variants et des flags.
- [x] 34. Le lecteur React écrit chaque `@attr` avec `satisfies` : tsc refuse un type que React n'accepte pas pour cet attribut de l'élément (`@attr href number`). Rien ne change en Rust.
- [x] 35. `@fixed type="checkbox"` : les attributs fixes quittent le sélecteur pour le commentaire. La racine est toujours `element[data-component="Nom"]` ; `fixed-attr` devient un `duplicate` (20 codes). Le JSON garde `fixed`, avec la ligne.
- [x] 35b. `@fixed` est retiré : les attributs fixes reviennent dans le sélecteur (`input[type="checkbox"][data-component="Checkbox"]`), pièces comprises. kachi doit marcher aussi bien en HTML + CSS seuls qu'en JSX, et `@fixed` ne tenait que par un lecteur. `fixed-attr` revient (20 codes) ; le JSON garde `fixed`, sans la ligne.
- [x] 35c. Un attribut fixe sans valeur : `select[multiple][data-component="MultiSelect"]`. `"value": null` dans le JSON ; le lecteur React écrit `multiple: true satisfies …`, et tsc refuse un attribut qui n'est pas booléen (`img[alt]`) : `Option<String>` dans une `struct`, `match` sur une référence (`&fixed.value`).

## Phase 6c : les pièces imbriquées

Un composant privé s'écrit dans la règle de son hôte (`& > h2[data-component="CardHeader"] { … }`)
au lieu d'un fichier à lui avec `@host`. Le pourquoi est dans NOTES.

- [x] 35. Une pièce est reconnue : la règle imbriquée `& > h2[data-component="CardHeader"]` n'est plus une erreur, son sélecteur est vérifié comme celui d'un composant. Ce qu'elle contient n'est pas encore lu : une `struct` rendue par une fonction (`Result<Head, Diag>`), un `&str` rendu sans copie.
- [x] 36. La pièce est un composant : son commentaire `/** … */` juste au-dessus d'elle, ses styles et ses `var()`, vérifiés comme ceux d'un composant, à toute profondeur. Pas encore dans le JSON : type récursif (`Vec<Component>` dans `Component`), `Option::take`, constructeur `Component::new`.
- [x] 37. `@slot header?` dans le commentaire de la pièce : le nom de sa place chez l'hôte et un signe au plus (`?` zéro ou un, `+` un ou plusieurs, `*` zéro ou plusieurs). Une pièce sans `@slot`, un `@slot header` sur le composant d'un fichier (`slot-host`), un nom déjà pris chez l'hôte (`duplicate`) : une `struct` dans un `Option` (`Option<Place>`), lue par référence (`if let Some(place) = &part.place`).
- [x] 38. Un slot porte son composant : l'hôte tire ses slots de ses pièces, dans leur ordre. `@host`, `@slot header? CardHeader` sur l'hôte, `slots.rs` et `unknown-component` disparaissent ; `slots-and-content` vaut pour les pièces ; un nom de composant est unique dans tout le design system, pièces comprises (`duplicate`). `example/design` en pièces imbriquées (43 fichiers → 27). Le JSON suit les `struct` : plus de `hosts`, `component` est un objet. README à jour, sauf la partie React : `#[serde(flatten)]`, `take()` pour déplacer la place dans le slot.
- [x] 39. Le lecteur React lit le composant dans le slot : chaque hôte, puis ses pièces, à toute profondeur. `design.ts` de l'exemple garde les mêmes 88 blocs, dans un autre ordre ; `example/app` se construit et tsc l'accepte. Rien ne change en Rust.
- [x] 40. Les messages d'erreur et leur `fix` relus avec des pièces sous les yeux (42 cas déclenchés à la main) : le sélecteur d'une pièce est montré comme écrit (`& > h2`) avec un `fix` de pièce ; une pièce écrite deux fois est un `duplicate` ; un `@slot` illisible ne donne plus deux erreurs ; les erreurs de style nomment le composant (`in the doc comment of CardHeader`). Un paramètre `Option<&str>` lu avec `unwrap_or`, une garde de `match` (`Some(_) if …`), `continue` depuis un `match`.
- [x] 41. Une pièce dans un état de son hôte : `&[data-tone="danger"] > h2[data-component="CardHeader"] { … }`, après la déclaration de la pièce. Avant le `>`, un état de l'hôte, vérifié comme le sien (et qui compte comme son style) ; après, une pièce déjà déclarée ; dedans, des déclarations vérifiées comme celles de la pièce. Une seule écriture : la forme imbriquée (`&:hover { & > h2[…] }`) reste un `duplicate`, dont le `fix` montre celle-ci. `iter_mut().find(…)` pour modifier un élément d'un `Vec`, une fonction qui rend deux `&str` (`Option<(&str, &str)>`).
- [x] 42. Une pièce se déclare directement dans la règle de son hôte : dans `&:hover { … }` ou un `@media`, la déclaration est refusée (`file-syntax`), avec un `fix` qui dit où va le `@media` et comment écrire l'état. Un `enum` à trois cas à la place d'un booléen (`Within::Rule`, `Nested`, `Beside`), `#[derive(Clone, Copy)]` pour le passer par valeur.
- [x] 43. Une pièce n'a plus de nom à elle : son sélecteur nomme sa place, `& > h2[data-slot="header"]`, et le HTML écrit `<h2 data-slot="header">`. Le nom d'une place est local à son hôte. `@slot optional`, `@slot multiple` ou les deux dans le commentaire de la pièce, rien pour « exactement une » : le commentaire devient facultatif. Le nom du composant est dérivé (`Card` + `header` = `CardHeader`), pour le JSON et les lecteurs. `@variant slot`, `@flag component` refusés. `example/design` migré par un script. Les champs d'une `struct` déplacés un par un (`head.element`, `head.fixed`, `head.name`), une boucle `for` avec `match` et gardes (`"optional" if !optional`).
- [x] 44. Le lecteur React écrit `data-slot` sur une pièce, et prend la description de la pièce comme texte du slot. `example/app` se construit, tsc l'accepte, la page est stylée.
- [x] 45. Les erreurs nomment une pièce par ce que le fichier écrit : `header of Card`, `cells of row of head of Table`, au lieu du nom dérivé (`CardHeader`). Un nom dérivé déjà pris dit de quelle pièce il vient. Le nom dérivé reste dans le JSON et pour les lecteurs. Pas de notion Rust nouvelle : un champ de plus, hors du JSON (`label`).
- [x] 46. Dans le lecteur React, l'hôte écrit ses pièces lui-même : `createElement("h2", { "data-slot": "header" }, props.header.children)`, à toute profondeur. Une pièce garde son type de props, exporté, et n'a plus de fonction. `design.ts` de l'exemple : 43 fonctions → 27, 662 lignes → 550. Rien ne change en Rust ni pour une vue.
- [x] 47. Une pièce n'a plus de nom : `part_name`, `check_names` et l'erreur d'un nom dérivé déjà pris sont partis ; dans le JSON, le composant d'une pièce n'a pas de `name`. Le lecteur React écrit les props d'une pièce dans le type de son hôte : `header?: { children: string }`. Notion Rust : `#[serde(skip_serializing_if = "String::is_empty")]`, un champ écrit dans le JSON seulement quand il a une valeur.
- [x] 48. Le lecteur React écrit un tableau simple pour une place multiple : `bodies: readonly Keyed<{ … }>[]`, qu'un `.map` peut remplir. Les quatre arités restent dans le CSS et le JSON.

## Phase 6d : uniformiser le langage

Revue du langage du 2026-12-09 : rien n'est publié, tout peut changer. Quinze changements du langage (les pas 62 et 63 sont une review et un test), du plus simple
au plus gros.

- [x] 49. `@event` est retiré : kachi n'y vérifiait rien. Plus d'`events` dans le JSON ; le lecteur React donne à chaque composant et à chaque pièce les gestionnaires de son élément (`Handlers<"button">`), et refuse une prop nommée comme un gestionnaire (`onTop`). Rust : seulement du code en moins.
- [x] 50. `@value` devient `@var` : `@attr value string` et `@value progress number` se lisaient mal côte à côte. Dans le JSON, `vars`. En Rust, deux renommages : ce que le commentaire déclare (`Var`, `vars`, `vars.rs`) et ce qu'une déclaration lit (`Read`, `reads`, `reads.rs`). Pas de notion Rust nouvelle : renommer un type, un champ et un module (`mod`, `use crate::…`).
- [x] 51. Trois arités : `@slot optional` ou `@slot multiple`, jamais les deux (`tag-syntax`) ; `multiple` est une liste qui peut être vide. Dans le JSON, un seul champ : `"arity": "one" | "optional" | "multiple"` (`enum Arity`, à la place de deux booléens). Le lecteur React n'écrit plus de place multiple facultative. Un `match` sur un tuple de deux `Option`, un motif « ou » dans un `Some`.
- [x] 52. Un seul format de nom, celui du HTML : `@flag full-width`, `data-slot="header-row"`, `@var max-width` ; un attribut garde en plus ses majuscules (`viewBox`). Plus de conversion dans le langage (`hyphenated`, `name_of` partis). Le camelCase est l'affaire du lecteur React, qui refuse deux props du même nom. Rust : `split` puis `all` sur les morceaux, `starts_with` avec une closure.
- [x] 53. Tout attribut stylé est déclaré : `&[aria-selected="true"]` demande `@attr aria-selected true|false` (`undeclared-style`, `unknown-value`, `wrong-style`). `boolean` veut dire présent ou absent, comme en HTML, et se style seul (`&[open]`). Un attribut fixe ne se style pas dans la règle. Rust : une fonction qui rend `Option<Diag>`, un `match` sur un tuple avec des gardes, l'emprunt de `diags` par une closure.
- [x] 54. Un seul tag pour tout attribut : `@attr data-tone info|danger`, `@attr data-strong boolean`, `@attr href? string`. `@variant` et `@flag` sont partis (cinq tags), `variants` et `flags` aussi dans le JSON. Une seule vérification du style ; un `data-*` est un ensemble ou `boolean` et doit être stylé ; un `boolean` ne prend pas de `?` ; un ensemble a au moins deux valeurs. Rust : des méthodes sur une `struct` (`impl Attr`), `strip_prefix`, `as_deref`.
- [x] 55. `@example` est retiré : kachi ne le lisait pas, et sa vérification est abandonnée. Quatre tags ; `@example` donne `unknown-tag`. Les exemples de `example/design` sont partis avec lui.
- [x] 56. Les lignes sous un tag sont la suite de son texte : une ligne par valeur sous `@attr data-tone info|danger`, gardées dans `doc` et écrites par le lecteur React dans le commentaire de la prop. Sous `@slot`, une erreur. Rust : une méthode qui rend `Option<&mut String>`, `last_mut()`, `&'static str`.
- [x] 57. Le lecteur React écrit `boolean` pour un ensemble `true|false` : `aria-invalid={invalid}`, et React écrit `"true"` ou `"false"`. Le CSS et le JSON ne changent pas.
- [x] 58. Le lecteur React donne `value` et `defaultValue` à tout `select` et `textarea`, sans rien déclarer : ce n'est pas un attribut HTML. `@attr value` y est refusé par le lecteur. Vérifié sur React 19.3.1, react.dev et MDN.
- [x] 59. Les noms partagés sortent du Rust : kachi ne refuse plus que le même attribut, le même var ou la même place déclarés deux fois. Deux props du même nom (`data-title` et `title`, un attribut et une place) sont refusées par le lecteur React, qui le faisait déjà. `src/` ne sait plus rien d'un lecteur.
- [x] 60. L'élément est nommé comme un attribut du navigateur : `foreignObject` et `clipPath` passent, `DIV` reste refusé.
- [x] 61. Le nom d'un composant s'écrit comme le HTML : `data-component="date-picker"` dans `components/date-picker.css`. Une seule règle de nom (`is_name`). Le lecteur React écrit `DatePicker` ; les 27 fichiers de l'exemple sont renommés.
- [x] 62. Review : le `fix` de `wrong-name` ne propose plus un nom invalide ; `handlers` est écrit sans global (un composant `object` cassait `design.ts`) ; le premier exemple du README passe `kachi check` ; le tri des composants a un test.
- [x] 63. Le `design.ts` généré passe par tsc dans les tests (`npm/kachi/readers/tsc.test.mjs`) : celui de l'exemple avec son application, et celui de `tests/react`, des composants nommés d'après ce que le fichier utilise lui-même. Le workflow installe `example/app` avant les tests.
- [x] 64. Un var s'écrit comme le CSS le lit : `@var --progress number`. Dans le JSON, `name` vaut `--progress` et `property` est parti. Le lecteur React en tire la prop `progress`.
- [x] 65. Chaque pièce écrit `@slot one`, `@slot optional` ou `@slot multiple` : plus de défaut. Une pièce sans la ligne : `part-without-slot`.

## Phase 7 : plus tard

- Les autres lecteurs du format, en JS : Next.
- `kachi fmt`, `kachi add layout`.
- Vérifications avancées : `@property`, rôles ARIA, valeurs
  littérales, focus. À trier avec la condition 5 de NOTES : la cohérence, pas les bonnes pratiques.
- ESLint, le runtime JSX.
- L'import d'un composant depuis son CSS (content mapper de tsc 7.1 et plugin Vite) : essayé, écarté pour sortir kachi au plus simple. Voir NOTES.
