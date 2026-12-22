// Une structure toute neuve ne sait ni s'afficher, ni se comparer, ni se copier.
// L'attribut `#[derive(...)]`, placé juste au-dessus, demande au compilateur d'écrire ce code :
// `Debug` pour l'affichage `{:?}`, `PartialEq` pour `==`, `Clone` pour `.clone()`.
// Ajoutez ce qu'il faut pour que le programme compile.

// TODO : un attribut `#[derive(...)]`.
struct Couleur {
    rouge: u8,
    vert: u8,
    bleu: u8,
}

fn assombrir(couleur: &Couleur) -> Couleur {
    let mut sombre = couleur.clone();
    sombre.rouge /= 2;
    sombre.vert /= 2;
    sombre.bleu /= 2;
    sombre
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let orange = Couleur {
        rouge: 250,
        vert: 120,
        bleu: 0,
    };
    println!("{:?}", assombrir(&orange));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_copie_est_plus_sombre() {
        let orange = Couleur {
            rouge: 250,
            vert: 120,
            bleu: 0,
        };
        let attendu = Couleur {
            rouge: 125,
            vert: 60,
            bleu: 0,
        };
        assert_eq!(assombrir(&orange), attendu);
        assert_eq!(orange.rouge, 250);
    }
}
