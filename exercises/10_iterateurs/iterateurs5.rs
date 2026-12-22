// Le texte aussi se parcourt avec des itérateurs : `.chars()` donne les caractères,
// `.split_whitespace()` les mots.
// Écrivez les deux fonctions, sans boucle.

fn nombre_de_voyelles(texte: &str) -> usize {
    // TODO : `"aeiouy".contains(c)` dit si le caractère `c` est une voyelle.
    todo!()
}

fn longueur_du_plus_long_mot(texte: &str) -> usize {
    // TODO : la longueur du mot le plus long, 0 s'il n'y a aucun mot.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!(
        "{} {}",
        nombre_de_voyelles("le crabe"),
        longueur_du_plus_long_mot("le crabe aime la rouille")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_voyelles() {
        assert_eq!(nombre_de_voyelles("le crabe"), 3);
        assert_eq!(nombre_de_voyelles("rythme"), 2);
        assert_eq!(nombre_de_voyelles(""), 0);
    }

    #[test]
    fn le_plus_long_mot() {
        assert_eq!(longueur_du_plus_long_mot("le crabe aime la rouille"), 7);
        assert_eq!(longueur_du_plus_long_mot("   "), 0);
    }
}
