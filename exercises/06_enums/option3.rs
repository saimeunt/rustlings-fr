// Beaucoup de fonctions de la bibliothèque standard renvoient une `Option`. Ici,
// `mots.first()` renvoie `Option<&&str>` : le premier mot, s'il y en a un.
// Quand un seul cas vous intéresse, `if let Some(x) = … { … }` est plus court qu'un `match`.
// Corrigez `ajouter_le_premier`, qui ne doit rien faire quand la liste est vide.

fn ajouter_le_premier(mots: &[&str], phrase: &mut String) {
    // TODO : `premier` est une `Option`, pas un mot.
    let premier = mots.first();
    phrase.push_str(premier);
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let mut phrase = String::from("Mot : ");
    ajouter_le_premier(&["crabe", "rouille"], &mut phrase);
    println!("{phrase}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avec_des_mots() {
        let mut phrase = String::from("Mot : ");
        ajouter_le_premier(&["crabe", "rouille"], &mut phrase);
        assert_eq!(phrase, "Mot : crabe");
    }

    #[test]
    fn sans_mot() {
        let mut phrase = String::from("Mot : ");
        ajouter_le_premier(&[], &mut phrase);
        assert_eq!(phrase, "Mot : ");
    }
}
