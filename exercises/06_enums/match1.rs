// Les motifs d'un `match` ne se limitent pas aux variantes : une valeur (`0`), plusieurs
// valeurs (`1 | 2`), un intervalle (`3..=9`), et `_` pour « tout le reste ».
// Écrivez `tarif`, le prix d'une entrée selon l'âge :
// gratuit jusqu'à 3 ans inclus, 5 de 4 à 17 ans et à partir de 65 ans, 9 pour les autres.

fn tarif(age: u32) -> u32 {
    // TODO : un `match` sur `age`.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{} {} {}", tarif(2), tarif(12), tarif(30));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_petits() {
        assert_eq!(tarif(0), 0);
        assert_eq!(tarif(3), 0);
    }

    #[test]
    fn le_tarif_reduit() {
        assert_eq!(tarif(4), 5);
        assert_eq!(tarif(17), 5);
        assert_eq!(tarif(65), 5);
        assert_eq!(tarif(90), 5);
    }

    #[test]
    fn le_plein_tarif() {
        assert_eq!(tarif(18), 9);
        assert_eq!(tarif(64), 9);
    }
}
