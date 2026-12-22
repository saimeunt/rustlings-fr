// Plutôt que de partager de la mémoire, des threads peuvent s'envoyer des messages par un
// canal : `mpsc::channel()` renvoie un émetteur et un récepteur. L'émetteur se clone, un
// exemplaire par thread ; le récepteur se parcourt comme un itérateur, qui se termine quand
// tous les émetteurs ont disparu.
// Complétez `collecter` : chaque thread envoie la longueur de son mot.

use std::sync::mpsc;
use std::thread;

fn collecter(mots: Vec<String>) -> usize {
    let (emetteur, recepteur) = mpsc::channel();

    for mot in mots {
        let emetteur = emetteur.clone();
        thread::spawn(move || {
            // TODO : envoyez `mot.len()` dans le canal.
        });
    }
    // L'exemplaire d'origine doit disparaître, sinon le récepteur attendrait sans fin.
    drop(emetteur);

    // TODO : additionnez tout ce que le récepteur reçoit.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!(
        "{}",
        collecter(vec![String::from("le"), String::from("crabe")])
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trois_mots() {
        let mots = vec![
            String::from("le"),
            String::from("crabe"),
            String::from("rouille"),
        ];
        assert_eq!(collecter(mots), 14);
    }

    #[test]
    fn aucun_mot() {
        assert_eq!(collecter(Vec::new()), 0);
    }
}
