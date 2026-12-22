// Une seule référence `&mut` à la fois. Mais un emprunt se termine à sa dernière
// utilisation, pas à la fin du bloc.
// Corrigez la fonction en changeant seulement l'ordre des lignes. Résultat attendu : "abcd".

fn completer() -> String {
    let mut texte = String::from("ab");
    // TODO : `a` et `b` ne peuvent pas être en service en même temps.
    let a = &mut texte;
    let b = &mut texte;
    a.push('c');
    b.push('d');
    texte
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", completer());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_deux_lettres_sont_ajoutees() {
        assert_eq!(completer(), "abcd");
    }
}
