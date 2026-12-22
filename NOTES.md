# Notes

Ce que kachi fait aujourd'hui. Ce qui reste à faire : [PLAN.md](PLAN.md).

## Quand une forme entre dans kachi

kachi accepte une liste de formes. Une nouvelle y entre quand les cinq conditions sont vraies :

1. Il y a un cas réel : un composant ou une page sous les yeux, qu'on ne peut pas écrire autrement. Pas « quelqu'un pourrait vouloir ».
2. kachi sait dire ce qu'il vérifie dessus : la forme arrive avec sa règle (ce qu'elle veut dire, ce qui est une erreur). S'il ne peut que la laisser passer, c'est non.
3. Elle n'ouvre pas un contournement : elle ne permet pas de faire autrement ce qu'une règle existante interdit.
4. Aucune forme existante ne le dit déjà : une seule façon d'écrire chaque chose.

5. Elle fait partie de ce que kachi promet : ses formes, et la cohérence entre ce qui est déclaré, stylé et les tokens. kachi ne juge pas la qualité du CSS écrit dans ces formes : on fait confiance à ceux (personnes ou agents) qui l'écrivent, et d'autres outils le font (stylelint, axe). Sinon il faudrait y mettre mille bonnes pratiques. « kachi dit ok à quelque chose qui ne marche pas » ne suffit pas à faire entrer une vérification : il faut qu'elle porte sur ses propres formes.
   - Non : l'`initial-value` d'un `@property` contre son `syntax`. Le navigateur l'ignore en silence et le `@var` ne fait plus rien, mais c'est du CSS bien ou mal écrit : confiance à qui l'écrit (décidé le 2026-12-05).
   - Non, même si kachi dit « ok » à tort : ce qui dépend d'une norme ou d'une bibliothèque qui évolue. `@event close` sur un `div` était vérifié (`wrong-event`), puis retiré : la règle venait des types de React, kachi aurait dû suivre leur rythme. C'est tsc qui le signale, dans `design.ts`, avec la version de React du projet.
   - Non : « un composant qui fixe une taille déclare `box-sizing` », un contraste, un `:focus-visible`.
   - Borner une forme (pas de sélecteur descendant, pas de `:is()`) n'est pas une bonne pratique : c'est ce qui rend la vérification possible.

- Règle de Vincent (2026-12-09) : kachi doit fonctionner aussi bien en HTML + CSS seuls qu'en JSX. Lu par Claude comme : ce qu'une forme garantit ne doit pas dépendre d'un lecteur. `@fixed` est sorti pour ça (voir « Attributs fixes »).
- Un « non » ne bloque personne : le CSS de l'application, hors des couches, gagne sur tout. La promesse est « ce qui est dans le design system est vérifié », pas « on ne peut rien faire d'autre ». Chaque erreur dit donc comment l'écrire autrement.
- Ce que la règle ne décide pas : un cas réel dont la vérification coûterait cher ; à partir de combien de « non » on abandonne l'outil. Là, c'est un jugement.
- Exemples : `:is(…)` non (4) ; `var(--x, 8px)` non (3) ; `@var size length` pas encore (1).
- Chaque décision est notée ici avec sa raison, pour qu'un « non » soit facile à revoir.

## Commande

- `kachi check [dir]` : `dir` = le design system, dossier courant par défaut.
- `kachi json [dir]` : écrit le modèle en JSON sur la sortie standard. S'il y a des erreurs : les erreurs, pas de JSON, code 1.
- Autre commande ou rien : message d'usage, code 2.
- `check` sans erreur : `ok: 43 components, 30 tokens`, code 0.
- Avec erreurs : chacune sur trois lignes, une ligne vide entre elles, puis `N errors` (`1 error`), code 1.

## Erreurs

- Format : `fichier:ligne`, puis `  error  message  [code]`, puis `  fix    …`.
- Couleurs seulement si la sortie d'erreur est un terminal et que `NO_COLOR` n'est pas défini.
- `css-syntax` : CSS que kachi ne sait pas lire : bloc, chaîne, commentaire ou parenthèse non fermés, `}` en trop, ni déclaration ni règle (`color red;`, `color red: blue;`, `@import "a.css";`).
- Une seule `css-syntax` par fichier, et rien d'autre n'est lu dans ce fichier. Si quelque chose n'est pas fermé, c'est lui qui est signalé (le plus à l'intérieur).
- Une propriété = un seul nom, suivi de `:`.
- 20 codes (33 avant le 2026-12-08). Un code nomme la famille ; le message et le fix disent le cas. Personne ne désactive une règle par son code, donc pas besoin d'un code par cas.
- `file-syntax` : un fichier qui tient autre chose que sa forme. `tokens.css` : autre chose que `:root { … }` avec des tokens et `color-scheme`. `base.css` : un autre sélecteur que `html`, `body`, une propriété personnalisée, une règle imbriquée. Un composant : pas de règle, ou à côté de sa règle une deuxième règle, une déclaration, ou un `@…` autre que `@keyframes`, `@property`, `@font-face`. Une pièce déclarée dans une règle imbriquée (`&:hover { … }`, `@media`) au lieu de la règle de son hôte.
- `selector-syntax` : un sélecteur que kachi ne lit pas. Celui de la règle n'est pas `element[attr="valeur"]…[data-component="Nom"]` (ou `[attr]` sans valeur) : valeur sans guillemets, `data-component` pas en dernier, attribut écrit deux fois, élément en majuscules, `[style="…"]` ou `data-*` fixe, tout le reste (`:hover`, `.classe`, espace, virgule). Un sélecteur imbriqué : sans `&`, un autre élément (`& svg`, `& > h2`), `.classe`, `#id`, attribut sans guillemets ou en partie (`^=`), attribut caché dans `:is(…)`/`:has(…)`, `:not()` avec autre chose qu'un seul attribut. Une pièce dans un état de son hôte (`&[data-tone="danger"] > h2[…]`) que l'hôte n'a pas déclarée au-dessus.
- `undeclared-style` : un attribut stylé sans `@attr` (did you mean). Le `fix` écrit la ligne : `@attr data-tone info|…`, `@attr data-strong boolean`, et pour `&[href]` les deux possibles (`boolean` ou `href? string`).
- `unknown-value` : `[data-tone="dangr"]`, `[aria-selected="yes"]` : valeur que l'ensemble de l'`@attr` n'a pas (did you mean).
- `wrong-style` : le style ne va pas avec le type déclaré : ensemble sans valeur (`&[data-tone]`), `&:not([data-tone])` sur un attribut obligatoire, `boolean` avec une valeur, `string` ou `number` avec une valeur, attribut fixe stylé dans la règle.
- `unstyled` : une valeur d'un `@attr data-*` sans style, ou un `data-*` `boolean` sans style ; un `@var` que rien ne lit.
- `unknown-token` : `var(--x)` qui n'est ni un token ni un `@property` du fichier (did you mean).
- `token-not-for` : un token dans une propriété que son `@for` ne liste pas ; le fix cite les tokens faits pour cette propriété.
- `var-syntax` : un `var()` qui n'est pas `var(--nom)` : valeur de repli (`var(--x, 8px)`), vide, pas un nom.
- `local-property` : une propriété personnalisée déclarée dans un composant (`--card-gap: 8px;`).
- `wrong-name` : le nom dans le sélecteur n'est pas celui du fichier.
- `fixed-attr` : un `@attr` déjà fixé dans le sélecteur.
- `token-without-for` : token sans `@for` au-dessus de lui.
- `unknown-tag` : tag inconnu dans un commentaire de doc (`@atr`) ; propose le plus proche à 2 lettres près.
- `tag-syntax` : une ligne de tag que kachi ne sait pas lire. Incomplète (`@attr data-tone`, `@attr`, `@slot`) ; une valeur vide ou écrite deux fois (`info||danger`) ; un type d'`@attr` inconnu ou un ensemble d'une seule valeur ; `boolean` avec un `?` ; un `data-*` de type `string` ou `number` ; `@var` avec un autre type que `number` ; `@attr style` ; du texte après la déclaration sans ` - ` (`@attr data-tone info | danger`) ; `@slot` avec autre chose que `optional` ou `multiple`, les deux ensemble, ou du texte.
- `invalid-name` : nom mal formé (aussi pour le nom dans le sélecteur). Attribut, var, slot : comme le HTML l'écrit, des minuscules et des chiffres, en mots joints par des tirets (`data-tone`, `aria-label`, `max-width`, `header-row`) ; un attribut du navigateur garde en plus ses majuscules (`viewBox`), pas un `data-*` (`data-fullWidth`). `@attr data-slot`, `@attr data-component` : lus par kachi. Voir « Fait (52) ».
- `duplicate` : déclaré deux fois. Le même attribut, le même var, la même place dans un composant ; un nom de composant dans le design system ; `@content` ou `@slot` ; un token ; un `@var` qui porte le nom d'un token. Les noms ne sont plus partagés entre attributs, vars et slots (pas 59) : c'est l'affaire des lecteurs.
- `slots-and-content` : `@content` sur un composant qui a des pièces.
- `slot-host` : un `@slot` sur le composant d'un fichier, qui ne remplit aucune place. (Une pièce sans `@slot` n'est plus une erreur : sa place en prend exactement une.)
- Revu le 2026-12-08 et gardé : `&:not([data-tone])` sur un variant obligatoire (le commentaire et le CSS se contredisent : le miroir de `unstyled`) ; l'élément en minuscules (le lecteur React écrit `ComponentProps<"div">`). (`@host`, gardé ce jour-là, a disparu le même jour avec les pièces imbriquées.)
- Ordre : `tokens.css`, puis chaque composant par nom de fichier, puis les noms de composants écrits deux fois.

## Fichiers lus

- `tokens.css` : obligatoire.
- `components/*.css` : un fichier par composant ; le reste du dossier est ignoré.
- `global.css`, `index.css` : n'existent pas dans kachi (voir « La page », « Thème » et « Feuille de style »).
- Fichier illisible : `kachi: <chemin>: <erreur>`, code 2, pas de panic.

## Tokens

- Un token = une déclaration `--nom: valeur;` dans une règle de `tokens.css` (`:root { … }`).
- Lu : nom, valeur (sans le `;`), propriétés du groupe, numéro de ligne.
- Groupe : `/** @for padding, gap */`, sur une ou plusieurs lignes ; vaut pour les tokens suivants, jusqu'au prochain `@for`.
- Lu par le module `css` : valeur sur plusieurs lignes, plusieurs tokens sur une ligne, `;` dans une URL : tout est lu.
- Un `@for` vaut jusqu'au suivant, dans la même règle (pas d'une règle à l'autre).

## Composants

- Commentaire de doc = le premier `/** … */` du fichier, hors des règles (un `/**` dans une chaîne ou dans une règle ne compte pas).
- Lu en lignes : texte sans le `*` du début, numéro de ligne ; lignes vides ignorées.
- `@attr data-tone info|danger`, `@attr data-strong boolean`, `@attr href? string` : un seul tag pour tout attribut, nommé comme le HTML l'écrit (voir « Un seul tag »). Nom, `?` ou non, type tel qu'écrit : `string`, `number`, `boolean` ou un ensemble d'au moins deux valeurs.
- `boolean` : présent ou absent, jamais de `?` ; dans le JSON, `optional` est toujours vrai. Un `data-*` est un ensemble ou `boolean`.
- Le texte d'un tag va après un tiret : `@attr data-tone info|danger - The severity.` Gardé dans `doc`. Sans tiret : erreur. Le texte avant le premier tag : `description` du composant, lignes jointes par un espace.
- Ligne incomplète ou tag inconnu : une erreur (voir Erreurs), la ligne n'est pas gardée.
- `@slot optional` ou `@slot multiple` ne prend pas de texte : ce que dit une place, c'est la description de sa pièce.
- `@content` : tout contenu. `@content text` : texte seul. Les deux peuvent avoir ` - texte` (`contentDoc` dans le JSON). Sans ligne `@content` : rien.
- `@slot optional`, `@slot multiple` ou les deux, dans le commentaire d'une pièce : combien sa place en prend. Le nom de la place est dans le sélecteur (`data-slot`). Voir « Pièces imbriquées ».
- Pièces ou contenu libre, pas les deux. Contenu libre au milieu de pièces = une pièce qui prend `@content`.
- `@example` n'est plus un tag (retiré le 2026-12-09, décidé avec Vincent : « on abandonne example », puis « Oui, retire-le »). Il n'était pas lu, et sa vérification, prévue au pas 55, est abandonnée ; Vincent n'a pas donné de raison. Quatre tags : `@attr`, `@var`, `@slot`, `@content`. `@example` donne `unknown-tag`. Les 21 `@example` de `example/design` (19 fichiers) sont partis ; ils restent dans l'historique git (commit 92e7edd).
- Les lignes sous un tag sont la suite de son texte (pas 56, décidé avec Vincent le 2026-12-09) : `Badge` et `Button` écrivent sous leur `@attr` une ligne par valeur (`- info: a neutral fact`), que kachi perdait en silence. Dans `doc`, une ligne du commentaire = une ligne, séparées par `\n` ; chaque ligne sans son retrait (`doc_lines` le retire). Sous `@attr`, `@var`, `@content`. Sous `@slot` : `tag-syntax`, une fois (une place n'a pas de texte, c'est la description de sa pièce). Sous une ligne que kachi n'a pas su lire : laissées, sans deuxième erreur. Le lecteur React écrit un commentaire de plusieurs lignes. La description, elle, reste jointe par des espaces.
  - Rust : une méthode qui rend `Option<&mut String>` (`text_of`), `last_mut()`, `&'static str` pour garder le tag d'une ligne à l'autre.
