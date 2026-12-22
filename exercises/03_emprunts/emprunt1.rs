// Une référence `&` permet à une fonction de lire une valeur sans en devenir propriétaire.
// Modifiez `longueur` pour qu'elle emprunte le texte, puis adaptez l'appel. Pas de `clone` !

// TODO : cette fonction n'a besoin que de lire le texte.
fn longueur(texte: String) -> usize {
    texte.len()
}

fn resume() -> String {
    let titre = String::from("Rust");
    let n = longueur(titre);
    format!("{titre} : {n} lettres")
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", resume());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_resume_contient_le_titre() {
        assert_eq!(resume(), "Rust : 4 lettres");
    }

    #[test]
    fn longueur_emprunte_son_argument() {
        let mot = String::from("abc");
        assert_eq!(longueur(&mot), 3);
        assert_eq!(mot, "abc");
    }
}
