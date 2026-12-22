// `Arc` partage, mais en lecture seule. Pour que plusieurs threads modifient la même valeur,
// on l'enferme dans un `Mutex` : `lock()` attend son tour et renvoie un accès exclusif, rendu
// automatiquement à la fin de l'instruction ou du bloc.
// Complétez `compter` : chaque thread ajoute 1 au compteur, `par_thread` fois.

use std::sync::{Arc, Mutex};
use std::thread;

fn compter(threads: u32, par_thread: u32) -> u32 {
    let compteur = Arc::new(Mutex::new(0));

    let mut ouvriers = Vec::new();
    for _ in 0..threads {
        let compteur = Arc::clone(&compteur);
        ouvriers.push(thread::spawn(move || {
            for _ in 0..par_thread {
                // TODO : verrouillez le compteur et ajoutez-lui 1.
            }
        }));
    }
    for ouvrier in ouvriers {
        ouvrier.join().unwrap();
    }

    // TODO : renvoyez la valeur du compteur.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{}", compter(8, 1000));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn huit_threads() {
        assert_eq!(compter(8, 1000), 8000);
    }

    #[test]
    fn aucun_thread() {
        assert_eq!(compter(0, 1000), 0);
    }
}
