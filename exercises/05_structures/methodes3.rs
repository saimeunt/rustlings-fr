// Une fonction d'un bloc `impl` qui n'a pas de paramètre `self` est une fonction associée :
// on l'appelle avec `::`, comme `String::from`. On s'en sert pour les constructeurs, appelés
// `new` par convention. Dans un bloc `impl`, `Self` désigne le type lui-même.
// Écrivez `Joueur::new`, qui crée un joueur avec un score de 0.

struct Joueur {
    nom: String,
    score: u32,
}

impl Joueur {
    // TODO : `fn new(nom: &str) -> Self`
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let joueur = Joueur::new("Ferris");
    println!("{} : {}", joueur.nom, joueur.score);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_nouveau_joueur_part_de_zero() {
        let joueur = Joueur::new("Ferris");
        assert_eq!(joueur.nom, "Ferris");
        assert_eq!(joueur.score, 0);
    }
}
