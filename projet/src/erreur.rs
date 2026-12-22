// Étape 1. Les erreurs du programme : une énumération, une variante par raison d'échouer.

use std::fmt;

#[derive(Debug, PartialEq)]
pub enum Erreur {
    /// La ligne n'a pas la forme `nom;note`.
    LigneInvalide { numero: usize },
    /// La note n'est pas un nombre compris entre 0 et 20.
    NoteInvalide { numero: usize, texte: String },
    /// La commande demandée n'existe pas.
    CommandeInconnue(String),
    /// Il n'y a aucune note à traiter.
    AucuneNote,
}

/// Le message montré à l'utilisateur. Implémenter `Display` permet d'écrire `{erreur}` dans
/// `println!`, ce que fait `main`.
impl fmt::Display for Erreur {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO : un `match` sur `self`, avec un `write!(f, "…")` par variante.
        // Les messages attendus, au caractère près, sont dans les tests ci-dessous.
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erreur_ligne_invalide() {
        let erreur = Erreur::LigneInvalide { numero: 3 };
        assert_eq!(erreur.to_string(), "ligne 3 : format attendu, nom;note");
    }

    #[test]
    fn erreur_note_invalide() {
        let erreur = Erreur::NoteInvalide {
            numero: 7,
            texte: String::from("vingt"),
        };
        assert_eq!(
            erreur.to_string(),
            "ligne 7 : vingt n'est pas une note entre 0 et 20"
        );
    }

    #[test]
    fn erreur_commande_inconnue() {
        let erreur = Erreur::CommandeInconnue(String::from("tri"));
        assert_eq!(erreur.to_string(), "commande inconnue : tri");
    }

    #[test]
    fn erreur_aucune_note() {
        assert_eq!(Erreur::AucuneNote.to_string(), "aucune note à traiter");
    }
}
