// Bonus. Des structures, une `Option` et des itérateurs.
// Écrivez les trois fonctions sans boucle `for` :
// - `admis` renvoie les noms des élèves dont la note est d'au moins 10, dans l'ordre ;
// - `moyenne` renvoie la moyenne des notes, ou `None` s'il n'y a aucun élève ;
// - `major` renvoie le nom de l'élève à la meilleure note.

struct Eleve {
    nom: String,
    note: u32,
}

fn admis(classe: &[Eleve]) -> Vec<&str> {
    // TODO
    todo!()
}

fn moyenne(classe: &[Eleve]) -> Option<f64> {
    // TODO : `x as f64` convertit un entier en flottant.
    todo!()
}

fn major(classe: &[Eleve]) -> Option<&str> {
    // TODO : `.max_by_key(|eleve| eleve.note)` renvoie l'élève à la plus grande note.
    todo!()
}

fn classe() -> Vec<Eleve> {
    vec![
        Eleve {
            nom: String::from("Ana"),
            note: 14,
        },
        Eleve {
            nom: String::from("Bob"),
            note: 6,
        },
        Eleve {
            nom: String::from("Chloé"),
            note: 16,
        },
    ]
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let classe = classe();
    println!(
        "{:?} {:?} {:?}",
        admis(&classe),
        moyenne(&classe),
        major(&classe)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_classe() {
        let classe = classe();
        assert_eq!(admis(&classe), vec!["Ana", "Chloé"]);
        assert_eq!(moyenne(&classe), Some(12.0));
        assert_eq!(major(&classe), Some("Chloé"));
    }

    #[test]
    fn une_classe_vide() {
        assert!(admis(&[]).is_empty());
        assert_eq!(moyenne(&[]), None);
        assert_eq!(major(&[]), None);
    }
}
