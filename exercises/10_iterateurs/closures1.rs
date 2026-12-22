// Une closure est une fonction sans nom, écrite sur place : ses paramètres vont entre deux
// barres verticales, `|x| x + 1`. On peut la ranger dans une variable et l'appeler comme une
// fonction.
// Écrivez les deux closures.

fn calculer(n: i32) -> (i32, bool) {
    // TODO : `carre` élève au carré, `est_pair` teste la parité.
    let carre = todo!();
    let est_pair = todo!();
    (carre(n), est_pair(n))
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", calculer(4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_nombre_pair() {
        assert_eq!(calculer(4), (16, true));
    }

    #[test]
    fn un_nombre_impair() {
        assert_eq!(calculer(-3), (9, false));
    }
}