- `check` lit chaque composant : le commentaire et la règle racine. Les styles dans la règle : pas encore.
- Règle racine : `span[data-component="Badge"]`. Les attributs avant `data-component` sont fixes (`type`, `role`, `aria-…`) : sur chaque instance, jamais une prop.
- Guillemets simples ou doubles acceptés (même sens en CSS) ; sans guillemets : refusé.
- Les `@keyframes`, `@property`, `@font-face` à côté de la règle sont acceptés mais pas lus.
- Sélecteur imbriqué accepté : `&` puis `[nom]`, `[nom="valeur"]`, `:not([nom])`, `:etat`, `::pseudo-element`, `:fonction(…)` sans attribut dedans ; plusieurs séparés par des virgules. Les `@media` etc. dans la règle : leur contenu est lu pareil.
- Regrouper des valeurs : `&[data-tone="a"], &[data-tone="b"]` (pas `:is([…], […])` comme jig : une seule façon).
- Les attributs stylés sont gardés (`styled` : attribut, valeur, `not`, ligne) mais pas dans le JSON : aucun lecteur n'en a besoin pour l'instant.
- Vérification croisée (`src/style.rs`), seulement si le fichier n'a aucune autre erreur (pas de cascade).
- Plus de conversion de nom : le commentaire écrit l'attribut (`data-full-width`). Seul le nom partagé retire `data-` (`data-tone` est donné comme `tone`).
- Tout attribut stylé est comparé aux `@attr` (voir « Attributs stylés » et « Un seul tag »). Dans l'autre sens, seul un `data-*` doit être stylé : il n'existe que pour le style.
- Toute valeur d'un `data-*` doit avoir un style, même le look « de base » (comme jig). Un `:not([data-tone="info"])` ne compte pas comme style de `info` ; un `:not([data-strong])` compte comme style du booléen.
- `var()` (`src/reads.rs`) : relevés dans toutes les déclarations du fichier, à toute profondeur (`calc(var(--a) * 2)`, `@media`, `@keyframes`). Pas dans une chaîne ni dans `url()`.
- Pas de valeur de repli : un token a toujours une valeur.
- Propriétés locales refusées pour l'instant : elles permettraient de contourner le `@for` (`--pad: var(--color-fg); padding: var(--pad)`). À décider : les lire et suivre l'indirection, ou rester sans.
- `@property --progress` à côté de la règle : utilisable en `var()` dans ce fichier seulement, sans contrôle de propriété. (jig : global à la page.)
- Pas fait : `var()` dans les valeurs de `tokens.css` (un token qui en cite un autre) ; valeur littérale là où des tokens existent (`padding: 13px`).
- Valeurs d'un ensemble : chacune écrite une fois, aucune vide, au moins deux. Un `data-*` fixé dans le sélecteur : refusé, c'est la vue qui le choisit (voir « Attributs fixes »).

## Pièces imbriquées (décidé le 2026-12-08 ; `data-slot` depuis le 2026-12-09, voir « Fait (43) » : les exemples d'avant écrivent encore `data-component="CardHeader"` et `@slot header?`)

- Un composant privé (une pièce) s'écrit dans la règle de son hôte : `& > h2[data-component="CardHeader"] { … }`. Il n'a plus de fichier ni de `@host`.
- Pourquoi : l'imbrication dit toute seule ce que `@slot` et `@host` disaient chacun de son côté. Plus de `slot-host`, plus de vérification entre fichiers ; le sélecteur ne s'applique que dans l'hôte.
- Ce que l'imbrication ne dit pas reste dans un commentaire, au-dessus de la pièce : sa description, ses tags, et `@slot header?` (le nom de la place, `?`, `+`). L'ordre des pièces est l'ordre de rendu.
- Renoncement : une pièce pour deux hôtes (`@host Card|Dialog`) s'écrit deux fois. Rien ne s'en servait dans `example/design` (16 `@host`, tous à un seul hôte).
- Rien n'est publié : le JSON change aussi (un slot porte son composant).
- Fait (35) : `part_selector` reconnaît `& >` et rend le reste, lu par `read_head` comme le sélecteur d'un composant. Le contenu de la pièce n'est pas lu.
- Fait (36) : la pièce est un `Component` dans `parts` de son hôte (`#[serde(skip)]` : pas dans le JSON avant le pas 40). Son commentaire est le `/** … */` juste au-dessus d'elle : un autre élément entre les deux (une déclaration, un commentaire simple) et il n'est plus le sien. `check_component` (dans `model.rs`) vérifie le composant puis ses pièces. Un `@property` à côté de la règle vaut pour toutes les pièces du fichier (`share_registered`).
- Fait (37) : `@slot header?` dans le commentaire de la pièce, sans nom de composant : `Place` (`name`, `optional`, `multiple`, `doc`, `line`) dans `place` de la pièce. Un signe au plus, décidé avec Vincent le 2026-12-08 : rien (un), `?` (zéro ou un), `+` (un ou plusieurs), `*` (zéro ou plusieurs). `items?+` est écarté : deux signes à combiner, et un autre sens en regex. `*` est le seul cas optionnel sans `?`.
  - Le nom de la place est un nom de l'hôte : comparé à ses variants, flags, attributs, valeurs et aux autres places (`names`, gardé sur le composant après la lecture du commentaire) : `duplicate`.
  - `slot-host` change de sens : une pièce sans `@slot` (sur la ligne de la pièce), ou un `@slot header` sur le composant d'un fichier, qui n'a pas d'hôte.
- Fait (38) : `Slot { place, component }` : le slot possède sa pièce, `Component.slots` remplace `parts`. La place est lue dans `place` de la pièce, puis déplacée dans le slot (`take()`) ; en JSON ses champs sont ceux du slot (`#[serde(flatten)]`). `@host`, l'ancien `@slot`, `hosts`, `slots.rs`, `unknown-component` : supprimés.
  - `slots-and-content` : un composant avec `@content` et des pièces ; dit une fois, sur la ligne de `@content`.
  - (Retiré au pas 47 : une pièce n'a plus de nom.) Un nom de composant est unique dans tout le design system, pièces comprises (`check_names` dans `model.rs`, `duplicate`). Choix de Claude, à confirmer : le sélecteur imbriqué permettrait deux `Header` dans deux hôtes, mais un lecteur écrit un type par nom (`CardHeaderProps`).
  - `ok: 27 components` compte les fichiers, pas les pièces (43 composants avec elles).
  - `example/design` migré par un script (hors du dépôt) : chaque fichier avec `@host` est replié dans la règle de son hôte. `tests/broken` n'avait ni slot ni host.
- Fait (39) : le lecteur React aplatit l'arbre (`withParts` : un composant, puis ses pièces et les leurs) et écrit chacun comme avant. Une pièce porte `part: true` : sa fonction n'est pas exportée, son type de props l'est (la vue l'écrit).
  - Vérifié : `design.ts` de `example/design` a les mêmes 88 blocs qu'avant la migration, dans un autre ordre (chaque hôte suivi de ses pièces, au lieu de l'ordre des fichiers). `example/app` : `vite build` et `tsc --noEmit` passent ; dans la page, les pièces sont stylées par les sélecteurs imbriqués (`CardHeader`, `TableHeaderCell`, `TableCell`, `FieldLabel`).
  - Le plugin Vite n'a pas changé : il ne lit pas le JSON.
