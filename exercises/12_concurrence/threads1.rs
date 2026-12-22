// `thread::spawn` lance une closure dans un nouveau thread et renvoie aussitôt une poignée,
// de type `JoinHandle`. Sa méthode `join()` attend la fin du thread et renvoie, dans un
// `Result`, la valeur calculée par la closure.
// Corrigez `calculer` pour qu'elle renvoie le résultat du thread.

use std::thread;

fn calculer() -> u64 {
    let ouvrier = thread::spawn(|| {
        let mut produit: u64 = 1;
        for i in 1..=10 {
            produit *= i;
        }
        produit
    });
    // TODO : `ouvrier` est une poignée, pas un nombre.
    ouvrier
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{}", calculer());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factorielle_de_dix() {
        assert_eq!(calculer(), 3_628_800);
    }
}
