// Bonus. Additionner un grand tableau avec deux threads : chacun reçoit une moitié des
// valeurs, puis on additionne les deux résultats.
// `valeurs.split_at(milieu)` renvoie les deux moitiés d'une slice, et `.to_vec()` copie une
// slice dans un nouveau vecteur, qu'un thread peut posséder.

use std::thread;

fn somme_parallele(valeurs: &[u64]) -> u64 {
    // TODO
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let valeurs: Vec<u64> = (1..=1000).collect();
    println!("{}", somme_parallele(&valeurs));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mille_valeurs() {
        let valeurs: Vec<u64> = (1..=1000).collect();
        assert_eq!(somme_parallele(&valeurs), 500_500);
    }

    #[test]
    fn peu_de_valeurs() {
        assert_eq!(somme_parallele(&[7]), 7);
        assert_eq!(somme_parallele(&[]), 0);
    }
}
