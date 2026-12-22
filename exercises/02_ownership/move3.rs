// Passer une valeur à une fonction la déplace aussi : la fonction en devient propriétaire,
// et la libère quand elle se termine.
// Corrigez `resume` sans modifier la fonction `longueur`.

fn longueur(texte: String) -> usize {
    texte.len()
}

fn resume() -> String {
    let titre = String::from("Rust");
    // TODO : après cet appel, `titre` n'est plus utilisable.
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
    fn longueur_prend_une_string() {
        assert_eq!(longueur(String::from("abc")), 3);
    }
}
