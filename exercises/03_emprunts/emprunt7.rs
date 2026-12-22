// Choisir entre `String`, `&String` et `&mut String` : la fonction a-t-elle besoin de lire,
// de modifier, ou de garder la valeur ?
// Remplacez chaque `???` par le bon type. Les corps des fonctions sont corrects.

// TODO : lire suffit.
fn nombre_de_lettres(mot: ???) -> usize {
    mot.len()
}

// TODO : la fonction modifie le mot de l'appelant.
fn mettre_au_pluriel(mot: ???) {
    mot.push('s');
}

// TODO : la fonction garde le mot, pour le ranger dans un tuple.
fn etiqueter(mot: ???) -> (String, usize) {
    let longueur = mot.len();
    (mot, longueur)
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", etiqueter(String::from("crabe")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_trois_fonctions_ensemble() {
        let mut mot = String::from("crabe");
        assert_eq!(nombre_de_lettres(&mot), 5);
        mettre_au_pluriel(&mut mot);
        assert_eq!(mot, "crabes");
        assert_eq!(etiqueter(mot), (String::from("crabes"), 6));
    }
}
