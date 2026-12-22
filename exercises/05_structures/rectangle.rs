// Bonus. Écrivez tout le bloc `impl` de `Rectangle` :
// - `new(largeur, hauteur)` crée un rectangle ;
// - `perimetre` renvoie son périmètre ;
// - `est_carre` dit si ses deux côtés sont égaux ;
// - `peut_contenir` dit si un autre rectangle tient à l'intérieur, sans le tourner
//   (il doit être strictement plus petit dans les deux dimensions).

struct Rectangle {
    largeur: u32,
    hauteur: u32,
}

impl Rectangle {
    // TODO
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let grand = Rectangle::new(8, 6);
    let petit = Rectangle::new(5, 5);
    println!(
        "{} {} {}",
        grand.perimetre(),
        petit.est_carre(),
        grand.peut_contenir(&petit)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_perimetre() {
        assert_eq!(Rectangle::new(3, 5).perimetre(), 16);
    }

    #[test]
    fn carre_ou_non() {
        assert!(Rectangle::new(4, 4).est_carre());
        assert!(!Rectangle::new(4, 5).est_carre());
    }

    #[test]
    fn contenir() {
        let grand = Rectangle::new(8, 6);
        let petit = Rectangle::new(5, 2);
        let haut = Rectangle::new(2, 7);
        assert!(grand.peut_contenir(&petit));
        assert!(!grand.peut_contenir(&haut));
        assert!(!petit.peut_contenir(&grand));
        assert!(!grand.peut_contenir(&grand));
    }
}
