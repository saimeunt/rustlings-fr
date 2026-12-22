// Un itérateur produit des valeurs une à une. `.iter()` en crée un sur une collection,
// `.map(closure)` transforme chaque valeur, et `.collect()` range le résultat dans une
// nouvelle collection.
// Écrivez `en_majuscules` sans boucle `for`.

fn en_majuscules(mots: &[&str]) -> Vec<String> {
    // TODO : `mot.to_uppercase()` convertit un mot.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", en_majuscules(&["crabe", "rouille"]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deux_mots() {
        assert_eq!(
            en_majuscules(&["crabe", "rouille"]),
            vec!["CRABE", "ROUILLE"]
        );
    }

    #[test]
    fn aucun_mot() {
        assert!(en_majuscules(&[]).is_empty());
    }
}
