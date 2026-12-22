// Une liste chaînée : chaque maillon possède sa valeur et, dans une `Box`, la suite de la
// liste. Les fonctions qui la parcourent sont naturellement récursives.
// Écrivez `longueur` et `contient`.

enum Liste {
    Vide,
    Maillon(i32, Box<Liste>),
}

fn longueur(liste: &Liste) -> u32 {
    // TODO : un `match`, et un appel récursif sur la suite.
    todo!()
}

fn contient(liste: &Liste, cible: i32) -> bool {
    // TODO
    todo!()
}

fn exemple() -> Liste {
    let fin = Liste::Maillon(9, Box::new(Liste::Vide));
    let milieu = Liste::Maillon(5, Box::new(fin));
    Liste::Maillon(2, Box::new(milieu))
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let liste = exemple();
    println!("{} {}", longueur(&liste), contient(&liste, 9));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_liste_de_trois() {
        let liste = exemple();
        assert_eq!(longueur(&liste), 3);
        assert!(contient(&liste, 5));
        assert!(contient(&liste, 9));
        assert!(!contient(&liste, 4));
    }

    #[test]
    fn une_liste_vide() {
        assert_eq!(longueur(&Liste::Vide), 0);
        assert!(!contient(&Liste::Vide, 0));
    }
}
