// La suite de Syracuse : si n est pair, on le divise par 2 ; sinon, on le remplace par 3n + 1.
// On s'arrête quand on atteint 1. Exemple : 6, 3, 10, 5, 16, 8, 4, 2, 1 : 8 étapes.
// Écrivez la fonction avec une boucle `while`.

fn etapes_de_syracuse(depart: u64) -> u32 {
    // TODO : comptez les étapes nécessaires pour arriver à 1.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre fonction ici.
    println!("{:?}", etapes_de_syracuse(6));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depuis_1_aucune_etape() {
        assert_eq!(etapes_de_syracuse(1), 0);
    }

    #[test]
    fn depuis_6() {
        assert_eq!(etapes_de_syracuse(6), 8);
    }

    #[test]
    fn depuis_27() {
        assert_eq!(etapes_de_syracuse(27), 111);
    }
}
