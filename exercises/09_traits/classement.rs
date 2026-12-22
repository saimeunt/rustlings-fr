// Bonus. Un trait, une borne et une fonction générique ensemble.
// Écrivez `meilleur`, qui renvoie une référence vers l'élément au plus grand score, ou `None`
// si la slice est vide. En cas d'égalité, le premier rencontré l'emporte.

trait Note {
    fn score(&self) -> u32;
}

struct Film {
    etoiles: u32,
}

struct Joueur {
    victoires: u32,
    defaites: u32,
}

impl Note for Film {
    fn score(&self) -> u32 {
        self.etoiles * 20
    }
}

impl Note for Joueur {
    fn score(&self) -> u32 {
        self.victoires * 3 + self.defaites
    }
}

fn meilleur<T: Note>(elements: &[T]) -> Option<&T> {
    // TODO
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let films = [Film { etoiles: 3 }, Film { etoiles: 5 }];
    let joueurs = [Joueur {
        victoires: 2,
        defaites: 3,
    }];
    println!(
        "{} {}",
        meilleur(&films).is_some(),
        meilleur(&joueurs).is_some()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn des_films() {
        let films = [
            Film { etoiles: 3 },
            Film { etoiles: 5 },
            Film { etoiles: 4 },
        ];
        let gagnant = meilleur(&films);
        assert!(gagnant.is_some());
        assert_eq!(gagnant.unwrap().etoiles, 5);
    }

    #[test]
    fn des_joueurs_a_egalite() {
        let joueurs = [
            Joueur {
                victoires: 2,
                defaites: 3,
            },
            Joueur {
                victoires: 3,
                defaites: 0,
            },
        ];
        let gagnant = meilleur(&joueurs);
        assert!(gagnant.is_some());
        assert_eq!(gagnant.unwrap().victoires, 2);
    }

    #[test]
    fn personne() {
        let aucun: [Film; 0] = [];
        assert!(meilleur(&aucun).is_none());
    }
}
