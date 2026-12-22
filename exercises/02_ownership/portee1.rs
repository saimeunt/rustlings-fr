// Une valeur est libérée quand son propriétaire sort de sa portée, c'est-à-dire
// à l'accolade fermante du bloc où il est déclaré.
// Corrigez la fonction pour qu'elle renvoie le texte.

fn message() -> String {
    {
        // TODO : cette variable disparaît à la fin du bloc.
        let mut texte = String::from("toujours");
    }
    texte.push_str(" là");
    texte
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", message());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_texte_est_renvoye() {
        assert_eq!(message(), "toujours là");
    }
}
