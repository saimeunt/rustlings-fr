// La bibliothèque : un module par fichier. `pub mod erreur;` dit au compilateur de lire
// `src/erreur.rs` et d'en faire le module `erreur`.

pub mod commande;
pub mod erreur;
pub mod releve;
pub mod stats;

use erreur::Erreur;

/// Étape 5. Répond à la commande `nom` à partir du contenu d'un fichier de notes.
///
/// Trois opérations à enchaîner, dans cet ordre : lire la commande (`commande::lire`),
/// analyser le texte (`releve::analyser`), exécuter la commande (`commande::executer`).
/// Chacune peut échouer : la première erreur rencontrée est renvoyée telle quelle.
pub fn lancer(texte: &str, nom: &str) -> Result<String, Erreur> {
    // TODO : trois lignes, deux `?`.
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTES: &str = "# essai\nAna;15\nBob;8.5\n\nAna;12\n";

    #[test]
    fn lancer_repond_a_une_commande() {
        assert_eq!(
            lancer(NOTES, "meilleur"),
            Ok(String::from("Meilleure note : Ana (15)"))
        );
    }

    #[test]
    fn lancer_refuse_une_commande_inconnue_avant_de_lire_les_notes() {
        let attendu = Err(Erreur::CommandeInconnue(String::from("tri")));
        assert_eq!(lancer("n'importe quoi", "tri"), attendu);
    }

    #[test]
    fn lancer_signale_une_ligne_invalide() {
        assert_eq!(
            lancer("Ana;15\nBob\n", "moyenne"),
            Err(Erreur::LigneInvalide { numero: 2 })
        );
    }
}
