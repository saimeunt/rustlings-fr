# Projet : `carnet`, un outil en ligne de commande

Un vrai petit programme, dans un vrai projet Cargo, qui réutilise ce que les exercices ont fait pratiquer : structures, énumérations, `Option` et `Result`, collections, traits, itérateurs, modules et tests.

`carnet` lit un fichier de notes, un relevé `nom;note` par ligne, et répond à une commande :

```console
$ cargo run -- notes.txt moyenne
Moyenne : 13.00
$ cargo run -- notes.txt meilleur
Meilleure note : Chloé (18)
$ cargo run -- notes.txt detail
Ana : 13.50
Bob : 10.00
Chloé : 18.00
```

Une ligne mal formée, une note hors de l'intervalle 0 à 20 ou une commande inconnue donnent un message d'erreur clair, jamais un `panic`.

## Comment travailler

Ce dossier est un projet Cargo indépendant des exercices Rustlings : ouvrez un terminal **dans `projet/`**.

- `cargo test` compile le projet et lance tous les tests. Au départ, ils échouent tous : chaque fonction à écrire contient `todo!()`. Le compilateur signale aussi des variables et des imports inutilisés : ces avertissements disparaissent à mesure que vous écrivez les fonctions.
- `cargo test erreur::` ne lance que les tests du module `erreur` : pratique pour avancer étape par étape (`releve::`, `stats::`, `commande::` pour les suivantes).
- `cargo run -- notes.txt moyenne` lance le programme ; ce qui suit `--` est passé au programme, pas à Cargo.
- `cargo clippy` signale les maladresses, `cargo fmt` met le code en forme.

Le projet est terminé quand `cargo test` affiche `test result: ok` pour toutes les séries de tests, sans qu'aucun test ait été modifié.

## Les étapes

Le code est réparti en modules, un fichier par module dans `src/`. Suivez l'ordre : chaque étape s'appuie sur les précédentes.

| Étape | Fichier | À écrire | Notions |
|---|---|---|---|
| 1 | `src/erreur.rs` | L'affichage de chaque erreur | énumération, `match`, trait `Display` |
| 2 | `src/releve.rs` | `analyser_ligne`, puis `analyser` | `Result`, opérateur `?`, chaînes, `Vec` |
| 3 | `src/stats.rs` | `moyenne`, `meilleur`, `moyennes_par_nom` | `Option`, itérateurs, `HashMap`, références |
| 4 | `src/commande.rs` | `lire`, puis `executer` | énumération, `match`, `format!` |
| 5 | `src/lib.rs` | `lancer`, qui enchaîne le tout | propagation des erreurs avec `?` |

`src/main.rs` est déjà écrit : il lit les arguments et le fichier, appelle `lancer` et affiche le résultat ou l'erreur. Lisez-le, c'est un bon exemple de ce qu'on laisse dans `main`.

Dans chaque fichier, un commentaire `// TODO` précède ce qu'il faut écrire, et les tests, en bas du fichier, disent exactement ce qui est attendu.

## Pour aller plus loin

- Une commande `mediane`.
- Une commande `admis`, qui liste les noms dont la moyenne est d'au moins 10.
- Lire plusieurs fichiers, un thread par fichier, et réunir les relevés.
