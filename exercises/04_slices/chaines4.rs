// Renvoyez le premier mot d'un texte : tout ce qui précède la première espace,
// ou le texte entier s'il n'y a pas d'espace. Aucune copie : le résultat est une slice du texte.
// `texte.char_indices()` donne, pour chaque caractère, sa position en octets et le caractère.

fn premier_mot(texte: &str) -> &str {
    // TODO
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", premier_mot("bonjour tout le monde"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plusieurs_mots() {
        assert_eq!(premier_mot("bonjour tout le monde"), "bonjour");
    }

    #[test]
    fn un_seul_mot() {
        assert_eq!(premier_mot("rust"), "rust");
    }

    #[test]
    fn mot_accentue() {
        assert_eq!(premier_mot("été comme hiver"), "été");
    }
}
