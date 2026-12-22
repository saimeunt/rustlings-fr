// Une valeur déplacée dans une boucle n'est plus là au tour suivant.
// Corrigez `total` sans modifier la fonction `compter` : le résultat attendu est 9.

fn compter(mot: String) -> usize {
    mot.len()
}

fn total() -> usize {
    let mot = String::from("abc");
    let mut total = 0;
    for _ in 0..3 {
        // TODO : au deuxième tour, `mot` a déjà été donné.
        total += compter(mot);
    }
    total
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", total());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trois_fois_trois_lettres() {
        assert_eq!(total(), 9);
    }
}
