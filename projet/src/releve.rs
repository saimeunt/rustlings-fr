// Étape 2. Du texte aux données : chaque ligne `nom;note` devient un `Releve`.

use crate::erreur::Erreur;

#[derive(Debug, Clone, PartialEq)]
pub struct Releve {
    pub nom: String,
    pub note: f64,
}

/// Analyse une ligne de la forme `nom;note`. `numero` est le numéro de la ligne dans le
/// fichier : il sert seulement à construire les erreurs.
///
/// - Sans point-virgule, ou avec un nom vide : `Erreur::LigneInvalide`.
/// - Si la note n'est pas un nombre, ou n'est pas comprise entre 0 et 20 :
///   `Erreur::NoteInvalide`, avec le texte de la note tel qu'il a été lu.
/// - Les espaces autour du nom et de la note sont ignorés.
///
/// Méthodes utiles : `ligne.split_once(';')`, qui renvoie une `Option<(&str, &str)>` ;
/// `texte.trim()` ; `texte.parse::<f64>()`.
pub fn analyser_ligne(ligne: &str, numero: usize) -> Result<Releve, Erreur> {
    // TODO
    todo!()
}

/// Analyse tout le contenu d'un fichier. Les lignes vides et celles qui commencent par `#`
/// sont ignorées. La première ligne invalide arrête l'analyse : son erreur est renvoyée.
/// Les lignes sont numérotées à partir de 1, lignes ignorées comprises.
///
/// Méthodes utiles : `texte.lines()`, `.enumerate()`, `ligne.starts_with('#')`.
pub fn analyser(texte: &str) -> Result<Vec<Releve>, Erreur> {
    // TODO : une boucle, et `?` pour propager l'erreur de `analyser_ligne`.
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn releve(nom: &str, note: f64) -> Releve {
        Releve {
            nom: nom.to_string(),
            note,
        }
    }

    #[test]
    fn releve_une_ligne_valide() {
        assert_eq!(analyser_ligne("Ana;15", 1), Ok(releve("Ana", 15.0)));
        assert_eq!(analyser_ligne("  Bob ; 8.5 ", 1), Ok(releve("Bob", 8.5)));
    }

    #[test]
    fn releve_une_ligne_sans_point_virgule() {
        assert_eq!(
            analyser_ligne("Ana 15", 4),
            Err(Erreur::LigneInvalide { numero: 4 })
        );
    }

    #[test]
    fn releve_un_nom_vide() {
        assert_eq!(
            analyser_ligne(" ;15", 2),
            Err(Erreur::LigneInvalide { numero: 2 })
        );
    }

    #[test]
    fn releve_une_note_qui_n_est_pas_un_nombre() {
        let attendu = Err(Erreur::NoteInvalide {
            numero: 5,
            texte: String::from("quinze"),
        });
        assert_eq!(analyser_ligne("Ana; quinze", 5), attendu);
    }

    #[test]
    fn releve_une_note_hors_limites() {
        let trop = Err(Erreur::NoteInvalide {
            numero: 1,
            texte: String::from("21"),
        });
        let negative = Err(Erreur::NoteInvalide {
            numero: 1,
            texte: String::from("-1"),
        });
        assert_eq!(analyser_ligne("Ana;21", 1), trop);
        assert_eq!(analyser_ligne("Ana;-1", 1), negative);
        assert_eq!(analyser_ligne("Ana;20", 1), Ok(releve("Ana", 20.0)));
        assert_eq!(analyser_ligne("Ana;0", 1), Ok(releve("Ana", 0.0)));
    }

    #[test]
    fn releve_nan_n_est_pas_une_note() {
        // `"NaN".parse::<f64>()` réussit : c'est le test de l'intervalle qui doit le refuser.
        let attendu = Err(Erreur::NoteInvalide {
            numero: 1,
            texte: String::from("NaN"),
        });
        assert_eq!(analyser_ligne("Ana;NaN", 1), attendu);
    }

    #[test]
    fn releve_un_fichier_entier() {
        let texte = "# notes du mois\nAna;15\n\nBob;8.5\n";
        assert_eq!(
            analyser(texte),
            Ok(vec![releve("Ana", 15.0), releve("Bob", 8.5)])
        );
    }

    #[test]
    fn releve_un_fichier_vide() {
        assert_eq!(analyser(""), Ok(vec![]));
        assert_eq!(analyser("# rien\n\n"), Ok(vec![]));
    }

    #[test]
    fn releve_la_premiere_erreur_arrete_tout() {
        let texte = "# notes\nAna;15\nBob\nChloé;trente\n";
        assert_eq!(analyser(texte), Err(Erreur::LigneInvalide { numero: 3 }));
    }
}
