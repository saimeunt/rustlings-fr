// Une fonction peut rendre ce qu'elle a reçu : la valeur de retour change de propriétaire
// dans l'autre sens, vers l'appelant.
// Corrigez `titre` sans modifier la fonction `majuscules`.

fn majuscules(texte: String) -> String {
    texte.to_uppercase()
}

fn titre() -> String {
    let texte = String::from("rust");
    // TODO : `majuscules` rend une valeur, mais personne ne la récupère.
    majuscules(texte);
    format!("{texte} !")
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", titre());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_titre_est_en_majuscules() {
        assert_eq!(titre(), "RUST !");
    }
}
