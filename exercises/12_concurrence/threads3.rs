// Pour lancer plusieurs threads, on range leurs poignées dans un vecteur, puis on les attend
// l'une après l'autre : les résultats arrivent alors dans l'ordre de lancement.
// Écrivez `carres` : un thread par entier de 1 à `n`, qui calcule son carré.

use std::thread;

fn carres(n: u64) -> Vec<u64> {
    let mut ouvriers = Vec::new();
    for i in 1..=n {
        // TODO : lancez un thread qui calcule `i * i`, et rangez sa poignée.
    }

    let mut resultats = Vec::new();
    for ouvrier in ouvriers {
        // TODO : attendez le thread, et rangez son résultat.
    }
    resultats
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", carres(5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cinq_carres() {
        assert_eq!(carres(5), vec![1, 4, 9, 16, 25]);
    }

    #[test]
    fn aucun() {
        assert!(carres(0).is_empty());
    }
}
