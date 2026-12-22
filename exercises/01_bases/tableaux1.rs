// Un tableau a une taille fixe, qui fait partie de son type : `[u32; 5]` contient cinq `u32`.
// `for note in notes` parcourt ses éléments.

fn meilleure_note(notes: [u32; 5]) -> u32 {
    // TODO : renvoyez la plus grande note du tableau.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre fonction ici.
    println!("{:?}", meilleure_note([12, 8, 17, 10, 15]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_meilleure_est_au_milieu() {
        assert_eq!(meilleure_note([12, 8, 17, 10, 15]), 17);
    }

    #[test]
    fn la_meilleure_est_la_premiere() {
        assert_eq!(meilleure_note([19, 8, 17, 10, 15]), 19);
    }

    #[test]
    fn toutes_les_notes_sont_egales() {
        assert_eq!(meilleure_note([10, 10, 10, 10, 10]), 10);
    }
}
