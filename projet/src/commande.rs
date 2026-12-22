// Étape 4. Les commandes que l'utilisateur peut demander, et le texte de leur réponse.

use crate::erreur::Erreur;
use crate::releve::Releve;
use crate::stats;

#[derive(Debug, PartialEq)]
pub enum Commande {
    Moyenne,
    Meilleur,
    Detail,
}

/// Reconnaît une commande à son nom : « moyenne », « meilleur » ou « detail ».
/// Tout autre nom donne `Erreur::CommandeInconnue`, avec le nom reçu.
pub fn lire(nom: &str) -> Result<Commande, Erreur> {
    // TODO : un `match` sur `nom`.
    todo!()
}

/// Exécute une commande sur des relevés et renvoie le texte à afficher.
/// Sans aucun relevé, toutes les commandes échouent avec `Erreur::AucuneNote`.
///
/// - `Moyenne` : « Moyenne : 13.00 », avec deux décimales (`{:.2}` dans `format!`).
/// - `Meilleur` : « Meilleure note : Chloé (18) », la note étant affichée avec `{}`.
/// - `Detail` : une ligne « nom : moyenne » par personne, avec deux décimales, dans l'ordre
///   de `stats::moyennes_par_nom`. Les lignes sont séparées par `\n`, sans `\n` final :
///   `lignes.join("\n")` assemble un `Vec<String>`.
pub fn executer(commande: &Commande, releves: &[Releve]) -> Result<String, Erreur> {
    // TODO : les fonctions du module `stats` font les calculs.
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn releves() -> Vec<Releve> {
        let notes = [
            ("Bob", 8.5),
            ("Ana", 15.0),
            ("Chloé", 18.0),
            ("Ana", 12.0),
            ("Bob", 11.5),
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
    fn commande_lire_les_trois_noms() {
        assert_eq!(lire("moyenne"), Ok(Commande::Moyenne));
        assert_eq!(lire("meilleur"), Ok(Commande::Meilleur));
        assert_eq!(lire("detail"), Ok(Commande::Detail));
    }

    #[test]
    fn commande_lire_un_nom_inconnu() {
        assert_eq!(
            lire("Moyenne"),
            Err(Erreur::CommandeInconnue(String::from("Moyenne")))
        );
        assert_eq!(lire(""), Err(Erreur::CommandeInconnue(String::new())));
    }

    #[test]
    fn commande_moyenne() {
        assert_eq!(
            executer(&Commande::Moyenne, &releves()),
            Ok(String::from("Moyenne : 13.00"))
        );
    }

    #[test]
    fn commande_meilleur() {
        let attendu = Ok(String::from("Meilleure note : Chloé (18)"));
        assert_eq!(executer(&Commande::Meilleur, &releves()), attendu);
    }

    #[test]
    fn commande_detail() {
        let attendu = Ok(String::from("Ana : 13.50\nBob : 10.00\nChloé : 18.00"));
        assert_eq!(executer(&Commande::Detail, &releves()), attendu);
    }

    #[test]
    fn commande_sans_aucune_note() {
        assert_eq!(executer(&Commande::Moyenne, &[]), Err(Erreur::AucuneNote));
        assert_eq!(executer(&Commande::Meilleur, &[]), Err(Erreur::AucuneNote));
        assert_eq!(executer(&Commande::Detail, &[]), Err(Erreur::AucuneNote));
    }
}
