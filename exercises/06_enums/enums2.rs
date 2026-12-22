// `match` compare une valeur à une suite de motifs et exécute la première branche qui
// convient. Le compilateur vérifie que tous les cas sont traités.
// Complétez le `match` : le feu orange dure 3 secondes.

enum Feu {
    Rouge,
    Orange,
    Vert,
}

fn duree_en_secondes(feu: &Feu) -> u32 {
    // TODO : il manque un cas.
    match feu {
        Feu::Rouge => 30,
        Feu::Vert => 25,
    }
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!(
        "{}",
        duree_en_secondes(&Feu::Rouge)
            + duree_en_secondes(&Feu::Orange)
            + duree_en_secondes(&Feu::Vert)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_trois_durees() {
        assert_eq!(duree_en_secondes(&Feu::Rouge), 30);
        assert_eq!(duree_en_secondes(&Feu::Orange), 3);
        assert_eq!(duree_en_secondes(&Feu::Vert), 25);
    }
}
