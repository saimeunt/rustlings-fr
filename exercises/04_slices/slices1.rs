// Un tableau `[i32; 3]` n'accepte que trois éléments. Une slice `&[i32]` est une vue
// sur une suite d'éléments, quelle que soit sa longueur.
// Modifiez la signature pour que la fonction accepte n'importe quelle longueur.

// TODO : cette fonction ne devrait pas imposer la taille.
fn somme(valeurs: [i32; 3]) -> i32 {
    let mut total = 0;
    for valeur in valeurs {
        total += valeur;
    }
    total
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", somme(&[1, 2, 3]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn somme_de_trois_valeurs() {
        assert_eq!(somme(&[1, 2, 3]), 6);
    }

    #[test]
    fn somme_de_cinq_valeurs() {
        let notes = [10, 20, 30, 40, 50];
        assert_eq!(somme(&notes), 150);
    }

    #[test]
    fn somme_d_une_partie() {
        let notes = [10, 20, 30, 40, 50];
        assert_eq!(somme(&notes[..2]), 30);
    }
}