- Fait (40) : messages relus en déclenchant 42 erreurs sur des pièces (`kachi check` sur des design systems jetables, hors du dépôt). Cinq trompaient :
  - `& > h2`, `& > .title`, `& > h2[…]:hover` : le message montrait `h2` sans `& >` et le `fix` parlait de `span[data-component="Badge"]`. `read_head` reçoit le sélecteur comme écrit (pour le message) et celui de la pièce (`Option<&str>`, pour la lecture) ; le `fix` d'une pièce dit qu'un autre élément est une pièce et qu'un état va dans sa règle.
  - Un sélecteur sans `data-component` du tout disait « data-component is not the last attribute » : maintenant « no data-component » (vaut aussi pour la règle du fichier).
  - Une pièce écrite deux fois (pour la styler dans un `@media`) disait « a part with no @slot » : maintenant `duplicate`, « already a part of Card, with @slot header line 3 », et le `fix` dit de mettre le `@media` ou l'état dans sa règle. La seconde n'est pas lue.
  - Un `@slot` illisible (`@slot header?+`, `@slot Header`) donnait deux erreurs, la sienne puis « no @slot » : la seconde est tue quand le commentaire de la pièce a déjà une erreur. Le message d'un nom de place mal formé est le sien (un signe au plus), plus celui des variants.
  - `undeclared-style` et `unstyled` disaient « the doc comment », « the rule » : avec un hôte et ses pièces dans le fichier, lequel ? Ils nomment le composant (`in the doc comment of CardHeader`, `in the rule of CardHeader`), pour un composant de fichier aussi.
  - Pas touché : `@slot header? CardHeader` (l'ancienne forme) dit « "CardHeader" after the declaration, without a hyphen » ; pas de code de transition.
- Fait (41) : une pièce dans un état de son hôte, `&[data-tone="danger"] > h2[data-component="CardHeader"] { … }` (décidé avec Vincent le 2026-12-09). Sans cela, la pièce devait porter son propre `@variant tone` et la vue le répéter : un état écrit à deux endroits, que kachi ne peut pas comparer.
  - `split_child` (dans `css.rs`) coupe le sélecteur à son premier `>`, hors crochets et parenthèses ; rien pour une liste (une virgule). `read_part_in_state` (dans `rule.rs`) lit l'avant comme un sélecteur imbriqué de l'hôte (`read_styled` : ses attributs vont dans `styled` de l'hôte, donc un flag stylé seulement par une pièce est stylé), l'après comme le sélecteur d'une pièce (`read_head`), cherchée dans `slots` de l'hôte par son nom, son élément et ses attributs fixes ; ce que la règle contient est lu dans la pièce (`read_block`).
  - La pièce est déclarée avant : sinon `selector-syntax`, « Card has no part h2[…] above ». Même message pour un autre élément ou une pièce d'un autre niveau.
  - Une seule écriture. La forme imbriquée (`&[data-tone="danger"] { & > h2[…] { … } }`) est un `duplicate` quand la pièce existe, avec un `fix` qui montre la forme à plat.
  - Pas lu : une liste (`&[data-a] > h2[…], &[data-b] > h2[…]`), une chaîne vers une pièce plus profonde (`&[data-striped] > tbody[…] > tr[…]`), un autre lien que `>`. À faire quand l'exemple en a besoin.
  - Pas dans le JSON : les styles n'y sont pas. Le lecteur React ne change pas.
  - `example/design` ne s'en sert pas encore : essayé sur des design systems jetables (9 cas) et dans les tests.
- Fait (42) : une pièce se déclare dans la règle même de son hôte. Dans une règle imbriquée (`&:hover { … }`, `@media`, la règle d'une pièce dans un état de son hôte) : `file-syntax`, « CardHeader: a part declared in a rule nested in the rule of Card ». Avant, elle était lue comme si elle était dans la règle, alors que le CSS ne la style que dans cet état.
  - `read_block` reçoit `Within` au lieu du booléen `nested` : `Rule` (la règle d'un composant ou d'une pièce), `Nested` (une règle imbriquée ou un `@media`), `Beside` (`@keyframes` à côté de la règle, dont les blocs ne sont pas des sélecteurs).
  - Une pièce déjà déclarée, réécrite dans un état : toujours `duplicate`, vérifié avant, parce que son `fix` montre la forme à plat.
  - Reste permis dans un `@media` : une pièce dans un état de son hôte (`&:hover > h2[…]`), et tout ce qui concerne l'élément lui-même.
- Fait (43) : `data-slot` (décidé avec Vincent le 2026-12-09). Une pièce avait deux noms, sa place (`header`) et son composant (`CardHeader`), le second presque toujours l'hôte suivi du premier. Elle n'en a plus qu'un, dans le sélecteur : `& > h2[data-slot="header"]`, et dans le HTML : `<h2 data-slot="header">`.
  - Pourquoi pas sans attribut du tout (`& > h2`) : deux pièces du même élément dans un hôte (`p` pour `hint` et `error`) ne se distingueraient plus, et il faudrait alors une seconde écriture.
  - Le nom d'une place est local à son hôte : `header` dans `Card` et dans `Dialog`. Dans l'hôte, il partage ses noms avec les variants, flags et attributs (`duplicate`), et une place n'est écrite qu'une fois.
  - Le HTML distingue ce qui appartient au parent (`data-slot`) de ce qui est posé là comme contenu (`data-component`). Un élément ne dit plus seul ce qu'il est : `<h2 data-slot="header">` se lit avec son parent.
  - `@slot optional`, `@slot multiple`, `@slot optional multiple` (dans un ordre ou l'autre) ; pas de ligne : exactement une. Les signes `?`, `+`, `*` sont partis avec le nom. Écarté : `@optional` et `@many` seuls (au-dessus de `@content text`, `@optional` se lit « contenu optionnel ») ; `many` (HTML et le JSON disent `multiple`). Choix des mots proposé par Claude en cours de pas, à confirmer.
  - Le commentaire d'une pièce est donc facultatif, et `slot-host` ne vaut plus que pour un `@slot` sur le composant d'un fichier.
  - « Exactement une » reste sans ligne (confirmé par Vincent le 2026-12-09) : c'est la règle des `@variant` et des `@attr`, où ce qui n'est pas marqué est obligatoire, et c'est le cas le plus strict, donc un oubli se voit dans tsc. Écarté : `@slot required` sur chaque pièce (une ligne de plus sur 7 des 16 pièces de l'exemple, le commentaire redevenu obligatoire, deux conventions dans kachi).
  - Le nom du composant est dérivé en Rust (`part_name` : `Card` + `header` = `CardHeader`, `CardHeadRow` + `cells` = `CardHeadRowCells`) : un lecteur ne refait pas la conversion, et les erreurs s'en servent (`in the doc comment of CardHeader`). `check_names` reste : un fichier `CardHeader.css` à côté d'une place `header` de `Card` est un `duplicate`.
  - `slot` et `component` sont refusés comme noms de variant ou de flag (`invalid-name`) : ils s'écriraient `data-slot`, `data-component`. Un `@attr slot` reste permis (c'est l'attribut HTML).
  - Dans le code : `read_head` attend `data-slot` en dernier pour une pièce (`key`), `Head.name` est alors le nom de la place ; `Place` n'a plus de `doc` et sa ligne est celle du sélecteur ; `Component` garde `slot_line`, `slot_optional`, `slot_multiple` le temps de lire le commentaire (à la place de `place: Option<Place>`). La lecture d'une pièce dans `read_block` est aplatie (des `continue` au lieu d'un `match` imbriqué).
  - L'attribut natif `slot="header"` est écarté : il a un sens dans le shadow DOM.
  - `example/design` migré par un script (hors du dépôt) : 16 pièces, et le HTML des `@example`.
- Fait (44) : le lecteur React écrit `"data-slot": "header"` sur une pièce (`withParts` lui passe le nom de sa place) et `data-component` sur les autres ; le texte d'un slot est la description de sa pièce. Les noms de types suivent le JSON : `CardBodiesProps`, `ListItemsProps`, `TableBodyRowsCellsProps`.
  - Vérifié : `example/app` se construit (`vite build`, `tsc --noEmit`) ; dans la page, 10 places différentes portent `data-slot`, aucune pièce ne porte plus `data-component`, et les styles sont ceux d'avant (`header` : padding 12px, graisse 600 ; `th` : bordure 2px ; `td` : padding 8px ; `label` : grille). Aucune erreur dans la console.
- Fait (45) : `label` sur `Component` (hors du JSON) : comment les erreurs l'appellent. Le nom pour le composant d'un fichier ; pour une pièce, `header of Card`, et plus bas `cells of row of head of Table` (la place, puis le `label` de l'hôte). Le nom dérivé (`CardHeader`) n'est écrit nulle part dans le fichier : il reste dans le JSON et pour les lecteurs.
  - Messages touchés : `undeclared-style`, `unstyled` (style et `@var`), `slots-and-content`, `duplicate` d'une place, `file-syntax` d'une pièce déclarée dans une règle imbriquée, `selector-syntax` d'une pièce absente.
  - `check_names` dit d'où vient un nom dérivé déjà pris : « CardHeader: already the name of header of Card, in components/Card.css », « headerRow of Card is named CardHeaderRow: already the name of row of header of Card ».
- Fait (46) : dans le lecteur React, une pièce n'est plus une fonction (décidé avec Vincent le 2026-12-09). Elle l'était parce qu'au pas 39 le plus simple était d'aplatir l'arbre et d'écrire chaque pièce comme un composant ; mais elle n'a ni état ni hook, seul son hôte l'appelait, et les outils React montraient des noms dérivés (`CardBodies`).
  - `element(component, from, part, depth, indent)` écrit le `createElement(…)` d'un composant ou d'une pièce : `from` dit où lire les props (`props`, `props.header`, `item`), `part` porte la place et la clé d'une pièce. Une pièce sans pièces tient sur une ligne ; sinon l'arbre s'écrit comme le HTML.
  - Un tableau dans un tableau nomme ses éléments `item2`, `index2` : pas de nom masqué.
  - `readsProps` dit si la fonction lit ses props, pièces comprises (un paramètre non lu est une erreur sous `noUnusedParameters`) : une place optionnelle ou multiple est lue ; une pièce seule et obligatoire, seulement si elle lit quelque chose.
  - Les types nommés des pièces restent (`CardHeaderProps`) : une vue qui construit ses lignes à part les écrit. C'est tout ce à quoi sert encore le nom dérivé.
  - Vérifié : `example/app` se construit (`vite build`, `tsc --noEmit`) ; `design.ts` passe de 43 fonctions à 27 et de 662 lignes à 550 ; dans la page, même HTML et mêmes styles, une ligne ajoutée au tableau s'affiche, aucune alerte de clé dans la console.
- Fait (47) : une pièce n'a plus de nom (décidé avec Vincent le 2026-12-09 : « est-ce qu'on pourrait faire sans nommer le type ? pour éviter de détecter des collisions ? »). Le nom dérivé (`CardHeader`) ne servait plus qu'au type de props du lecteur React, et obligeait à détecter les collisions (`CardHeader.css` et `header` de `Card`).
  - Rust : `part_name`, `list_components` et `check_names` sont partis. `Component.name` est vide pour une pièce et n'est pas écrit dans le JSON (`skip_serializing_if`) ; `label` (`header of Card`) sert toujours aux erreurs. Deux fichiers ne peuvent pas porter le même nom (un seul dossier, le composant porte le nom de son fichier) : il n'y a plus rien à vérifier entre composants.
  - Lecteur React : `propsType(component, indent, short)` écrit `{ … }` pour un composant ou une pièce ; les props d'une pièce sont écrites dans le type de son hôte, à toute profondeur. Une pièce sans pièces qui a une seule prop sans texte tient sur une ligne (`{ children: string }`), une pièce sans prop s'écrit `{}`.
  - Une vue qui type une pièce à part écrit un chemin : `CardProps["bodies"][number]`, `NonNullable<TableProps["body"]["rows"]>[number]`. `App.tsx` de l'exemple n'en a pas besoin.
  - Un lecteur pour un langage où tout type a un nom (Rust, Go) fabriquera le sien ; Swift et Kotlin ont des types imbriqués (`Card.Header`).
  - Pas fait : une pièce obligatoire sans aucune prop reste une prop à donner (`rule: {}`), comme avant.
- Fait (48) : le lecteur React écrit `readonly Keyed<T>[]` pour une place multiple, obligatoire ou non (décidé avec Vincent le 2026-12-09). `[T, ...T[]]` refusait un `.map` (qui rend `T[]`) : une liste venue de données obligeait à écrire `@slot optional multiple` dans le CSS, à cause de TypeScript et non du design. Perdu : tsc ne refuse plus `bodies={[]}`.
  - Les quatre arités restent dans le CSS et le JSON (`optional`, `multiple`) : trois se transposent partout (`T`, `T?`, liste) ; « une ou plusieurs » n'a de type qu'en TypeScript, un lecteur en fait une liste.
  - Vérifié (47 et 48) : `design.ts` de l'exemple passe de 550 lignes à 484, 27 types et 27 fonctions ; `example/app` se construit (`vite build`, `tsc --noEmit`) sans toucher à `App.tsx` ; même HTML et mêmes styles dans la page, console sans erreur.
- Fait (51) : trois arités au lieu de quatre (revue du langage, décidé avec Vincent le 2026-12-09). Pas de ligne : exactement une ; `@slot optional` : zéro ou une ; `@slot multiple` : une liste, qui peut être vide. `@slot optional multiple`, dans un ordre ou l'autre, est un `tag-syntax` dont le `fix` dit d'écrire `@slot multiple`.
  - Pourquoi : « au moins une » n'était tenu par personne depuis le pas 48 (le lecteur React écrivait déjà un tableau simple), et ne se transpose qu'en TypeScript. Les trois qui restent se transposent partout : `T`, `T?`, liste.
  - JSON : un seul champ, `"arity": "one" | "optional" | "multiple"`, à la place des booléens `optional` et `multiple` (demandé par Vincent le 2026-12-09 : « je préfère un champ plutôt que 2 »). Deux booléens laissaient un état impossible (les deux vrais).
    - Le nom : d'abord `takes` (le verbe du README, « the slot takes exactly one »), renommé `arity` le même jour avec l'accord de Vincent. `takes` était le seul verbe parmi les clés du JSON, faisait un mauvais nom de type en Rust (`enum Takes`), et « takes optional » n'est pas une phrase. `arity` est le mot exact, celui de ces notes. Écartés : `cardinality` (exact aussi, mais long), `count` (« count: optional »), `slot` (`slot.slot` dans un lecteur).
  - Les mots `optional` et `multiple` restent (question de Vincent le même jour). `optional` est le mot de tout le langage (le `?`). `multiple` est celui de HTML, et il a maintenant son sens exact : un `<select multiple>` peut n'avoir rien de choisi ; avant, `@slot multiple` voulait dire « au moins une ». Écartés : `list` (dit « peut être vide » tout seul, mais c'est un nom à côté d'un adjectif et pas un mot de HTML), `repeated` (le mot de protobuf, dont le trio `required`/`optional`/`repeated` est le même), `many` (déjà écarté au pas 43).
  - Rust : `enum Arity { One, Optional, Multiple }` dans `Place`, écrit en JSON par `#[serde(rename_all = "camelCase")]` comme `Content` ; `#[derive(Clone, Copy)]` pour le copier de la pièce vers sa place. Sur `Component`, `slot_arity` remplace `slot_optional` et `slot_multiple`.
  - Rust : `match` sur un tuple de deux `Option` (`(words.next(), words.next())`), avec un motif « ou » à l'intérieur d'un `Some` (`Some("optional" | "multiple")`).
  - Lecteur React : une place multiple est toujours une prop à donner (`rows: readonly Keyed<…>[]`), plus de `rows?:` ni de `props.rows?.map`.
  - `example/design` : `rows` de `Table`, `items` de `List` et de `Timeline` passent de `@slot optional multiple` à `@slot multiple`. `App.tsx` n'a pas bougé.
- Fait (52) : un seul format de nom, celui du HTML (revue du langage, décidé avec Vincent le 2026-12-09). Avant, deux règles et une conversion : `@flag fullWidth` s'écrivait `data-full-width` dans le HTML, mais la place `headerRow` s'écrivait `data-slot="headerRow"`, et `@attr aria-label` avait déjà ses tirets.
  - La règle : une minuscule, puis des minuscules et des chiffres, en mots joints par des tirets ; pas de mot vide (`-tone`, `tone-`, `full--width`). Elle vaut pour un variant, un flag, un `@var`, une place et un attribut. Un `data-*` n'a de toute façon pas de majuscule en HTML.
  - Une exception, pour l'attribut seul : il garde les majuscules que le navigateur lui donne (`viewBox`, en SVG). Sans cela, une icône ne pourrait pas déclarer `@attr viewBox string`. Choix de Claude, à confirmer.
  - Le commentaire écrit donc le nom que le HTML et le CSS écrivent, au préfixe près : `@flag full-width` → `data-full-width`, `@var max-width` → `--max-width`, la place `header-row` → `data-slot="header-row"`. Plus aucune conversion dans le langage : `hyphenated` (dans `component.rs`) et `name_of` (dans `style.rs`, le sens inverse, pour les messages) sont partis.
  - `is_name(word, capitals)` : `word.split('-').all(…)` sur chaque mot, et `starts_with` avec une closure pour la première lettre. Le second paramètre a changé de sens (avant : « tirets permis »).
  - Pas de code de transition : `@flag fullWidth` est un `invalid-name`, dont le `fix` donne la règle et un exemple (`full-width`), sans calculer le nom converti.
  - Le camelCase est l'affaire du lecteur React : `camel` écrit `fullWidth`, `maxWidth`, `headerRow` pour les props ; un attribut garde son nom (`"aria-label"`). Les noms uniques de kachi peuvent alors se rejoindre (`size-2` et `size2`, `view-box` et l'attribut `viewBox`, une prop `children` à côté du contenu) : `checkProps` refuse deux props du même nom, à la génération.
  - `example/design` n'avait aucun nom en camelCase : rien n'y change, `design.ts` est identique.
- Le nom d'une place multiple reste au pluriel dans l'exemple, et chaque élément répété le porte : `<li data-slot="items">` (décidé par Vincent le 2026-12-09 : « si les web components ont fait ce choix je m'aligne »). `data-slot` dit où va l'élément, pas ce qu'il est : c'est le sens de l'attribut `slot` des Web Components, où chaque enfant d'une même place porte son nom (`<li slot="items">`). kachi n'impose ni pluriel ni singulier : le nom est libre. Écarté : le singulier (`data-slot="item"`), qui donnerait `item={[…]}` en React.
- L'arité est dans le commentaire, pas dans le sélecteur (décidé avec Vincent le 2026-12-09). CSS sait dire « le seul » sur la pièce (`:nth-child(1 of …):nth-last-child(1 of …)`) mais « présent » seulement sur l'hôte (`:has(> …)`) : l'arité serait à deux endroits, le cas courant (exactement un) serait le plus long à écrire, un contrat non tenu retirerait le style sans message, et kachi devrait imposer une forme de sélecteur.
  - Conséquence : en HTML seul, sans lecteur, rien ne vérifie l'arité (en JSX, c'est le type des props). Piste si cela gêne, pas faite : une feuille de débogage dérivée des signes, qui entoure ce qui ne tient pas le contrat (`:not(:has(> …))`, `:nth-child(n + 2 of …)`).
- Plus rien à décider sur le nom des pièces : il est dérivé, et la place est locale à l'hôte (pas 43).

## JSON

- `{ "version": 1, "tokens": […], "components": […] }`.
- Token : `name`, `value`, `properties`, `line`.
- Composant : `name` (`Badge`), `file`, `element` (`span`), `fixed` (`[{ name, value }]`, `value` à `null` sans valeur), `description`, `attrs`, `vars`, `slots`, `content`. Plus de `variants` ni de `flags` (pas 54).
- Attribut : `name` (tel que le HTML l'écrit : `data-tone`, `href`), `optional`, `type` (tel qu'écrit : `info|danger`, `boolean`), `doc`, `line`.
- `content` : `"none"`, `"any"` ou `"text"`.
- Slot : `name`, `arity` (`one`, `optional` ou `multiple`), `line` (celle du sélecteur), `component` (la pièce entière, un composant comme les autres, sans `name`). Plus de `doc` : c'est la description de la pièce.
- `doc` : vide s'il n'y a pas de texte.
- Un lecteur reconnaît un attribut du composant à son préfixe `data-`, et le nomme sans lui (`data-full-width` → `fullWidth` en React).
- Les numéros de ligne sont dans le JSON (utile pour pointer vers la source).
- Les styles ne sont pas dans le JSON (décision à revoir si un lecteur en a besoin).
- Le format découle des `struct` (`derive(Serialize)`) : changer une `struct` change le format.

## Lecteur React (`npm/kachi/readers/react.mjs`)

- JS sans dépendance, Node via mise (`mise.toml` du projet). Lit le JSON sur l'entrée standard, écrit un seul `design.ts` : types et fonctions ensemble, ils ne peuvent pas diverger.
- Par composant d'un fichier : `export type CardProps = { … }` et sa fonction. Une pièce n'a ni type ni fonction : ses props sont écrites dans le type de son hôte, son élément dans la fonction de son hôte.
- Attribut → `string`/`number`/`boolean` ou union de chaînes (`lazy|eager`), dans l'ordre du commentaire ; `boolean` toujours optionnel (c'est kachi qui l'écrit `optional`). Un `data-*` est une prop sans `data-`, en camelCase ; un autre garde son nom HTML, entre guillemets s'il a un tiret.
- Slot → les props du composant du slot (pas un élément React : tsc ne sait pas vérifier le type d'un élément JSX). Plusieurs : un tableau, qui peut être vide (`readonly Keyed<T>[]`).
- `@content` → `children: ReactNode` ; `@content text` → `children: string`. Obligatoire dans les deux cas.
- La fonction : `createElement(element, { data-component, fixes, attrs }, slots dans l'ordre | children)`. Pas de JSX : le fichier reste un `.ts`, sans dépendre du réglage `jsx`.
- `data-*` : `"data-tone": props.tone` ; `boolean` : `props.strong ? "" : undefined` (React n'écrit pas un attribut `undefined`). Les autres : avec `satisfies` (plus bas).
- Attribut HTML → nom React par une table (`for` → `htmlFor`) ; la prop garde le nom HTML.
- Slot multiple : un tableau simple de `Keyed<Props>`, même obligatoire (voir « Fait (48) ») (`Props & { key?: Key }`), rendu avec `key: item.key ?? index`. La clé est facultative : la vue la donne quand la liste bouge (tri, suppression), une liste fixe n'écrit rien. Rien n'oblige à la donner, comme en React. jig l'exigeait (`Keyed` avec `key` obligatoire).
- Le code généré passe les réglages sévères : seuls les imports utilisés. Chaque fonction lit ses props (au moins pour les gestionnaires) : `readsProps` est parti.
- Refuse une `version` du JSON qu'il ne connaît pas.
- Tests : `mise run wasm` puis `mise exec -- node --test npm/kachi/`. Vérifié à la main sur `example/design` avec tsc 7 et les vrais types de React 19 (ceux de `../kachi-fumadocs-app`), réglages stricts : bons usages acceptés, mauvais refusés ; HTML rendu avec `react-dom/server`.
- Événements : chaque composant et chaque pièce prend les gestionnaires de son élément, sans rien déclarer (voir « Événements »).
- `@attr href string` → `href: props.href satisfies ComponentProps<"a">["href"]` (décidé avec Vincent le 2026-12-08). Sans cela, ni kachi ni tsc ne voyaient `@attr href number` ou `@attr disabled string` : `createElement` accepte un objet plus large que ce que l'élément attend. Le type reste écrit dans `@attr` : c'est une borne (`value string` là où React accepte aussi un nombre), et le JSON se suffit pour un lecteur sans table HTML. Écarté : déduire le type de l'élément.
  - Refuse aussi un attribut que l'élément n'a pas (`@attr href` sur un `div`), et donc un attribut valide que les types de React du projet ne connaissent pas encore : pas d'échappatoire aujourd'hui, comme pour un événement inconnu.
  - L'erreur de tsc désigne `design.ts`, pas le fichier CSS.
  - Vérifié : `example/app` se construit (11 composants avec des `@attr`), et un échantillon avec `@attr href number` sur un `a` et `@attr href string` sur un `div` est refusé par tsc (TS1360, TS2339).
- Limites : `@attr checked`/`value` sans `onChange` passé reste accepté par les types et donne un champ en lecture seule (avertissement de React). Un élément vide (`input`) avec `@content` n'est pas refusé. Pas de sortie `.js`.

## La page (`base.css`)

- Écart avec jig : pas de `global.css` libre. Un fichier optionnel `base.css`, borné (`file-syntax`), pour ce qui n'appartient à aucun composant : la page.
- Sélecteurs : `html`, `body`, seuls ou en liste à virgules. Rien d'autre : pas de classe, pas d'attribut, pas de `[data-component]`, pas d'élément ordinaire (`a`, `h1` : c'est un composant).
- Pas de `*` : il atteindrait l'intérieur de tous les composants (`* { border: … }` touche ceux qui ne déclarent pas `border`), donc un contournement (condition 3). Pas de reset global : un composant qui fixe une taille déclare `box-sizing: border-box` lui-même (`Table`, `Page`, `Avatar` dans l'exemple). Son aspect ne dépend que de son fichier et des tokens.
- Contenu : des déclarations. Pas de règle imbriquée, pas d'at-rule, pas de propriété personnalisée.
- Les `var()` sont vérifiés comme dans un composant (`check_read`, sorti de `check_reads`) : le token existe, son `@for` couvre la propriété.
- Dans `kachi css` : une couche `kachi.base` entre les tokens et les composants. La couche est toujours annoncée, son bloc n'est écrit que si le fichier existe.
- Pas dans le JSON : aucun lecteur n'en a besoin.
- Vérifié dans le navigateur : `example/app` n'a plus aucun CSS à elle.
- À élargir selon les cinq conditions : `::selection`, `@font-face` (ne peuvent vivre nulle part ailleurs) le jour où une page en a besoin.
- Dans l'exemple : pas de marge autour de la page ; `--space-lg` n'est pas `@for padding-block`, et je ne l'ai pas ajouté.

## Valeurs libres (`@var`, appelé `@value` jusqu'au 2026-12-09)

- `@var progress number` : une prop `progress`, posée sur l'élément comme `--progress` (`style`), lue dans le CSS par `var(--progress)`.
- Renommé le 2026-12-09 (revue du langage, pas 50) : `@attr value string` et `@value progress number` se lisaient mal côte à côte, et c'est un `var(--progress)` qui le lit. Dans le JSON : `vars`. Aucun code de transition : `@value` est un tag inconnu.
  - En Rust, « var » voulait déjà dire un `var(--x)` écrit dans une déclaration. Les deux sont renommés : `Var`, `vars`, `vars.rs`, `check_vars` sont ce que le commentaire déclare (avant : `Value`, `values`, `values.rs`, `check_values`) ; `Read`, `reads`, `reads.rs`, `check_reads`, `check_read` sont ce qu'une déclaration lit (avant : `Var`, `vars`, `vars.rs`, `check_vars`, `check_var`). `read_vars` (dans `css.rs`) garde son nom : elle lit les `var()` d'une valeur.
- Le nom de la propriété est le nom, après `--` : `max-width` → `--max-width`. Dans le JSON : `property`.
- Le `@var` suffit : il dit que `--progress` est une valeur du composant, pas un token. Le `@property` à côté de la règle est facultatif, c'est un choix de l'auteur (valeur par défaut, animation, `inherits`).
  - Au début il était obligatoire, avec deux vérifications (`unregistered-value`, `wrong-syntax`). Retirées : le CSS n'en a pas besoin, et c'était une exigence de kachi sur la façon d'écrire le CSS (condition 5).
  - Dans jig, le `@property` était la déclaration elle-même : son nom faisait la prop, son `syntax` le type (`<number>`, `<length>`, `<color>`…), son `initial-value` la rendait optionnelle, le commentaire au-dessus était sa doc. Ici le tag `@var` porte le nom, le type, le `?` et la doc.
  - Sans `@property`, une valeur optionnelle non donnée laisse `var(--progress)` sans valeur : la déclaration qui le lit est ignorée par le navigateur. À l'auteur d'y penser.
- Vérifications (module `vars`) : un `var(--x)` le lit (`unstyled`) ; son nom n'est pas celui d'un token (`duplicate` : le token ne serait plus lu sous cet élément).
- Retiré : « un `@property` n'est enregistré que par un composant ». Son nom est global à la page (le dernier lu gagne), mais c'est le cas aussi de `@keyframes` et `@font-face`, que kachi ne vérifie pas, et c'est du CSS que kachi ne lit plus (condition 5). Deux composants peuvent donc se marcher dessus : à l'auteur d'y veiller.
- Une propriété personnalisée s'hérite : la valeur d'un composant descend dans ce qu'il contient. Une valeur optionnelle non donnée prendrait celle d'un ancêtre qui a un `@var` du même nom. Pas vérifié.
- Un seul type : `number`, et c'est voulu. Une longueur, un pourcentage, un angle ou une durée se font dans le CSS à partir d'un nombre (`calc(var(--x) * 1px)`, `* 1%`) : l'unité est le choix du composant, pas de la vue. Une couleur libre irait contre les tokens. jig avait des types pour tout ça ; pas de cas réel ici (condition 1).
- Piste pour plus tard : `attr(data-progress type(<number>))` lit un attribut HTML depuis le CSS. La valeur deviendrait un `data-*` comme un variant : plus de `style`, plus de propriété personnalisée, donc plus de collision avec un token ni d'héritage. Pas encore dans tous les navigateurs en décembre 2026 (Chrome oui, Firefox récent, Safari pas clair) : à revoir quand ce sera partout.
- Pas vérifié, et voulu (condition 5) : l'`initial-value` contre le `syntax` ; la valeur donnée par la vue (0 à 100). `aria-valuenow` répète `progress` dans l'exemple.
- `style` est réservé aux valeurs : ni `@attr style`, ni `[style="…"]` fixe (`tag-syntax`, `selector-syntax`), avec ou sans `@var`. Une `@attr style` laissait la vue écrire n'importe quel CSS, et React refuse une chaîne pour `style` (types et exécution). Les besoins réels passent par `@variant`, `@flag` ou `@var`. jig refusait aussi `style` et `class` fixes.
- React : `style: { "--progress": props.progress } as CSSProperties` (les types de React ne connaissent pas les propriétés personnalisées).

## Ce que l'application a montré (`example/app`)

- Vite 8 + React 19 + tsc 7, réglages stricts. Le plugin Vite écrit `src/design.css` et `src/design.ts` ; `build` est `vite build && tsc --noEmit` (Vite d'abord : c'est lui qui écrit les types). Les deux fichiers générés ne sont pas commités.
- Ce qui marche sans rien ajouter : les types (aucune erreur du premier coup), les événements (saisie, case à cocher, select, envoi du formulaire), le thème (`color-scheme` sur la racine), les slots (tableau, carte). Aucun avertissement de React.
- Ce qui manque, par ordre d'importance :
  1. (Réglé par `@var`.) `ProgressBar` restait vide : son remplissage est `--progress`, un `@property` posé par `style="--progress: 40"` dans son `@example`. Aucune prop ne peut le poser. jig avait des props typées d'après `syntax` (`<number>`, `<length>`). C'est le seul composant de l'exemple qui ne marche pas.
  2. (Réglé par `base.css`.) Le reset et le `body` : `src/page.css` a dû écrire `box-sizing`, la marge, la police, le fond et la couleur (12 lignes), avec des `var(--color-bg)` que kachi ne vérifie pas. L'aspect des composants dépend donc d'un fichier hors du design system : la question de `global.css` est réelle.
  3. (Réglé par le plugin Vite.) Modifier un CSS demande de relancer `npm run design` : pas de rechargement à chaud. C'est le rôle d'un plugin Vite.
  4. `event.currentTarget.value as Priority` dans le `onChange` du select : le `onValueChange` typé de jig évitait ce `as`.
  5. (Réglé : clé facultative.) Les slots multiples prennent `key: index` : si la liste change d'ordre, React confond les lignes. jig avait `Keyed` (une `key` donnée par la vue).
  6. Les slots en objets sont verbeux pour un tableau : `cells: [{ children: … }]` à chaque cellule. Décidé (2026-12-06) : on ne change rien. Les niveaux sont ceux du HTML (`thead` > `tr` > `th`) ; la vue qui trouve ça lourd écrit `const cell = (children) => ({ children })`. Écartés : un raccourci `cells: ["Done"]` (deux écritures, et deviner à l'exécution si c'est un contenu ou des props), aplatir un composant à un seul slot (les props ne suivent plus le CSS), du JSX (tsc ne vérifie pas le type d'un enfant).
  7. Une case à cocher seule n'a pas de nom accessible ; rien ne l'exige.
- Le CSS de la page, hors couche, gagne sur les couches de kachi : voulu pour `body`, mais une vue peut aussi écraser un composant par là.
- `.claude/launch.json` : lance le serveur de l'application pour l'aperçu.

## Content mapper de TypeScript : exploration et essai (2026-12-06, rien dans kachi)

- Fonction de TypeScript 7.1 (`latest` : 7.0.2 ; 7.1 en `rc`). Sources : l'annonce de la 7.1 bêta (Microsoft) et la description du PR microsoft/typescript-go#4712 ; pas de spécification à part. Pas basé sur jig.
- `tsconfig.json`, à côté de `compilerOptions` : `"contentMappers": [{ "package": "kachi", "extensions": [".css"], "options": { … } }]`. Le `package.json` du paquet dit comment le lancer : `"typescript": { "contentMapper": { "exec": ["node", "mapper.mjs"] } }`. `exec` est n'importe quelle commande : ce peut être le binaire Rust.
- `tsc` ne le lance qu'avec `--runExternalCode` ; sans, `TS18068`. `TS_CONTENT_MAPPER_DEBUG=1` affiche les messages échangés.
- Protocole : JSON-RPC 2.0 sur l'entrée et la sortie standard, encadré `Content-Length: n\r\n\r\n` (non documenté : vu en écrivant ce que `tsc` envoie). `tsc` demande, le mapper répond, dans les 5 secondes pour `initialize`. Quatre méthodes :
  - `initialize` → `{ positionEncoding: "utf-16", diagnosticSource: "kachi" }`.
  - `openProject` (`configFileName`, `projectHandle`, `options`, `compilerOptions`) → `{}` ; avec `dynamicConfig: true` dans le `package.json`, `configIdentity` et `watchedFiles`.
  - `transform` (`fileName`, `content`, `projectHandle`) → `{ text, extension: ".ts", mappings?, diagnostics? }`.
  - `closeProject` → `null`.
- `mappings` : `[virtualStart, virtualLength, originalStart, originalLength, kind, features?]` ; `kind` 0 = même texte des deux côtés, 2 = alias. `diagnostics` : `{ start, length, code, messageText }`.
- Essai, avec TypeScript 7.1.0-bêta et un mapper de 40 lignes en JS, un composant écrit en dur :
  - une vue importe `../design/Badge.css` ; `tone: "urgent"` → `src/view.ts(4,9): error TS2322: Type '"urgent"' is not assignable to type '"danger" | "info"'`. Aucun fichier généré.
  - une erreur rendue par le mapper → `design/Broken.css(2,1): error kachi1: @variant tone: no style for urgent [unstyled]`. Tant qu'il y en a une, `tsc` ne vérifie pas les types des vues (comme pour une erreur de syntaxe).
  - Non essayé : le survol et « aller à la définition » dans un éditeur, `watchedFiles`, un binaire Rust comme mapper.
- Refait avec la 7.1.1-rc (publiée le 2026-12-04, installée en levant pour cette seule commande la règle npm des sept jours, avec l'accord de Vincent) : mêmes résultats, mêmes messages échangés. `npm install` retire un paquet posé à la main dans `node_modules` : le mapper de l'essai a dû être réécrit.
- Pas de date officielle pour la 7.1 stable (cible du 24 novembre dépassée). Des mappers existent déjà en prototype ou en PR pour Vue, Svelte, Astro, MDX, Ember, CSS Modules (presse, non vérifié).
- Avis révisé : ne pas attendre la stable. Un mapper est un lecteur, pas une forme du langage : la règle « pas de spec qui évolue » ne le vise pas. Le TypeScript reste écrit par le lecteur JS (les noms de React n'entrent pas en Rust).
- `line` et `file` du JSON suffisent pour placer une erreur (toute la ligne) et retrouver un nom (le mot après le tag sur sa ligne).
- Ce que ça demanderait à kachi :
  1. Qui écrit le TypeScript ? Le lecteur React (JS) : le mapper serait alors un lecteur JS qui appelle kachi. Ou Rust, ce que la direction écarte pour l'instant.
  2. Un module par fichier CSS (avec des imports entre eux) ; aujourd'hui un seul `design.ts`.
  3. Les erreurs de kachi en JSON (aujourd'hui du texte sur stderr).
  4. Le texte non enregistré de l'éditeur (`content`) : kachi ne lit que le disque.
  5. Le bundler doit recevoir les mêmes modules : le plugin Vite les donnerait au lieu d'écrire des fichiers.

## Plugin Vite (`npm/kachi/readers/vite.mjs`)

- `kachi({ design, out })` : appelle `run("css")` et `run("json")` de `run.mjs` (le `.wasm`, dans le même Node, sans lancer de programme), passe le JSON à `react()`, écrit `design.css` et `design.ts` dans `out`.
- Des fichiers sur le disque, pas des modules virtuels : `tsc` et l'éditeur voient les types.
- Un fichier n'est écrit que si son contenu change : Vite recharge ce qui est écrit.
- `buildStart` : une erreur de kachi arrête le build ou le démarrage. Ensuite, à chaque `.css` du dossier modifié : on régénère et la page se recharge ; s'il y a une erreur, rien n'est écrit et le texte de kachi s'affiche sur la page (l'overlay de Vite), jusqu'à la correction.
- Plus d'option `command` (2026-12-08) : le plugin n'utilise que le kachi de son paquet. Dans le dépôt, `example/app` et les tests demandent donc `mise run wasm` d'abord, et à nouveau après un changement du Rust.
- kachi tourne deux fois par changement (`css`, `json`) : deux appels de fonction, quelques millisecondes chacun (le test qui génère tout l'exemple : 26 ms, contre 375 ms avec deux `cargo run`). Un appel unique qui rendrait les deux : pas fait, à revoir si un gros design system le fait sentir.
- Vérifié dans le navigateur : un token modifié change la page sans recharger à la main ; une valeur de variant sans style affiche l'erreur, la retirer la fait partir.
- Le plugin ne connaît que React : un autre lecteur demandera de choisir.

## Tests d'intégration (`tests/cli.rs`)

- Un fichier dans `tests/` est un programme à part : il ne voit pas l'intérieur de kachi, seulement le binaire, comme un utilisateur.
- `env!("CARGO_BIN_EXE_kachi")` : le chemin du binaire, que cargo compile avant les tests. `Command::new(…).args(…).output()` le lance et rend sortie, erreurs et code.
- Vérifié : `check`, `json`, `css` sur `example/design` (code 0) ; sur `tests/broken` (deux erreurs voulues) code 1 et rien sur la sortie standard ; commande inconnue ou dossier sans `tokens.css` : code 2.
- Pas de couleurs dans les tests : la sortie d'erreur n'est pas un terminal.
- `cargo test` lance les deux : les tests des modules (79), puis ceux-ci (6).
- Pas couvert : les lecteurs JS (leurs tests sont à part : `mise run wasm` puis `mise exec -- node --test npm/kachi/`), le rendu dans un navigateur.

## Thème et `tokens.css` borné

- Écart avec jig : pas de `global.css`. Son seul contenu dans l'exemple était le thème, qui va avec les tokens qui en dépendent (`light-dark()`).
- `tokens.css` était le dernier fichier non borné : tout ce qui n'était pas un token passait en silence. Maintenant (`file-syntax`) :
  - `:root { … }` : des tokens (`--x`), `color-scheme`, des commentaires.
  - Rien d'autre : pas d'autre sélecteur, pas de règle imbriquée, pas d'at-rule.
- Pas de `data-theme` (retiré le 2026-12-06) : la règle `:root[data-theme="dark"] { color-scheme: dark; }` n'était qu'un alias de `color-scheme`, puisqu'un token n'y était pas permis. La page force un thème avec le standard : `document.documentElement.style.colorScheme = "dark"`. Une forme, `is_theme` et une erreur en moins ; plus de nom d'attribut à connaître ; plus de noms de thèmes, donc rien à mettre dans le JSON.
- Vérifié dans un navigateur (`example/app`) : `color-scheme: dark` sur la racine change bien les couleurs (`light-dark()`), et `light` les remet.
- Une page qui préfère un attribut écrit sa propre règle dans son CSS, hors de kachi.
- Un token déclaré deux fois : `duplicate`, sur le second (`check_tokens`). Le navigateur garde la dernière valeur, kachi lirait le premier `@for` : les deux ne diraient plus la même chose.
- Questions ouvertes :
  - Un thème qui change autre chose qu'une couleur (un espacement) n'a pas de forme.
  - Les `@font-face` partagés n'ont pas de place.

## Feuille de style (`kachi css`)

- Écart avec jig : pas d'`index.css` écrit à la main puis vérifié. Il se déduit des fichiers, donc kachi l'écrit : rien à vérifier, il ne peut pas être faux.
- Un seul fichier, le contenu des fichiers recopié tel quel (commentaires compris) dans deux blocs `@layer` : une requête au lieu d'une chaîne de 44 `@import`, pas de chemins relatifs.
- Couches `kachi.tokens` puis `kachi.components` : la dernière gagne, quel que soit le poids des sélecteurs. Préfixe `kachi` pour ne pas croiser les couches de la page.
- Recopier dans un bloc est sûr parce qu'un fichier vérifié ne laisse rien d'ouvert (`css-syntax`).
- Comme `kachi json` : rien n'est écrit s'il y a une erreur.
- `load` rend un tuple `(Sources, Model)` : `check` et `json` prennent le modèle, `css` les fichiers.
- Vérifié à la main dans un navigateur : une page faite de `design.ts` (rendu par `react-dom/server`) et de `design.css` s'affiche, les couches sont lues (1 règle + 44).
- Pas fait : minification ; `kachi css` ne lit pas le fichier de sortie lui-même (le `@layer a, b;` n'est pas une forme que `read_css` accepte).

## Événements : plus de `@event` (retiré le 2026-12-09)

- Décidé avec Vincent après la revue du langage : `@event click` est retiré. C'était le seul tag où kachi ne vérifiait rien (tout nom en minuscules passait, `@event clik` compris), auquel rien dans le CSS ne se rapportait, et que le HTML seul ne pouvait pas tenir. Il ne passait pas la condition 2.
- Un événement n'est plus une forme du langage : c'est l'affaire du lecteur. Rien dans le JSON (`events` est parti).
- Perdu : « un `Badge` n'est pas cliquable si le design system ne l'a pas décidé ». Cela ne tenait qu'en React.
- Lecteur React (c'est l'option A, celle de jig) : chaque composant et chaque pièce prend les gestionnaires de son élément.
  - Type : `Handlers<"button"> & { … }`, où `Handlers<E>` prend dans `ComponentProps<E>` les clés qui commencent par `on`. Le type est donc celui de React pour l'élément (`onChange` d'un `select` reçoit un `ChangeEvent<HTMLSelectElement>`), sans table : `REACT_EVENTS` (37 noms) est parti. Un composant sans rien à lui : `Handlers<"div">`.
  - Fonction : `{ ...handlers(props), "data-component": "Button", … }`. `handlers` (écrite une fois dans `design.ts`) garde des props celles nommées `on` + majuscule. Pour une pièce : `handlers(props.header)`, `handlers(item)`.
  - Une prop du design system nommée ainsi (`@flag on-top`, écrite `onTop`) est refusée par le lecteur, comme `key` et `ref` : la fonction la donnerait à l'élément. `online` passe.
  - Vérifié : tsc accepte `onClick` sur `Card`, sur sa pièce `header` et sur un item de `bodies`, et refuse un gestionnaire qui n'est pas une fonction (composant et pièce) et une prop `onFoo`. Dans la page de `example/app` : clic, saisie, case, select et envoi du formulaire marchent, aucun attribut `on…` n'est écrit dans le HTML, console sans erreur.
- Questions restées ouvertes, maintenant propres au lecteur React :
  - `change` en React (`onChange`) part à chaque frappe ; dans le DOM, à la validation.
  - Pas de `ref`.
  - Select : la vue écrit `event.currentTarget.value as Priority`. Décidé (2026-12-06) : on reste simple avec `as`.
  - Une pièce obligatoire sans aucune prop reste à donner (`rule: {}`), alors que tout y est facultatif.
  - Un slot optionnel ne prend pas `undefined` (noté le 2026-12-13, à discuter avec Vincent). Le lecteur écrit `error?: T`, et `example/app` est en `exactOptionalPropertyTypes` : tsc refuse `error={titleError ? { … } : undefined}`. `App.tsx` écrit donc `{...(titleError && { error: { … } })}`, qui se lit moins bien. Piste : écrire `error?: T | undefined` pour un slot optionnel.

## Publication (npm)

- Un seul paquet (2026-12-08), `kachi`, dans `npm/kachi/` : `bin/kachi.mjs`, `run.mjs`, `readers/` (sans les tests : `"!**/*.test.mjs"` dans `files`) et `wasm/` (le `.wasm` et son JavaScript, écrits par `mise run wasm`). Huit fichiers, 116 Ko compressé, 324 Ko déplié. Le même pour toutes les plateformes : c'est Node qui lance le `.wasm`.
- `"engines": { "node": ">=18" }` : la commande et `generate` du plugin essayés avec Node 18, 20, 22 et 26 sur `example/design`. Pas essayé en dessous.
- Le logo du README est un chemin relatif, `logo.svg` (2026-12-11, demandé par Vincent). GitHub le lit sur la branche qu'on regarde. npm le réécrit vers la branche par défaut du dépôt de `repository` : vu sur la page npm de chalk, où `media/logo.svg` devient `raw.githubusercontent.com/chalk/chalk/HEAD/media/logo.svg` et s'affiche. Sur npm, le logo ne s'affichera donc que lorsque `logo.svg` sera sur `main` : aujourd'hui `main` est l'ancien outil (0.0.2), il faut y fusionner `rust-rewrite`. Et le dépôt doit être public : il est privé aujourd'hui, et `raw.githubusercontent.com` ne sert un dépôt privé à personne sans jeton. Avant : une adresse absolue vers `main`, qui ne s'affichait pas sur GitHub tant que le fichier n'était que sur `rust-rewrite`.
- Avant : six paquets, `kachi` et un paquet par plateforme (`@typicode/kachi-<os>-<cpu>`, cinq binaires natifs en `optionalDependencies`). Supprimés : cinq compilations par version, cinq paquets à créer et à faire confiance sur npm. Le binaire natif se compile toujours (`cargo build --release`) ; sa distribution hors npm est pour plus tard.
- Un seul numéro de version, celui de `Cargo.toml`. Le `package.json` reste à `0.0.0` dans git : `npm/version.js` y écrit la version au moment de publier.
- `.github/workflows/release.yml` (2026-12-08) : un seul job, sur Linux. À chaque tag `v*` : les outils de `mise.toml`, `cargo test --locked`, `mise run wasm`, les tests de la commande et des lecteurs (`node --test npm/kachi/`), la version, puis `npm publish`. Lancé à la main (sans tag) : tout pareil, mais `npm publish --dry-run`. Essayé en local dans un clone neuf, étape par étape, jusqu'à `npm pack --dry-run` (dix fichiers avec le README et la licence, 120 Ko) ; Lancé à blanc sur GitHub le 2026-12-08 (à la main, sans tag, sur `rust-rewrite`) : vert en 4 min 10 s, `npm publish --dry-run` réussi pour `kachi@0.1.0` (dix fichiers, 120 Ko). Dont 3 min 29 s pour `mise-action` : Rust, Node, et `wasm-bindgen-cli` compilé depuis ses sources ; le reste prend 40 s. Second lancement à blanc le même jour : le cache de `mise-action` sert (116 Mo), `mise-action` prend 15 s et le job 44 s. Mais ce cache aide peu une release : GitHub efface un cache resté sept jours sans servir, et un tag ne lit que les caches de la branche par défaut, pas celui de `rust-rewrite`. Une release rare recompilera donc `wasm-bindgen-cli` (4 min) ; si ça gêne, prendre le binaire publié de `wasm-bindgen` au lieu de `cargo:`.
- Le tag doit être la version (`v0.1.0` pour `0.1.0`), sinon rien n'est publié.
- Publier une version : changer `version` dans `Cargo.toml`, `cargo check` (met `Cargo.lock` à jour, le workflow compile avec `--locked`), commit, tag, push du tag.
- Pas de jeton npm dans GitHub : npm fait confiance au workflow (« trusted publishing »). À régler une fois, pour le paquet `kachi` : `npm trust github <paquet> --file release.yml --repo typicode/kachi --allow-publish`. Le paquet doit déjà exister sur npm, et la première publication doit suivre dans les 2 jours.
- Coût : environ 32 ms par lancement, dont 28 ms de démarrage de Node ; le binaire natif seul prend 5 ms. Avec les six paquets, le script lançait déjà Node avant le binaire.
- Les lecteurs sont dans le dossier du paquet, `npm/kachi/readers/` (depuis le 2026-12-08 ; avant, `readers/` à la racine, copié par le workflow) : le plugin importe `../run.mjs`, qui importe `./wasm/kachi.js`, et ces chemins sont les mêmes dans le dépôt et une fois installé. Reste à ne pas publier les tests (`*.test.mjs`).
- `vite.d.mts` : les types du plugin, pour un `vite.config.ts` vérifié par tsc (sinon l'import d'un `.mjs` sans types est une erreur en mode strict).
- Essai en local (2026-12-08), hors du dépôt : `npm pack`, déplié dans le `node_modules` d'un dossier vide avec une copie de `example/design` : `kachi check`, `kachi json | react.mjs` et `generate` importé de `kachi/readers/vite.mjs` marchent. Pas par `npm install` (`allow-file = none`). Le 2026-12-07, avec les deux paquets d'alors : `vite build && tsc --noEmit` d'une copie de `example/app`, `vite.config.ts` inclus dans tsc.
- Le nom `kachi` existe déjà sur npm, à Vincent : 0.0.2, un ancien outil (« Count CSS variable usage »). La 0.1.0 le remplacera.

## Code

- `src/main.rs` : les paramètres, lit les fichiers, appelle `kachi::run`, écrit et choisit le code de sortie. Rien d'autre.
- `src/lib.rs` : la bibliothèque, sans lecture de disque. `check` (le modèle ou les erreurs), `Command`, `run` (une commande sur des `Sources` → `Output` : `code`, `stdout`, `stderr`), `run_json` (la même en texte : nom de commande, fichiers et résultat en JSON).
- `src/wasm.rs` : l'entrée WebAssembly, compilée seulement pour `wasm32` : `run`, qui appelle `run_json`. `wasm-bindgen` n'est une dépendance que pour cette cible. Version figée (`=0.2.130`) : le programme `wasm-bindgen` doit être exactement la même.
- `mise run wasm` (tâche de `mise.toml`) fait les deux commandes : compiler le `.wasm`, puis `wasm-bindgen --target nodejs --no-typescript` → `npm/kachi/wasm/` (hors git) : `kachi_bg.wasm` (303 Ko) et `kachi.js` (CommonJS, charge le `.wasm` à côté de lui avec `fs`, expose `run` et `knows`). Le programme `wasm-bindgen` est installé par mise (`cargo:wasm-bindgen-cli`, même version que la crate : changer les deux ensemble).
- Essai depuis Node (2026-12-07) : un script qui lit `tokens.css`, `base.css`, `components/*.css` et appelle `run` donne, octet pour octet, les sorties et les codes du binaire natif : `check`, `json`, `css`, commande inconnue sur `example/design`, et 12 cas d'erreur. Temps par lancement de `css` : natif 5 ms, Node + wasm 37 ms, dont 28 ms pour Node seul. Le script reste à écrire dans le paquet npm (étape 5).
- `npm/kachi/run.mjs` : `run(command, dir, color)` → `{ code, stdout, stderr }`. Il lit les fichiers et appelle `run` du `.wasm`. `knows(command)` avant de lire : une commande inconnue donne l'usage sans toucher au disque, comme `main.rs`. La commande et le plugin Vite passent tous deux par lui. Lancer `mise run wasm` avant de l'essayer.
- `npm/kachi/bin/kachi.mjs` : les arguments, la couleur, puis écrit les deux textes et pose le code (`process.exitCode`, pas `process.exit`, qui peut couper un long texte dans un tube). Tout est en modules ES ; seul le fichier écrit par `wasm-bindgen` est en CommonJS.
  - Comparé au binaire natif : mêmes sorties et mêmes codes pour `check`/`json`/`css` sur l'exemple, sans commande, commande inconnue, `tests/broken`, les 12 cas d'essai, et les couleurs dans un terminal (avec et sans `NO_COLOR`). 32 ms par lancement.
  - Une différence voulue : un fichier illisible. Natif : `kachi: tests/tokens.css: No such file or directory (os error 2)` ; Node : `kachi: ENOENT: no such file or directory, open 'tests/tokens.css'`. Même code 2 ; le texte est celui du système de chacun. C'est le seul texte écrit par JavaScript (le préfixe `kachi: ` et le code 2).
  - Une différence en mieux : `kachi json … | :` finit sans bruit (EPIPE ignoré), là où le binaire natif panique.
  - Pas vu : un fichier qui n'est pas de l'UTF-8 (Node le lit en remplaçant les octets faux, Rust le refuse).
  - `bin/kachi.test.mjs` : quatre tests de surface, qui lancent le script comme un programme. Seulement ce que le script fait lui-même : la réponse sur la sortie standard et code 0, les erreurs sur la sortie d'erreur et le code de kachi, l'usage sans lire de fichier, la fin sans bruit quand le lecteur part. Ce que kachi répond est testé en Rust, pas ici. Chacun échoue quand on casse la ligne qu'il garde (vérifié une fois à la main).
- Compiler le `.wasm` : `cargo rustc --lib --release --crate-type cdylib --target wasm32-unknown-unknown` → `target/wasm32-unknown-unknown/release/kachi.wasm`. Pas de `crate-type` dans `Cargo.toml` : avec `cdylib` déclaré, le programme et la bibliothèque écrivaient le même `kachi.wasm` (avertissement de cargo), et chaque build natif liait une bibliothèque dynamique inutile. Ne pas lancer `cargo build --target wasm32-unknown-unknown` sans `--lib` : il compile `main.rs` et écrit le programme sous ce même nom.
- `parse_sources` refuse une clé inconnue (`deny_unknown_fields`) et trie les fichiers. Elle ne vérifie ni la forme `components/<nom>.css` ni un fichier donné deux fois : l'appelant est notre JavaScript, qui lit un dossier. À remettre si le .wasm devient une interface publique.
- `src/stylesheet.rs` : `write_stylesheet`, les fichiers assemblés en une feuille de style.
- `src/model.rs` : `Model` (tokens + composants), `build_model`.
- `src/sources.rs` : `read_sources` donne des `Sources` : le texte de `tokens.css` + les fichiers de composants (`file`, `source`), triés. `parse_sources` : les mêmes depuis du JSON, pour JavaScript.
- `src/tokens.rs` : `Token`, `parse_tokens`, `check_tokens`, les tests.
- `src/component.rs` : `Component`, `Variant`, `Flag`, `Attr`, `Slot`, `Content`, `Fixed`, `Var`, `parse_component` (le commentaire de doc) ; `read_tag` lit une ligne de tag et rend `Result<(), Diag>` (opérateur `?`) ; les tests.
- `src/rule.rs` : le CSS d'un composant après son commentaire : `read_rules` (une seule règle), `read_head` (le sélecteur), `part_selector` (une pièce), `read_block` (déclarations, `var()` et règles imbriquées, en un seul parcours).
- `src/css.rs` : le seul module qui parle à `cssparser`. Deux passes : `check` (bien formé ?), puis `read_items` (regrouper). `read_css` rend `Result<Vec<Item>, Diag>` (`Item` : `Comment`, `Declaration`, `Block`) ; `read_selector` lit `element[attr="valeur"]…`, `read_vars` les `var(--x)` d'une valeur, `read_styled` un sélecteur imbriqué (`&[…]:hover`) et rend les attributs stylés (`Styled`).
- `src/doc.rs` : `doc_lines`, les lignes d'un `/** … */`.
- `src/style.rs` : `check_styles`, le commentaire comparé au CSS.
- `src/reads.rs` : `check_reads`, les `var()` comparés à `tokens.css` (`Read` : ce qu'une déclaration lit).
- `src/vars.rs` : `check_vars`, un `@var` est lu par le CSS et n'est pas un token.
- `src/diag.rs` : `Diag`, une erreur ; `Diag::new` pour en créer une, `render` pour l'afficher (avec ou sans couleurs), `summary` pour la dernière ligne.
- `src/suggest.rs` : `distance` entre deux mots, `did_you_mean`.

## Direction

- Rust : lire, vérifier, puis écrire un format intermédiaire (JSON).
- JS : lit ce format pour les types React, Vite, Next.
- Pas de `kachi types` ni `kachi gen` en Rust.
- Dépendances : `serde`, `serde_json`, `cssparser` (licence MPL-2.0).
- CSS borné : kachi accepte une liste de formes qu'il comprend ; le reste est une erreur.

## Écarts avec jig

- `tokens.css` manquant : erreur immédiate (jig : un diagnostic parmi d'autres).
- `index.css` : peut-être écrit par kachi au lieu d'être vérifié.
- `@slot` au lieu de `@children champ: Composant` ; `@content` ne sert qu'au contenu libre.
- `@host Card|Dialog` au lieu de `Card or Dialog`.
- Un slot ne prend que des composants privés (jig accepte aussi un composant sans `@parent`).
- Mots : « tag » = `@variant`… ; le tag HTML s'appellera `element`.
- Exemple : `example/design`, copie de celui de jig avec `@slot`. Celui de jig ne passe plus tel quel.
- `@host` au lieu de `@parent` : le mot qui va avec « slot » (Web Components). Vue/Svelte appellent « parent » celui qui fournit le contenu : l'inverse.
- Séparateurs : `|` entre des choix (`info|danger`, `Card|Dialog`), `,` entre les éléments d'une liste (`@for padding, gap`, comme en CSS). jig : espaces pour `@for`.
- `?` toujours sur le nom (`size?`, `placeholder?`, `header?`) ; pas de `:` ni de `*` dans `@slot`. jig : `@children header: CardHeader?`, `ListItem*`.
- `@content` au lieu de `@children` (jig) : va avec slot/host, et n'est pas lié à React.
- Exemple : le variant de `Button` s'appelle `kind` (jig : `variant`, d'où `@variant variant`).
- Tiret obligatoire avant le texte d'un tag (comme TSDoc : `@param x - …`). jig : texte libre sans séparateur.

## Attributs fixes

- Un attribut écrit avant `data-component` est fixe : `input[type="checkbox"][data-component="Checkbox"]`. Chaque instance le porte, avec cette valeur ; la vue ne le choisit pas, ce n'est pas une prop. Pareil pour une pièce : `& > h2[role="heading"][data-component="CardHeader"]`.
- Vérifications : écrit une fois, `data-component` en dernier, ni `style` ni `data-*` (`selector-syntax`) ; pas aussi une `@attr` (`fixed-attr`).
  - `data-*` (décidé le 2026-12-08) : `[data-tone="info"]` avec `@variant tone` se contredisaient (toujours cette valeur / au choix de la vue). `data-testid` est refusé aussi : `data-component` identifie déjà le composant. C'était la règle de jig.
  - La raison, plutôt qu'une liste de noms : un attribut fixe est libre, sauf s'il appartient à une forme de kachi. `style` appartient à `@var`, `data-*` aux variants, aux flags et à `data-component`. Une liste de noms permis (`type`, `role`, `aria-*`) suivrait HTML ; une liste d'interdits grandirait.
- `@fixed type="checkbox"`, une ligne du commentaire à la place du sélecteur : écrit le 2026-12-08, retiré le 2026-12-09 par Vincent.
  - Pourquoi il avait été écrit : `[…]` veut dire « toujours » à la racine et « quand » en imbriqué (Vincent a lu `input[disabled][data-component]` comme « le style d'un champ désactivé ») ; la racine n'avait plus qu'une forme.
  - Pourquoi il est retiré : il ne tenait que par un lecteur. Le lecteur React écrivait l'attribut sur chaque instance ; en HTML + CSS seuls, plus rien ne le faisait respecter (`<input type="text" data-component="Checkbox">` recevait le style). Dans le sélecteur, c'est le CSS écrit qui le fait, sans outil.
  - L'ambiguïté « toujours / quand » revient avec le sélecteur. Acceptée.
  - Évoqué par Vincent, pas tranché : garder `@fixed` et laisser `kachi css` écrire le sélecteur complet dans la feuille générée. Avis de Claude : non. La feuille générée ne serait plus le CSS écrit (aujourd'hui `kachi css` ne fait que ranger les fichiers en couches), et un fichier de composant chargé tel quel perdrait le filtre : la garantie dépendrait encore d'un outil.
  - Écarté aussi ces jours-là : la même chose en imbriqué sans tag (`input[data-component="X"] { &[type="checkbox"] { … } }`, kachi ne distinguerait pas « toujours » de « quand ») ; `@attr type="checkbox"` (un tag, deux sens).
- Le filtre a un raté connu : `<input data-component="TextField">` sans `type` est un champ texte valide, et n'a aucun style.
- Un attribut fixe stylé dans la règle (`&[type="text"]` ou `&[type="checkbox"]` sous `input[type="checkbox"]`) : `wrong-style` depuis le pas 53. La règle s'applique toujours, ou jamais.
- `id`, `class`, `on…` fixes : acceptés (jig les refusait). Penchant de Claude : les laisser, c'est de la bonne pratique HTML et pas une incohérence (condition 5) ; un lecteur refuse ce qu'il ne sait pas écrire. Pas tranché par Vincent.
- Attribut sans valeur (`select[multiple]`, `video[controls]`, `input[readonly]`) : accepté (décidé par Vincent le 2026-12-09 : des cas valides à supporter dès maintenant, sans attendre un composant de l'exemple). Il est sur chaque instance. JSON : `"value": null`. Lecteur React : `multiple: true satisfies ComponentProps<"select">["multiple"]`.
  - `[multiple=""]` ne le remplaçait pas : React lit une chaîne vide comme « faux » pour un attribut booléen. Une valeur vide reste une valeur (`img[alt=""]` → `alt: ""`).
  - kachi ne sait pas quels attributs sont booléens (pas de table HTML). C'est tsc qui refuse `img[alt]` (`alt: true` n'est pas une chaîne), par le `satisfies` : ajouté par Claude, pas demandé. Les attributs fixes avec une valeur n'ont pas de `satisfies` : `aria-valuemin="0"` est une chaîne, React attend un nombre, et l'accepte quand même.
  - Mêmes refus qu'avec une valeur : `[style]`, `[data-strong]`, écrit deux fois, après `data-component` (`selector-syntax`) ; aussi une `@attr` (`fixed-attr`). `section[data-component]` sans nom : `selector-syntax`.
  - Ce que ça rouvre : `input[disabled][data-component="Field"]`, écrit en pensant « le style d'un champ désactivé », passe maintenant sans erreur, et le champ est désactivé partout. Ce style s'écrit `&:disabled { … }`.
- Dans l'exemple : huit composants (`type`, `role`, `aria-valuemin`, `aria-valuemax`).

## Attributs stylés (pas 53, décidé avec Vincent le 2026-12-09)

- Avant : seuls les `data-*` stylés étaient comparés au commentaire. `Tab` stylait `&[aria-selected="true"]` sans rien déclarer : `kachi check` disait ok, et le `Tab` de `design.ts` n'avait aucune prop pour poser l'attribut. Le style était inatteignable.
- Maintenant : un attribut stylé qui n'est pas un `data-*` est un `@attr` (`check_styled` dans `style.rs` depuis le pas 54, une erreur au plus par attribut stylé).
  - Pas déclaré : `undeclared-style`, avec un `fix` qui écrit la ligne (`@attr aria-selected true|…`, ou `@attr open boolean` sans valeur) et un « did you mean » parmi les `@attr`.
  - Ensemble (`true|false`) : la valeur stylée en fait partie (`unknown-value`) ; sans valeur (`&[loading]`), `wrong-style`, comme un variant.
  - `boolean` : stylé seul (`&[open]`, `&:not([open])`). Avec une valeur : `wrong-style`, dont le `fix` propose `true|false`.
  - `string`, `number` : pas de valeur à styler (`wrong-style`) ; `&[title]` et `&:not([title])` passent.
  - `&:not([x])` sur un attribut obligatoire : `wrong-style`, comme un variant. Pas pour `boolean` : absent est un de ses deux états.
  - Fixe dans le sélecteur : `wrong-style` (toujours ou jamais).
- Pourquoi : sans cela, l'auteur est poussé à doubler l'état (`data-selected` et `aria-selected`), que la vue doit garder d'accord et que kachi ne peut pas comparer. Aucune table HTML : kachi compare ses propres formes.
- Un seul sens : un attribut du navigateur n'a pas à être stylé (`href`). Les `data-*`, eux, n'existent que pour le style.
- `boolean` veut dire présent ou absent, comme en HTML (`checked`, `open`, `multiple`). Un attribut que HTML écrit `true` ou `false` est un ensemble : `@attr aria-selected true|false`. Avant, `boolean` couvrait les deux, que seul React confond (il écrit `aria-invalid="true"` pour `true`).
  - kachi ne sait pas quels attributs sont booléens (pas de table) : il ne le fait respecter que là où le CSS style une valeur. Ailleurs, c'est à l'auteur (condition 5).
  - Dans l'exemple : `aria-selected true|false` déclaré sur `Tab` ; `aria-invalid? boolean` devient `aria-invalid? true|false` sur `TextField`, `Select`, `TextArea`, et l'`@example` de `Field` écrit `aria-invalid="true"` (avant : `aria-invalid` seul, qui ne veut pas dire « invalide »).
  - Coût en React : la prop est `"aria-invalid"?: "true" | "false"`, plus un booléen. La vue écrit `aria-invalid={invalid ? "true" : undefined}`. Piste, pas faite : le lecteur React pourrait écrire `boolean` pour un ensemble `true|false` (React écrit lui-même `"true"`).
  - Réglé au pas 54 : un `boolean` ne prend pas de `?` et n'est jamais obligatoire.
- Rust : une fonction qui rend `Option<Diag>` ; un `match` sur un tuple `(kind, &styled.value)` avec des gardes (`if styled.not && !attr.optional`) ; les deux boucles de `check_styles` (les attributs d'abord, avant la closure `error`, parce qu'elle emprunte `diags` tant qu'elle sert).

## Un seul tag : `@attr` (pas 54, décidé avec Vincent le 2026-12-09)

- Avant : `@variant tone info|danger`, `@flag strong`, `@attr href string`. Maintenant : `@attr data-tone info|danger`, `@attr data-strong boolean`, `@attr href string`. Cinq tags au lieu de sept.
- Les sections d'avant écrivent encore `@variant tone` et `@flag strong` : lire `@attr data-tone` et `@attr data-strong boolean`.
- Pourquoi : les pas 52 (les noms comme le HTML les écrit) et 53 (tout attribut stylé est déclaré) avaient rapproché les trois tags au point que la différence ne tenait plus qu'au préfixe `data-`. `style.rs` écrivait la même vérification deux fois.
- Ce que la fusion règle, trouvé à la review du 2026-12-09 :
  - `@attr data-foo boolean` passait, puis `&[data-foo]` disait « no variant or flag foo » : le commentaire déclarait, l'erreur niait.
  - `@flag data-strong` passait et s'écrivait `data-data-strong`.
  - Un `@flag` était toujours facultatif, un `@attr checked boolean` obligatoire en React : les deux sont « présent ou absent ». Maintenant un `boolean` ne prend jamais de `?`, et `optional` vaut vrai dans le JSON. Dans `design.ts` de l'exemple, c'est la seule différence : `checked?: boolean` sur `Checkbox` et `Radio`.
- Ce qui reste de la différence, porté par le nom :
  - Un `data-*` est le propre du composant, là pour le style : un ensemble ou `boolean` (`string`, `number` : `tag-syntax`, le `fix` renvoie à `@var`), et il doit être stylé (`unstyled`). Un attribut du navigateur (`href`) n'a pas à l'être.
  - Un `data-*` ne garde pas de majuscules (`data-fullWidth` : `invalid-name`) ; `viewBox` oui.
- Un ensemble a au moins deux valeurs : `@attr data-kind primary` est refusé (`primary is not a type`). Avant, `@variant tone danger` passait. Une seule valeur facultative, c'est un `boolean` ; une seule valeur obligatoire, c'est un attribut fixe.
- Noms partagés : sortis du Rust au pas 59 (voir « kachi ne connaît pas sa cible »).
- Coût accepté : plus long à écrire, et le mot « variant » sort du langage.
- Ouvert : un `data-*` sans style (`data-testid`, un crochet pour du JS) n'a pas de forme. À voir si le besoin se présente.
- Aussi dans ce pas : `&[href]` non déclaré propose `boolean` ou `href? string` (kachi ne sait pas lequel) ; `@slot multiple - The rows.` dit où va le texte.
- Rust : des méthodes sur une `struct` (`impl Attr { fn is_data(&self), fn values(&self) }`) ; `strip_prefix(…).unwrap_or(name)` ; `as_deref()` pour comparer un `Option<String>` à un `Option<&str>`. La closure `error` de `check_styles` est partie : trois `diags.push(Diag::new(…))`.

## React et HTML ne s'écrivent pas pareil : deux endroits (pas 57 et 58, décidé avec Vincent le 2026-12-09)

- Les deux réglés dans le lecteur React seul : le CSS et le JSON restent ceux du HTML.
- Pas 57, `true|false` : un ensemble qui vaut exactement `true|false` (dans un ordre ou l'autre) est une prop `boolean`. `@attr aria-invalid? true|false` → `"aria-invalid"?: boolean`, la vue écrit `aria-invalid={invalid}`. Avant : `"true" | "false"`, et `aria-invalid={invalid ? "true" : undefined}`.
  - Vaut aussi pour un `data-*` : `"data-open": props.open`, donné tel quel (pas le `? "" : undefined` d'un `boolean`).
  - `true|false|page` reste une union de chaînes.
  - `satisfies` reste : tsc refuse `design.ts` si React ne prend pas de booléen pour cet attribut.
- Pas 58, `value` d'un `select` et d'un `textarea` : le lecteur le donne sans rien déclarer, comme les gestionnaires. `Value<"select">` = `Pick<ComponentProps<"select">, "value" | "defaultValue">`, écrit une fois, seulement si un composant ou une pièce est un `select` ou un `textarea`.
  - Pourquoi : `@attr value string` sur un `select` n'est pas un attribut HTML. En HTML, la valeur s'écrit dans l'élément (`selected` sur une option, le texte d'un `textarea`). React, lui, veut `value` sur l'élément et refuse l'écriture HTML. Le CSS déclarait donc une prop de React sous le nom d'« attribut ».
  - `@attr value` (ou `defaultValue`, ou un `data-value`) sur l'un des deux : refusé par le lecteur, là où il est déclaré. kachi lui-même ne le refuse pas : pas de table HTML.
  - `defaultValue` vient avec `value` : ce sont les deux façons que React a de donner la valeur (contrôlée ou non). Le type est celui de React (une chaîne, un nombre, un tableau pour `multiple`), plus `string` seulement. `value` devient facultatif.
  - `input` n'est pas concerné : `value` et `checked` y sont de vrais attributs HTML, qui restent déclarés.
  - Dans l'exemple : `@attr value string` retiré de `Select` et de `TextArea`. Celui de l'option de `Select` reste (vrai attribut).
  - Limite qui reste : en HTML seul, rien dans le CSS ne dit comment choisir l'option (`selected` n'est pas déclaré sur la pièce, et React l'y refuserait).
- Vérifié le 2026-12-09, à la demande de Vincent :
  - À l'exécution, React 19.3.1 (`react-dom/server`) : `aria-invalid={true}` → `aria-invalid="true"`, `{false}` → `"false"`, `{undefined}` → rien ; `data-open={true}` → `data-open="true"` ; `<select value="b">` → `<option value="b" selected="">` ; `<textarea value="hello">` → `<textarea>hello</textarea>`. React écrit donc la forme HTML à partir de la prop. `selected` sur une option et du texte dans un `textarea` donnent un avertissement.
  - react.dev (`select`, `textarea`) : `value` et `defaultValue` ; `selected` sur `<option>` n'est pas pris en charge ; `<textarea>` n'accepte pas d'enfants ; un `value` contrôlé demande `onChange`. La page des props communes ne dit rien du booléen donné à `aria-*` ou `data-*` : c'est l'exécution qui le montre.
  - MDN : `select` a `autocomplete`, `autofocus`, `disabled`, `form`, `multiple`, `name`, `required`, `size` ; `textarea` n'a pas `value` non plus, sa valeur est entre ses balises. Le select personnalisable et `<selectedcontent>`, récents, n'ajoutent pas d'attribut `value`.
  - MDN, `aria-invalid` : `true`, `false` (par défaut), `grammar`, `spelling` ; absent ou vide, c'est `false`. C'est bien un ensemble, pas un attribut présent ou absent (pas 53).

## kachi ne connaît pas sa cible (pas 59, décidé avec Vincent le 2026-12-09)

- Question de Vincent : kachi est-il indépendant de sa cible, ou porte-t-il des particularités de React ?
- Vérifié : aucune mention de React, de JSX, de props ou de TypeScript dans `src/`. Tout ce qui est propre à React est dans `react.mjs` : `key`, `ref`, les noms en `onXxx`, la table `for` → `htmlFor`, le camelCase, `satisfies`, les gestionnaires, `value` d'un `select`, `boolean` pour `true|false`.
- Une règle venait des lecteurs : attributs, vars et slots partageaient leurs noms, et `data-tone` comptait comme `tone`. En HTML, l'attribut `title`, la place `title` et la propriété `--title` sont trois choses. La règle n'existait que parce qu'un lecteur en fait des props.
- Maintenant : le Rust ne refuse que la même chose déclarée deux fois (le même attribut, le même var, la même place). `Component.names` et le paramètre `taken` sont partis ; `check_name` reçoit la ligne de la première déclaration (`Option<usize>`).
- Le lecteur React refusait déjà deux props du même nom (`checkProps`) : rien à y ajouter, sauf des tests. Message : `components/Card.css:3: title is the name of two props; rename one`.
- Ce que ça coûte : l'erreur vient du lecteur, donc de `kachi json | react.mjs` ou du plugin Vite, plus de `kachi check`. Un design system peut passer `check` et être refusé par un lecteur.
- Reste mineur, laissé : les champs du JSON en camelCase (`contentDoc`). Le nom d'un composant en PascalCase en était un autre, réglé au pas 61.
- L'élément (pas 60) : il devait être tout en minuscules, raison notée à l'époque : le lecteur React. La règle bloquait `foreignObject`, `clipPath`, les vrais noms du SVG, qui est sensible à la casse. Maintenant la règle d'un attribut du navigateur (`is_name(…, true)`) : une minuscule, puis lettres, chiffres, tirets, majuscules permises. `DIV` reste refusé. Rien à changer dans le lecteur React.
- Limite : il n'y a qu'un lecteur. L'indépendance ne sera prouvée qu'avec un deuxième.

## Le nom d'un composant (pas 61, décidé avec Vincent le 2026-12-09)

- Avant : `span[data-component="Badge"]` dans `components/Badge.css`, une majuscule puis des lettres et des chiffres (`DatePicker`). Maintenant : `span[data-component="badge"]` dans `components/badge.css`, et `date-picker` dans `components/date-picker.css`.
- Les sections d'avant écrivent encore `Card`, `CardHeader`, `components/Card.css` : lire `card`, `components/card.css`. Les erreurs disent `header of card`.
- Pourquoi : c'était le dernier nom du langage qui ne s'écrivait pas comme le HTML. La majuscule vient des frameworks (JSX l'impose, Vue et Svelte la recommandent), pas du HTML, qui ne demande rien à la valeur d'un attribut. Suite du pas 52 et de « kachi ne connaît pas sa cible ».
- Une seule règle de nom pour tout : `is_name`. `is_component_name` est parti. `Card`, `date_picker` : `invalid-name`. Un fichier `components/Card.css` ne peut donc plus être juste : `wrong-name` dit de le renommer.
- Lecteur React : `pascal()` écrit `DatePicker` et `DatePickerProps` depuis `date-picker` ; le HTML garde `data-component="date-picker"`. Deux composants qui donnent le même nom (`col-2` et `col2`) sont refusés par le lecteur.
- Ordre des composants : par nom, sans le `.css` (`page` avant `page-title` ; avec l'extension, le tiret passait avant le point). `design.ts` de l'exemple garde le même ordre qu'avant.
- `example/design` : les 27 fichiers renommés (`git mv`, en deux temps : un changement de majuscules seul n'est pas un renommage sur le disque d'un Mac). Le texte des descriptions dit encore « A tab of a TabList » : c'est de la prose, laissée.
- Coût accepté : `DatePicker` est aussi le nom qu'on donne au composant hors du code ; le CSS écrit maintenant `date-picker`.

## Review du 2026-12-09, après le pas 61 : quatre défauts corrigés (pas 62)

- `wrong-name` : pour `components/Card.css` avec `data-component="card"`, le `fix` proposait d'écrire `[data-component="Card"]`, qui n'est plus un nom. Quand le nom du fichier n'en est pas un, le `fix` dit seulement de renommer le fichier. Introduit au pas 61.
- Un composant `object` cassait `design.ts` : sa fonction s'appelle `Object` et masque le global, que `handlers` appelait (`Object.fromEntries`). `handlers` est maintenant écrit sans aucun global (une boucle `for … in`, et `{ [name: string]: unknown }` au lieu de `Record`). Existait avant le pas 61 (`Object.css`). `date`, `handlers` comme noms de composants passaient déjà. Une vue qui importe `Date` ou `Map` de `design.ts` masque le global chez elle : c'est visible dans son fichier, laissé.
- Le premier exemple du README ne passait pas `kachi check` (`info` et `data-strong` sans style). Deux lignes de CSS ajoutées ; vérifié avec kachi.
- Le tri des composants (`page` avant `page-title`) n'avait pas de test, et il y avait deux tris dont un seul corrigé d'abord. Un test dans `sources.rs`.
- Pas fait, à décider : un `textarea` avec `@content` reçoit `children` et `value` ; tsc l'accepte, React avertit. Le lecteur pourrait refuser `@content` sur un `textarea`.

## Le `design.ts` généré passe par tsc dans les tests (pas 63, 2026-12-09)

- Avant : les tests du lecteur React comparaient du texte ; que tsc accepte `design.ts` n'était vérifié qu'à la main (`npm run build` dans `example/app`). Le défaut du composant `object` (pas 62) est passé comme ça.
- `npm/kachi/readers/tsc.test.mjs`, trois tests, lancés avec les autres par `node --test npm/kachi/` :
  - tsc signale bien une erreur dans un fichier qu'on lui donne (sinon un test qui ne lit rien passerait pour un test qui ne trouve rien) ;
  - `example/design` : génère `design.css` et `design.ts` dans `example/app/src` (les fichiers du plugin Vite, hors de git) et passe tsc sur l'application entière, `App.tsx` compris ;
  - `tests/react` : un design system de 11 composants nommés d'après ce que `design.ts` utilise lui-même (`object`, `date`, `map` ; `react-element`, `react-node`, `component-props`, `key` ; `handlers`, `keyed`, `value`), plus `foreignObject`. Vérifié : avec l'ancien `handlers` (`Object.fromEntries`), ce test échoue.
- tsc et les types de React sont ceux de `example/app` (`node_modules`) : pas de dépendance ajoutée au paquet `kachi`. Sans `npm install` dans `example/app`, le test échoue en le disant. Le workflow de publication fait `npm ci` dans `example/app` avant les tests.
- `tests/react` est généré dans un dossier temporaire, qui trouve React par un lien vers `example/app/node_modules` et prend le `tsconfig.json` de l'exemple (`extends`). `files: ["design.ts"]` et pas `include: ["."]` : tsc 7 ne trouve rien à inclure dans un dossier dont le nom contient un point.
- Appris : un type importé (`ReactElement`) et une fonction du même nom dans le fichier ne se gênent pas pour tsc ; un global (`Object`) masqué par une fonction, si.
- Limite : seul `design.ts` de `tests/react` est vérifié, pas une vue qui s'en sert.

## Un var s'écrit comme le CSS le lit (pas 64, décidé avec Vincent le 2026-12-09)

- Avant : `@var progress number`, lu par `var(--progress)`, posé par `style="--progress: 40"`. Maintenant : `@var --progress number`. Les sections d'avant écrivent encore `@var progress` : lire `@var --progress`.
- Pourquoi : c'était le seul nom qui changeait entre le commentaire et le CSS. Un attribut s'écrit `data-tone` partout (pas 54), un token `--space-sm` partout ; le var perdait ses deux tirets dans le commentaire. Vincent a demandé si kachi était cohérent sans le lecteur : c'était l'écart restant.
- JSON : `name` vaut `--progress`, le champ `property` est parti (il disait la même chose deux fois).
- Nom : deux tirets, puis un nom comme les autres (`is_name`). `@var progress number` : `invalid-name`, avec le `fix` qui montre `--progress`.
- Les contrôles se lisent maintenant tels quels : un `@var --progress` est lu par un `var(--progress)`, et n'est pas un token du même nom.
- Lecteur React : la prop est `progress` (`--max-width` donne `maxWidth`), comme `data-tone` donne `tone`. `design.ts` de l'exemple n'a pas changé d'un caractère.
- Rust appris : `Option::is_some_and(f)`, vrai quand il y a une valeur et que `f` dit vrai pour elle (`name.strip_prefix("--").is_some_and(|rest| is_name(rest, false))`).
- Écart restant, noté et laissé : le JSON nomme le texte `description`, `doc` et `contentDoc`. (`?` pour un attribut et `optional` pour un slot n'en est pas un : voir le pas 65.)

## `@slot` sur chaque pièce : `one`, `optional` ou `multiple` (pas 65, décidé par Vincent le 2026-12-09)

- Avant : `@slot optional` ou `@slot multiple`, et pas de ligne pour « exactement un ». Maintenant chaque pièce écrit sa ligne : `@slot one`, `@slot optional` ou `@slot multiple`. Les sections d'avant qui disent « sans ligne, exactement un » ne valent plus.
- Une pièce sans `@slot` dans son commentaire (ou sans commentaire) : `part-without-slot`, sur la ligne de la pièce, comme `token-without-for` pour un token. Pas dit quand le commentaire a déjà une erreur : on la corrige d'abord.
- D'où ça vient. Vincent a proposé `@slot?` et `@slot[]` pour n'avoir qu'un signe pour « optionnel ». Écarté (avis de Claude, accepté) : `?` suit un nom (`@attr href?`) et le slot n'a pas de nom dans le tag ; `[]` vient de TypeScript et se lit comme un sélecteur d'attribut ; `@slot optional` s'écrit déjà comme `@content text`, un tag puis un mot d'une petite liste. Puis Vincent a demandé le mot pour le cas obligatoire : `one`, pas `required` (c'est le mot du JSON, il répond à « combien », et `required` appellerait `@slot required multiple`). Vincent a alors décidé que la ligne est toujours là.
- Claude avait déconseillé de rendre la ligne obligatoire, parce qu'accepter `@slot one` en plus du défaut aurait fait deux façons d'écrire la même chose. Obligatoire, il n'y en a qu'une : l'objection tombe.
- Ce que ça donne : le commentaire dit les trois valeurs de `arity` du JSON, mot pour mot, et `@slot` marque chaque pièce dans le fichier.
- Coût : une ligne de plus par pièce qui en prend un ; un commentaire devient obligatoire au-dessus de chaque pièce. Dans `example/design`, 5 pièces (field, fieldset, table).
- Le JSON et le lecteur React n'ont pas changé.

## Le mapper tsc : écrit, puis écarté (2026-12-07)

- Décision de Vincent : au plus simple pour sortir kachi. On reste sur `design.ts` écrit par le plugin Vite ; pas de mapper dans le dépôt.
- Pourquoi : le mapper n'apporte rien à Vite (il ne sert que les types de tsc). L'import depuis le CSS demande deux pièces, le mapper et un plugin Vite qui sert les mêmes modules, plus TypeScript 7.1 et `--runExternalCode`. Il ne vérifie rien de plus : c'est le même TypeScript, sans fichier généré.
- Ce qui a été écrit (100 lignes, 5 tests, vérifié avec tsc 7.1.1-rc sur `example/design`) : le protocole et l'appel à `kachi json` ; un module par fichier CSS ; un composant avec `@host` ne donne que ses props, chaque hôte a sa copie privée de la fonction (jig fait le même choix).
- Observé sur la 7.1.1-rc : `package` peut être un chemin relatif ; le `package.json` du mapper doit avoir un `name` (`TS18077`) ; `allowArbitraryExtensions` n'est pas nécessaire ; `kachi json` relancé à chaque fichier coûte 13 ms.
- Corrigé en lisant jig après coup : `optionDiagnostics` marche avec `configIdentity`, un `path`, et `dynamicConfig: true` dans le `package.json`.
- Si on y revient : d'abord le plugin Vite (module virtuel dont le nom ne finit pas par `.css`), puis le mapper. Sans éditeur, le survol, le texte non enregistré et la surveillance des fichiers comptent peu ; le `fix` dans le message compte.

## Liens par `id`, contenu typé, compilateur : écartés ; la pièce qui est un composant : en piste (2026-12-13 et 14)

Rien de ceci n'est dans kachi. Seuls `example/design/components/field.css`, `example/app` et `example/native` ont changé.

- Ce que HTML fait seul, sans JavaScript : `example/native`, une page par comportement, testées dans Chromium 156 (Safari et Firefox : d'après MDN, caniuse et web.dev, pas testés). Servi par l'entrée `native` de `.claude/launch.json`.
  - Sans `id` : quand un élément est dans l'autre (`summary` dans `details`, `label` autour du champ, `legend` dans `fieldset`, `form method="dialog"` dans son dialogue) ou qu'ils partagent un `name` (radios, `details`).
  - Avec un `id` : dès qu'un élément agit sur un autre qui n'est ni son parent ni son enfant. `commandfor`, `popovertarget`, `interestfor` (Chrome seul), `list`, `form`, `label for`, `aria-describedby`, `aria-labelledby`.
  - HTML n'a pas d'onglets : des `details` de même `name` disposés en onglets restent des dépliants pour un lecteur d'écran.
- `field` n'a plus d'`id` : c'est le `label` lui-même, avec trois pièces, `label` (texte), `control` (contenu libre) et `error` (texte, facultative). L'erreur est dans le label, donc lue avec le nom du champ. Avant : un `div`, l'erreur hors du label, liée par `aria-describedby` et un `id` que la vue donnait deux fois (comme jig). `data-inline` est passé de la pièce `label` au champ. L'erreur s'affiche quand la vue la donne ; pas de masquage par `:user-invalid`, qui cacherait une erreur venue du serveur. Pas testé avec un lecteur d'écran. Réserve trouvée (TPGI, 2025) : Dragon et Voice Control d'Apple ne trouveraient pas un champ par un label qui est seulement autour de lui.
  - Laissé : `@attr aria-describedby? string` sur `text-field`, `text-area` et `select`, que l'exemple n'utilise plus.
- Lien par `id` déclaré dans le CSS (`@ref popovertarget panel`, ou `@attr popovertarget #panel`) : écarté.
  - Dans le CSS, kachi ne vérifierait qu'un nom de pièce : une faute de frappe, qu'on voit au premier clic.
  - Ce qui vaut quelque chose est l'`id` écrit par le lecteur (`useId`) : rien en HTML seul, donc contre la règle du 2026-12-09.
  - Les liens courants sont entre deux composants (un bouton et son dialogue, un champ et son erreur) : seule la vue connaît les deux bouts.
  - jig n'avait rien non plus : `@attr id string` d'un côté, `@attr aria-describedby? string` de l'autre.
- Vérifier le HTML rendu (`kachi html`, proposé par Claude) : écarté par Vincent.
- Contenu typé (`@content one text-field|select`, `@content multiple tab`) : écarté.
  - Faisable en React : la vue donne des props au lieu de JSX, une union par `component`, et tsc refuse le reste. tsc ne distingue pas `<Button />` de `<Badge />` (tous deux `JSX.Element`).
  - Mais il bloque des cas valides et courants : un composant de l'application qui enveloppe un composant du design system, un élément autour (`Suspense`, infobulle), un composant tiers, du texte mêlé. `@content` libre est l'endroit où l'application compose.
  - Là où le HTML impose les enfants, les pièces le font déjà. Pas de cas réel (condition 1).
- Des indications pour les lecteurs : non. `@slot` et `@content` décrivent le HTML ; un tag qui ne veut rien dire sans React ne passe pas la condition 2 (`@event` est le précédent). Ce qui manque au lecteur React se déduit du JSON : voir ses questions ouvertes.
- kachi compilateur de CSS : non.
  - `@mixin` et `@apply` ne sont dans aucun navigateur (MDN ; brouillon css-mixins-1 du 2026-12-05, marqué expérimental ; dans Chromium 156, les deux sont ignorés et `@function` marche).
  - `kachi css` recopie les fichiers dans trois couches sans y toucher : la source est du CSS que le navigateur lit. Compiler ferait de kachi un langage au-dessus de CSS, à tenir au rythme d'un brouillon.
  - Le jour où les navigateurs exécutent les mixins : deux formes de plus à lire, rien à compiler.
- Une pièce qui est un composant existant : en piste, pas commencée.
  - La notation, que Vincent aime : `& > button[data-component="button"][data-slot="trigger"]`. Pas de tag : le sélecteur est le HTML tel qu'il sera écrit, `<button data-component="button" data-slot="trigger">`. `button.css` s'applique par `data-component`, l'hôte par `data-slot` : pas de style recopié, pas de mixin.
  - Refusé par Vincent (2026-12-14) tel que proposé : l'hôte pouvait déclarer ce qu'il voulait sur le bouton, dont l'aspect ne dépendait plus de son seul fichier.
  - La variante que Vincent aime : l'hôte place, il ne style pas. Dans cette règle, seules les propriétés qui placent un élément dans son parent : `grid-area`, `grid-row`, `grid-column`, `justify-self`, `align-self`, `order`. Une autre : `reaches-component`. `margin` n'y est pas (c'est `gap`) ; `flex` reste à trancher. Ce serait la première liste de propriétés dans kachi.
  - Le reste de la forme : la pièce ne déclare rien à elle (ni `@attr`, ni `@var`, ni `@content`, ni pièce), seulement `@slot` ; `unknown-component` et `wrong-element`, qui regardent un autre fichier (`unknown-component` était parti au pas 38) ; dans le JSON, `component` vaut le nom ; le lecteur React donne au slot les props du composant. Pas de règle imbriquée dans cette pièce au début.
  - Aujourd'hui cette écriture donne `selector-syntax` (un `data-*` fixe).
  - Un choix entre plusieurs composants (le `control` de `field`) n'est pas couvert, et la vue ne peut plus y mettre un composant à elle.
  - Avec le lien par `id` par-dessus : sur la pièce, `@attr popovertarget #panel` dit que cet attribut du bouton n'est plus donné par la vue et vaut l'`id` de la pièce sœur `panel`. Le lecteur écrit l'`id`, la vue n'en voit aucun. Même réserve qu'au-dessus : en HTML seul, l'auteur écrit l'`id` à la main et rien ne le vérifie.
  - Plusieurs boutons (oui et non dans un dialogue) : deux slots du même composant, `[data-slot="no"]` et `[data-slot="yes"]`, chacun placé par l'hôte ; ou un seul slot `@slot multiple` quand leur nombre est libre. Dans un `form method="dialog"`, ils ferment le dialogue sans `id` : le seul lien est celui du bouton qui l'ouvre.
  - Un attribut du composant que l'hôte fixe s'écrirait dans le sélecteur, comme tout attribut fixe : `& > button[command="show-modal"][data-component="button"][data-slot="trigger"]`. Pas décidé.
  - `commandfor` : les types de React 19.3.3 n'ont pas `commandFor`, le lecteur React le refuserait (`satisfies`). `popovertarget` passe.
