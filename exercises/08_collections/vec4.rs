// Une fonction qui prend une slice `&[T]` accepte une référence vers un `Vec<T>` : `&v`.
// Elle peut construire et renvoyer un nouveau vecteur, dont l'appelant devient propriétaire.
// Écrivez `garder_les_positifs`.

fn garder_les_positifs(valeurs: &[i32]) -> Vec<i32> {
    // TODO : les valeurs strictement positives, dans le même ordre.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let valeurs = vec![3, -1, 0, 8, -5];
    println!("{:?}", garder_les_positifs(&valeurs));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_melange() {
        let valeurs = vec![3, -1, 0, 8, -5];
        assert_eq!(garder_les_positifs(&valeurs), vec![3, 8]);
        assert_eq!(valeurs.len(), 5);
    }

    #[test]
    fn rien_a_garder() {
        assert_eq!(garder_les_positifs(&[-2, 0]), vec![]);
    }
}
