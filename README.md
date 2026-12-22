# rustlings-fr

Des exercices en français pour apprendre [Rust](https://www.rust-lang.org/fr), à faire avec l'outil [Rustlings](https://rustlings.rust-lang.org).

Chaque exercice est un petit fichier qui ne compile pas ou dont les tests échouent. À vous de le corriger : quand il compile et que ses tests passent, il est résolu.

## Ce que c'est, et ce que ce n'est pas

- **C'est** une série d'exercices originaux, écrits en français pour accompagner un cours d'initiation à Rust destiné à des personnes qui savent déjà programmer dans un autre langage (C, C++, Java, Python…).
- **Ce n'est pas** une traduction des exercices officiels de Rustlings. Les exercices, leur ordre et leur nombre sont différents ; pour les exercices officiels, en anglais, voyez [rust-lang/rustlings](https://github.com/rust-lang/rustlings).
- **Ce n'est pas** un projet officiel de Rust ni de Rustlings. Seul le format est commun : ces exercices sont des *community exercises*, que l'outil Rustlings sait lancer.
- L'outil lui-même n'est pas traduit : ses messages, comme ceux du compilateur, sont en anglais. Les énoncés et les indices sont en français.

## Installation

1. Installez les prérequis de votre système : Rust a besoin d'un éditeur de liens C, et il faut Git pour récupérer les exercices.

   | Système | À faire |
   |---|---|
   | Windows | Installez [Git for Windows](https://git-scm.com/download/win). L'installateur de l'étape 2 proposera les « Build Tools for Visual Studio » : acceptez (le téléchargement fait plusieurs Go). |
   | macOS | `xcode-select --install` |
   | Linux (Debian, Ubuntu) | `sudo apt install build-essential git` |

2. Installez Rust avec [rustup](https://rustup.rs), ou mettez-le à jour : `rustup update stable`. Rouvrez ensuite votre terminal.
3. Installez Rustlings : `cargo install rustlings --locked` (quelques minutes de compilation).
4. Récupérez ce dépôt : `git clone https://github.com/saimeunt/rustlings-fr.git`, puis `cd rustlings-fr`.

Pour vérifier, ces trois commandes doivent afficher un numéro de version :

```
cargo --version
rustlings --version
git --version
```

Le premier exercice, `intro1`, confirme que tout fonctionne. Plus tard, `git pull` récupère les exercices ajoutés ou corrigés.

## Utilisation

Dans le dossier du dépôt, lancez :

```
rustlings
```

Rustlings affiche l'exercice en cours et le relance à chaque enregistrement du fichier. Ouvrez le dossier dans votre éditeur (avec [rust-analyzer](https://rust-analyzer.github.io), c'est plus confortable), lisez l'énoncé en commentaire, corrigez, enregistrez.

| Touche | Effet |
|---|---|
| `n` | passer à l'exercice suivant, une fois celui-ci résolu |
| `h` | afficher un indice |
| `l` | lister les exercices et en choisir un |
| `q` | quitter |

Un conseil : avant de demander un indice, lisez le message du compilateur jusqu'au bout. Il indique presque toujours la ligne fautive, et souvent la correction.

## Les exercices

| Dossier | Thème |
|---|---|
| `00_intro` | Vérifier son installation |
| `01_bases` | Variables, types, fonctions, conditions, boucles, tableaux et tuples |
| `02_ownership` | Possession, déplacement (*move*), `clone`, portée |
| `03_emprunts` | Références `&` et `&mut`, règles du *borrow checker* |
| `04_slices` | Slices, `String` et `&str`, bilan sur la possession et les emprunts |
| `05_structures` | Structures, méthodes (`&self`, `&mut self`, `self`), fonctions associées, `derive` |
| `06_enums` | Énumérations, `match`, `Option`, `if let`, motifs |
| `07_erreurs` | `Result`, opérateur `?`, erreurs sur mesure, `unwrap` et ses alternatives |
| `08_collections` | `Vec`, `HashMap`, modules et visibilité, écrire des tests |
| `09_traits` | Traits, implémentations par défaut, fonctions et structures génériques, bornes |
| `10_iterateurs` | *Closures*, itérateurs : `map`, `filter`, `collect`, `sum`, `find` |
| `11_durees_de_vie` | Durées de vie dans les signatures, `Box`, `Rc` |
| `12_concurrence` | Threads, `move`, `Arc`, `Mutex`, canaux |

## Le projet

Le dossier [`projet/`](projet/) contient un projet Cargo à part, à faire après les exercices : `carnet`, un petit outil en ligne de commande qui lit un fichier de notes et en tire des statistiques. Il se travaille avec `cargo test`, sans Rustlings ; son `README.md` décrit les étapes.

Pour récupérer les nouvelles séries : `git pull`, puis relancez `rustlings`. Votre progression est conservée.

## Licence

[MIT](LICENSE), la même licence que Rustlings : vous pouvez utiliser, modifier et redistribuer ces exercices, y compris dans vos propres cours, à condition de conserver la mention de copyright et la licence.
