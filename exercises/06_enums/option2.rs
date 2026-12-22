// Pour utiliser le contenu d'une `Option`, il faut dire quoi faire dans les deux cas :
// impossible d'oublier le cas `None`.
// Écrivez `saluer` : « Bonjour, Ana ! » si le prénom est connu, « Bonjour ! » sinon.

fn saluer(prenom: Option<&str>) -> String {
    // TODO : un `match` sur `prenom`.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{} {}", saluer(Some("Ana")), saluer(None));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avec_un_prenom() {
        assert_eq!(saluer(Some("Ana")), "Bonjour, Ana !");
    }

    #[test]
    fn sans_prenom() {
        assert_eq!(saluer(None), "Bonjour !");
    }
}
