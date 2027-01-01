# Décisions

Pourquoi kachi est comme il est, ce qui a été refusé, et ce qui reste ouvert. Ce que kachi fait est
dans [docs/](docs/) ; le détail de chaque étape est dans l'historique git de `NOTES.md` et `PLAN.md`,
supprimés le 2026-12-22.

Une décision qui change se corrige ici, à sa place : pas de journal.

## Quand une forme entre dans kachi

Quand les cinq conditions sont vraies :

1. Il y a un cas réel, un composant ou une page, qu'on ne peut pas écrire autrement.
2. kachi sait dire ce qu'il vérifie dessus. S'il ne peut que la laisser passer, c'est non.
3. Elle ne permet pas de contourner une règle existante.
4. Aucune forme existante ne le dit déjà : une seule façon d'écrire chaque chose.
5. Elle porte sur la cohérence entre ce qui est déclaré, stylé et les tokens. La qualité du CSS
   (contraste, `box-sizing`, `:focus-visible`) est l'affaire de qui l'écrit, et d'outils comme stylelint.

Et ce qu'une forme garantit ne dépend pas d'un lecteur : kachi marche aussi bien en HTML et CSS seuls
qu'en React.

## Le langage

- **Les noms sont ceux du HTML et du CSS**, écrits pareil dans le commentaire, le sélecteur et la
  page : `data-tone`, `--progress`, `date-picker`. Le camelCase est l'affaire du lecteur React.
- **Un seul tag pour les attributs, `@attr`.** `@variant` et `@flag` ne se distinguaient que par `data-`.
- **Un `data-*` doit être stylé** : il n'existe que pour le style. Un attribut du navigateur (`href`)
  n'a pas à l'être.
- **Un attribut stylé doit être déclaré.** Sinon la vue n'a aucun moyen de le poser.
- **`boolean` veut dire présent ou absent**, comme en HTML. `aria-selected` est un ensemble, `true|false`.
- **Un ensemble a au moins deux valeurs.** Une seule, facultative, est un `boolean` ; une seule,
  obligatoire, est un attribut fixe.
- **Un attribut fixe est dans le sélecteur**, pas dans un tag : c'est alors le CSS qui le fait
  respecter, même sans outil. Coût accepté : `[disabled]` veut dire « toujours » à la racine et
  « quand » dans une règle imbriquée.
- **`@var` n'a qu'un type, `number`.** L'unité est le choix du composant : `calc(var(--x) * 1px)`.
- **Une pièce s'écrit dans la règle de son hôte** et n'a pas de nom, seulement sa place (`data-slot`).
  L'attribut natif `slot` a déjà un sens dans le shadow DOM.
- **Chaque pièce dit combien sa place en prend** : `@slot one`, `optional` ou `multiple`. Pas de
  « au moins un » : seul TypeScript saurait le vérifier.
- **Des pièces ou `@content`, pas les deux.** Du contenu libre au milieu de pièces est une pièce.
- **Dans la règle d'un composant, les at-rules sont une liste** : `@media`, `@container`, `@supports`,
  `@starting-style`. Une liste de ce qui est refusé aurait laissé passer `@scope (.card)`, qui style un
  autre élément.
- **Un nom de `@keyframes` ou de `@property` n'est déclaré qu'une fois**, et n'est pas celui d'un token : il est
  global à la page, et le navigateur garde le dernier. Écrit dans la règle, `@keyframes` est ignoré par
  le navigateur : il va à côté.
- **`tokens.css` et `base.css` sont bornés.** Pas de `*` : il atteindrait l'intérieur des composants.
- **Pas de `data-theme`** : `color-scheme` sur la racine de la page suffit.

## Refusé

| Forme | Pourquoi |
|---|---|
| `var(--x, 8px)` | Contourne les tokens ; un token a toujours une valeur. |
| `--gap: 4px` dans un composant | Contourne le `@for` : `--pad: var(--color-fg); padding: var(--pad)`. |
| `&:is([data-tone="a"], …)` | Une liste à virgules le dit déjà. |
| `@event click` | kachi n'y vérifiait rien. Le lecteur React donne tous les gestionnaires de l'élément. |
| `@attr style`, `[style="…"]` | Laisserait écrire n'importe quel CSS. `style` est réservé aux `@var`. |
| `@example` | N'était pas lu. |
| Contenu typé, `@content one text-field\|select` | Bloque des cas courants : un composant de l'application autour, `Suspense`, du texte mêlé. |
| Lien par `id` déclaré dans le CSS | Les deux bouts sont en général dans deux composants : seule la vue les connaît. |
| Vérifier le HTML rendu, `kachi html` | Écarté. |
| Compiler le CSS (`@mixin`, `@apply`) | La source doit rester du CSS que le navigateur lit. |
| Le content mapper de tsc 7.1 | Écrit et essayé : ne vérifie rien de plus que `design.ts`, et demande `--runExternalCode`. |

