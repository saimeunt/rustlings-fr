// Une méthode est une fonction rangée dans un bloc `impl`, dont le premier paramètre est
// `self`. Avec `&self`, elle emprunte la valeur en lecture, et on l'appelle avec un point :
// `salle.surface()`.
// Écrivez la méthode `surface`.

struct Salle {
    longueur: u32,
    largeur: u32,
}

impl Salle {
    // TODO : une méthode `surface`, qui renvoie longueur × largeur.
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let salle = Salle {
        longueur: 6,
        largeur: 4,
    };
    println!("{}", salle.surface());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_surface() {
        let salle = Salle {
            longueur: 6,
            largeur: 4,
        };
        assert_eq!(salle.surface(), 24);
    }
}
