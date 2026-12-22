// Une `HashMap<K, V>` associe des clés à des valeurs, comme un dictionnaire.
// `insert(cle, valeur)` ajoute une association, ou remplace la valeur d'une clé déjà présente.
// Écrivez `panier` : 3 pommes, 2 poires et 12 œufs (clés « pommes », « poires », « œufs »).

use std::collections::HashMap;

fn panier() -> HashMap<String, u32> {
    // TODO
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", panier().get("pommes"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_contenu_du_panier() {
        let panier = panier();
        assert_eq!(panier.len(), 3);
        assert_eq!(panier.get("pommes"), Some(&3));
        assert_eq!(panier.get("poires"), Some(&2));
        assert_eq!(panier.get("œufs"), Some(&12));
        assert_eq!(panier.get("kiwis"), None);
    }
}
