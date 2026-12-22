// Une fonction qui se contente de lire du texte devrait prendre une `&str` : elle accepte
// alors aussi bien un littéral qu'une référence vers une `String`.
// Modifiez la signature pour que les deux tests compilent.

// TODO : avec `&String`, on ne peut pas passer un littéral.
fn crier(texte: &String) -> String {
    texte.to_uppercase()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", crier("bonjour"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avec_un_litteral() {
        assert_eq!(crier("bonjour"), "BONJOUR");
    }

    #[test]
    fn avec_une_string() {
        let texte = String::from("au revoir");
        assert_eq!(crier(&texte), "AU REVOIR");
    }
}
