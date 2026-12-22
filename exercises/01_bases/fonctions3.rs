// À vous d'écrire le corps d'une fonction.
// `todo!()` compile toujours, mais arrête le programme s'il est exécuté : remplacez-le.

fn est_pair(n: i32) -> bool {
    // TODO : renvoyez `true` si `n` est pair.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre fonction ici.
    println!("{:?}", est_pair(4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_pairs() {
        assert!(est_pair(0));
        assert!(est_pair(4));
        assert!(est_pair(-2));
    }

    #[test]
    fn les_impairs() {
        assert!(!est_pair(1));
        assert!(!est_pair(-7));
    }
}
