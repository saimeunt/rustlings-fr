// L'opérateur `?`, placé après un `Result`, donne la valeur du `Ok`, ou bien quitte la
// fonction en renvoyant le `Err` à l'appelant. Il remplace un `match` par un seul caractère.
// Corrigez `aire` avec deux `?`.

use std::num::ParseIntError;

fn aire(largeur: &str, hauteur: &str) -> Result<u32, ParseIntError> {
    // TODO : `l` et `h` sont des `Result`, pas des nombres.
    let l = largeur.parse::<u32>();
    let h = hauteur.parse::<u32>();
    Ok(l * h)
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?} {:?}", aire("6", "7"), aire("six", "7"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deux_nombres() {
        assert_eq!(aire("6", "7"), Ok(42));
    }

    #[test]
    fn une_saisie_invalide() {
        assert!(aire("six", "7").is_err());
        assert!(aire("6", "").is_err());
    }
}
