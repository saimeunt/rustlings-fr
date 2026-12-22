// Bonus. Une structure, une `HashMap`, une `Option` et un `Result` ensemble.
// Complétez les trois méthodes :
// - `ajouter` augmente la quantité d'un article, en le créant au besoin ;
// - `quantite` renvoie la quantité en stock, 0 pour un article inconnu ;
// - `retirer` diminue la quantité et renvoie ce qu'il reste. Elle échoue, sans rien modifier,
//   si l'article est inconnu ou s'il n'y en a pas assez.

use std::collections::HashMap;

#[derive(Debug, PartialEq)]
enum ErreurStock {
    ArticleInconnu,
    StockInsuffisant,
}

struct Inventaire {
    articles: HashMap<String, u32>,
}

impl Inventaire {
    fn new() -> Self {
        Self {
            articles: HashMap::new(),
        }
    }

    fn ajouter(&mut self, article: &str, quantite: u32) {
        // TODO
        todo!()
    }

    fn quantite(&self, article: &str) -> u32 {
        // TODO
        todo!()
    }

    fn retirer(&mut self, article: &str, quantite: u32) -> Result<u32, ErreurStock> {
        // TODO : `self.articles.get_mut(article)` renvoie une `Option<&mut u32>`.
        todo!()
    }
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let mut inventaire = Inventaire::new();
    inventaire.ajouter("vis", 100);
    println!(
        "{:?} {:?} {}",
        inventaire.retirer("vis", 30),
        inventaire.retirer("clous", 1),
        inventaire.quantite("vis")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ajouter_et_consulter() {
        let mut inventaire = Inventaire::new();
        inventaire.ajouter("vis", 100);
        inventaire.ajouter("vis", 50);
        assert_eq!(inventaire.quantite("vis"), 150);
        assert_eq!(inventaire.quantite("clous"), 0);
    }

    #[test]
    fn retirer() {
        let mut inventaire = Inventaire::new();
        inventaire.ajouter("vis", 100);
        assert_eq!(inventaire.retirer("vis", 30), Ok(70));
        assert_eq!(inventaire.retirer("vis", 70), Ok(0));
        assert_eq!(inventaire.quantite("vis"), 0);
    }

    #[test]
    fn retirer_echoue_sans_rien_modifier() {
        let mut inventaire = Inventaire::new();
        inventaire.ajouter("vis", 10);
        assert_eq!(
            inventaire.retirer("clous", 1),
            Err(ErreurStock::ArticleInconnu)
        );
        assert_eq!(
            inventaire.retirer("vis", 11),
            Err(ErreurStock::StockInsuffisant)
        );
        assert_eq!(inventaire.quantite("vis"), 10);
    }
}
