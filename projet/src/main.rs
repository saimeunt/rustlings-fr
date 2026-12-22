// Le point d'entrée du programme. Il ne contient aucune logique : il lit les arguments et le
// fichier, confie le travail à la bibliothèque (`src/lib.rs`), puis affiche le résultat.
// Ce fichier est complet : rien à modifier ici.

use std::env;
use std::fs;
use std::process;

fn main() {
    let arguments: Vec<String> = env::args().collect();
    if arguments.len() != 3 {
        eprintln!("usage : carnet <fichier> <moyenne|meilleur|detail>");
        process::exit(2);
    }

    let texte = match fs::read_to_string(&arguments[1]) {
        Ok(texte) => texte,
        Err(erreur) => {
            eprintln!("impossible de lire {} : {erreur}", arguments[1]);
            process::exit(1);
        }
    };

    match carnet::lancer(&texte, &arguments[2]) {
        Ok(reponse) => println!("{reponse}"),
        Err(erreur) => {
            eprintln!("erreur : {erreur}");
            process::exit(1);
        }
    }
}