## Le code

- Rust lit, vérifie, et écrit du JSON, sans lire de fichier lui-même. Il ne connaît ni React, ni les
  tables du HTML : ce qui en dépend est dans le lecteur, ou signalé par tsc.
- Un design system peut donc passer `kachi check` et être refusé par un lecteur : `data-title` et
  `title` font la même prop en React.
- `design.ts` et `design.css` sont écrits sur le disque : tsc et l'éditeur les voient.
- Dans `design.ts`, un attribut du navigateur est écrit avec `satisfies` : tsc refuse
  `@attr href number`. kachi n'a pas à suivre les types de React.
- Un `aria-*` non déclaré est une erreur de tsc, par un type qui les nomme tous (`UndeclaredAria`) : TypeScript
  accepte sinon tout attribut à tiret, et le `aria-label` d'une vue se perdait sans rien dire.
- Un slot prend un objet de props, pas du JSX : tsc ne vérifie pas le type d'un élément JSX.
- Un seul paquet npm, avec un `.wasm`. Un binaire natif hors npm viendra plus tard.
- La crate `wasm-bindgen` et `wasm-bindgen-cli` (`mise.toml`) doivent avoir la même version.
- Après un changement du Rust, `mise run wasm`, sinon l'exemple et les tests JS utilisent l'ancien kachi.

## Publier une version

1. Changer `version` dans `Cargo.toml`, puis `cargo check` pour mettre à jour `Cargo.lock`.
2. Commiter, puis pousser un tag de cette version : `v0.1.0` pour `0.1.0`.
3. Le workflow met la version en attente sur npm. `npm stage list kachi` donne son id, et
   `npm stage approve <stage-id>` la publie, avec la 2FA.

Avant la première :

- `npm trust github kachi --file release.yml --repo typicode/kachi --allow-stage-publish`, dans les
  deux jours qui précèdent la publication.
- Fusionner `rust-rewrite` dans `main` et rendre le dépôt public : npm lit le logo du README sur la
  branche par défaut.
- `kachi` 0.0.2 sur npm est l'ancien outil. La 0.1.0 le remplacera.

## Questions ouvertes

Dans kachi :

- `&:is(.a)` passe alors que `&.a` est refusé : ce qui est entre parenthèses n'est lu que pour ses attributs.
- `color: red` et `padding: 13px` passent, même quand un token existe.
- Un token qui en cite un autre dans `tokens.css` n'est pas vérifié.
- Un thème qui change autre chose qu'une couleur, et une `@font-face` partagée, n'ont pas de forme.
- Un `data-*` sans style (`data-testid`) n'a pas de forme.
- Une `@var` facultative non donnée hérite de celle d'un ancêtre qui a le même nom.
- `id`, `class` et `on…` fixes dans le sélecteur passent.
- `animation: puls` n'est pas comparé aux `@keyframes`, et deux fichiers peuvent déclarer une `@font-face` de la
  même famille.

Dans le lecteur React :

- Un `data-*` non déclaré (`data-testid`) ou un `aria-*` mal écrit (`aria-labl`) passe tsc et n'est pas écrit
  dans le HTML.
- Pas de `ref`.
- Un slot facultatif refuse `undefined` sous `exactOptionalPropertyTypes` : écrire `error?: T | undefined` ?
- Une pièce obligatoire sans aucune prop reste à donner : `rule={{}}`.
- Un `textarea` avec `@content` reçoit `children` et `value` : tsc l'accepte, React avertit.

Il n'y a qu'un lecteur : que le JSON suffise à un autre reste à prouver.

## En piste : une pièce qui est un composant existant

```css
/* dialog.css : le bouton garde l'aspect de button.css, le dialogue le place */
& > button[data-component="button"][data-slot="trigger"] { justify-self: end; }
```

- Pas commencé. Aujourd'hui, c'est un `selector-syntax`.
- L'hôte place et ne style pas : seulement `grid-area`, `grid-row`, `grid-column`, `justify-self`,
  `align-self` et `order`. Sans cette limite, l'aspect du bouton ne dépendrait plus de son seul fichier.
- La pièce ne déclare que `@slot`. Dans le JSON, `component` serait le nom ; en React, le slot prendrait
  les props du composant.
- Pas décidé : `flex`, un attribut du bouton fixé par l'hôte (`[command="show-modal"]`), un choix entre
  plusieurs composants.

## Plus tard

- D'autres lecteurs du JSON, et l'intégration à Next.
- `kachi fmt`, `kachi add`.
- `attr(data-progress type(<number>))` à la place de `@var`, quand tous les navigateurs le lisent.
