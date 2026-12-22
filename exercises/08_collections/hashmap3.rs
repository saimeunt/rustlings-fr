// Compter des occurrences : pour chaque élément, ajouter 1 à son compteur, en le créant à 0
// s'il n'existe pas encore. `entry(cle).or_insert(0)` renvoie une référence `&mut` vers la
// valeur, après l'avoir insérée au besoin.
// Écrivez `compter_les_lettres`.

use std::collections::HashMap;

fn compter_les_lettres(mot: &str) -> HashMap<char, u32> {
    // TODO : parcourez `mot.chars()`.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", compter_les_lettres("rouille").get(&'l'));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_mot() {
        let compteurs = compter_les_lettres("rouille");
        assert_eq!(compteurs.len(), 6);
        assert_eq!(compteurs.get(&'l'), Some(&2));
        assert_eq!(compteurs.get(&'r'), Some(&1));
        assert_eq!(compteurs.get(&'z'), None);
    }

    #[test]
    fn un_mot_vide() {
        assert!(compter_les_lettres("").is_empty());
    }
}
