# Plan

kachi est la réécriture en Rust de [jig](../jig), étape par étape. jig sert de référence pour le
comportement et les messages d'erreur (son `README.md`, `src/` et `test/kachi.test.ts`), pas de
modèle à copier : chaque étape peut simplifier.

Chaque étape donne quelque chose qui se lance, et introduit une ou deux notions de Rust. L'ordre
va du plus simple à écrire au plus difficile : d'abord du texte pur, le vrai parsing CSS à la
phase 4.

## Phase 0 : les bases de la CLI

- [x] 1. Afficher les paramètres : `Vec`, `String`, `println!`.
- [x] 2. Lire le fichier passé en paramètre et l'afficher : `fs::read_to_string`, `Result`.
- [x] 3. Gérer les erreurs (pas de paramètre, fichier introuvable, code de sortie) : `Option`, `match`.
- [x] 4. Une sous-commande `kachi check <dir>` et un message d'usage : `match` sur du texte.

## Phase 1 : lire un design system sur disque

- [x] 5. Lister les `components/*.css` d'un dossier : `read_dir`, `Path`, itérateurs.
- [x] 6. Charger en mémoire `tokens.css` et les composants : `BTreeMap`. (`global.css` et `index.css` : plus tard, voir phase 5.)
- [x] 7. `kachi check` affiche `ok: N components` : fonctions, premier module (`mod`).

## Phase 2 : les tokens

- [ ] 8. Extraire les `--nom: valeur;` de `tokens.css` : découpage de chaînes, premiers tests (`#[test]`).
- [ ] 9. Lire les groupes `/** @for padding gap */` et rattacher chaque token à ses propriétés.
- [ ] 10. Premier diagnostic, au format de jig (`fichier:ligne  message [code]` puis `fix:`) : `struct Diag`, `impl Display`.

## Phase 3 : le commentaire de doc d'un composant

- [ ] 11. Trouver le `/** … */` avant la règle et le découper en lignes.
- [ ] 12. Lire `@variant tone info|danger`, `@variant size? sm|lg`, `@flag strong` : `enum`, `Option`.
- [ ] 13. Lire `@attr`, `@children`, `@parent`, `@example` : `enum` avec données.
- [ ] 14. Erreurs de syntaxe avec « did you mean » (distance entre deux mots) : emprunts, `&str` contre `String`.

## Phase 4 : le CSS d'un composant

- [ ] 15. Choisir comment lire le CSS (une bibliothèque Rust ou un petit lecteur maison) : dépendances dans `Cargo.toml`.
- [ ] 16. Lire la règle racine `span[data-component="Badge"]` : tag, nom, attributs fixes.
- [ ] 17. Relever les styles `&[data-tone="info"]`.
- [ ] 18. Vérification croisée : chaque valeur déclarée a un style, chaque `data-*` stylé est déclaré.
- [ ] 19. Relever les `var(--x)` : le token existe, et son `@for` couvre la propriété.

## Phase 5 : le projet entier

- [ ] 20. `index.css` : à décider. Piste : kachi l'écrit lui-même (il se déduit de la liste des fichiers) au lieu de le vérifier comme jig.
- [ ] 21. Les parts : cohérence entre `@parent` et `@children`.
- [ ] 22. `global.css` : à décider. Dans jig, une seule règle : il ne style aucun composant.
- [ ] 23. Lancer kachi sur `../jig/example/design` et comparer avec jig : tests d'intégration.

## Phase 6 : les autres commandes

- [ ] 24. `kachi types` : générer le texte des types.
- [ ] 25. `kachi fmt`.
- [ ] 26. `kachi gen`.
- [ ] 27. `kachi add layout`.

## Phase 7 : plus tard

- Vérifications avancées : `@property`, rôles ARIA, contrôle des `@example` (HTML), valeurs
  littérales, focus.
- Intégrations : le mapper tsc peut être le binaire Rust lui-même ; Vite, Next, ESLint et le
  runtime JSX resteront en JS.
