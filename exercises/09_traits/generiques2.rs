// Dans une fonction générique, on ne peut faire d'une valeur de type `T` que ce que tous
// les types savent faire, c'est-à-dire presque rien. Pour comparer deux `T`, il faut exiger
// que `T` implémente le trait de la comparaison : c'est une borne, `T: PartialOrd`.
// Ajoutez la borne qui manque.

// TODO : tous les types ne se comparent pas avec `<`.
fn minimum<T>(a: T, b: T) -> T {
    if a < b { a } else { b }
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!(
        "{} {} {}",
        minimum(7, 3),
        minimum(1.5, 2.5),
        minimum('b', 'a')
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn des_entiers() {
        assert_eq!(minimum(7, 3), 3);
    }

    #[test]
    fn des_flottants() {
        assert_eq!(minimum(1.5, 2.5), 1.5);
    }

    #[test]
    fn des_caracteres() {
        assert_eq!(minimum('b', 'a'), 'a');
    }
}
