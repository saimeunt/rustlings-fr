// Une `String` n'a qu'un seul propriétaire. Après `let copie = nom;`, la valeur a changé
// de propriétaire : `nom` n'est plus utilisable.
// Corrigez la fonction pour que les deux variables aient chacune leur propre texte.

fn saluer() -> String {
    let nom = String::from("Ferris");
    // TODO : `copie` doit être une vraie copie, pas le nouveau propriétaire.
    let copie = nom;
    format!("{nom} et {copie}")
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", saluer());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_deux_noms_sont_affiches() {
        assert_eq!(saluer(), "Ferris et Ferris");
    }
}
