// Un tuple regroupe quelques valeurs, éventuellement de types différents : pratique
// pour renvoyer deux résultats à la fois.
// Renvoyez le plus petit et le plus grand élément du tableau, dans cet ordre.

fn min_et_max(valeurs: [i32; 4]) -> (i32, i32) {
    // TODO : un seul parcours du tableau suffit.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre fonction ici.
    println!("{:?}", min_et_max([3, -5, 12, 0]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valeurs_melangees() {
        assert_eq!(min_et_max([3, -5, 12, 0]), (-5, 12));
    }

    #[test]
    fn valeurs_identiques() {
        assert_eq!(min_et_max([7, 7, 7, 7]), (7, 7));
    }

    #[test]
    fn on_peut_decomposer_le_resultat() {
        let (min, max) = min_et_max([4, 9, 1, 6]);
        assert_eq!(min, 1);
        assert_eq!(max, 9);
    }
}
