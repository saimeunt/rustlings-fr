// Étape 3. Les calculs. Aucune de ces fonctions ne peut échouer : quand il n'y a rien à
// calculer, elles renvoient `None` ou une collection vide.

use std::collections::HashMap;

use crate::releve::Releve;

/// La moyenne de toutes les notes, ou `None` s'il n'y en a aucune.
pub fn moyenne(releves: &[Releve]) -> Option<f64> {
    // TODO. `releves.len() as f64` convertit le nombre de relevés en flottant.
    todo!()
}

/// Le relevé qui porte la meilleure note, ou `None` s'il n'y en a aucun.
/// En cas d'égalité, le premier du fichier l'emporte.
pub fn meilleur(releves: &[Releve]) -> Option<&Releve> {
    // TODO : la fonction renvoie une référence vers un élément de la slice, pas une copie.
    todo!()
}

/// La moyenne de chaque personne, sous la forme de couples (nom, moyenne) triés par nom.
///
/// Une piste : une `HashMap` qui associe à chaque nom la somme de ses notes et leur nombre,
/// puis un `Vec` construit à partir d'elle. Pour trier un vecteur de couples selon leur
/// premier élément : `resultat.sort_by(|a, b| a.0.cmp(&b.0));`
pub fn moyennes_par_nom(releves: &[Releve]) -> Vec<(String, f64)> {
    // TODO
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn releves() -> Vec<Releve> {
        let notes = [
            ("Bob", 8.0),
            ("Ana", 15.0),
            ("Chloé", 18.0),
            ("Ana", 12.0),
            ("Bob", 18.0),
        ];
        notes
            .iter()
            .map(|(nom, note)| Releve {
                nom: nom.to_string(),
                note: *note,
            })
            .collect()
    }

    #[test]
    fn stats_moyenne() {
        assert_eq!(moyenne(&releves()), Some(14.2));
        assert_eq!(moyenne(&releves()[..2]), Some(11.5));
    }

    #[test]
    fn stats_moyenne_sans_note() {
        assert_eq!(moyenne(&[]), None);
    }

    #[test]
    fn stats_meilleur() {
        let releves = releves();
        let gagnant = meilleur(&releves);
        assert_eq!(gagnant, Some(&releves[2]));
    }

    #[test]
    fn stats_meilleur_sans_note() {
        assert_eq!(meilleur(&[]), None);
    }

    #[test]
    fn stats_moyennes_par_nom() {
        let attendu = vec![
            (String::from("Ana"), 13.5),
            (String::from("Bob"), 13.0),
            (String::from("Chloé"), 18.0),
        ];
        assert_eq!(moyennes_par_nom(&releves()), attendu);
    }

    #[test]
    fn stats_moyennes_par_nom_sans_note() {
        assert!(moyennes_par_nom(&[]).is_empty());
    }
}
