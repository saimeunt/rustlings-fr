// `?` renvoie l'erreur à l'appelant : il ne peut donc servir que dans une fonction dont le
// type de retour sait transporter une erreur.
// Corrigez la signature de `total`, et sa dernière ligne.

use std::num::ParseIntError;

// TODO : cette fonction peut échouer, son type de retour doit le dire.
fn total(prix: &str, quantite: &str) -> u32 {
    let p = prix.parse::<u32>()?;
    let q = quantite.parse::<u32>()?;
    p * q
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?} {:?}", total("12", "3"), total("12", "trois"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_commande_valide() {
        assert_eq!(total("12", "3"), Ok(36));
    }

    #[test]
    fn une_quantite_invalide() {
        let resultat: Result<u32, ParseIntError> = total("12", "trois");
        assert!(resultat.is_err());
    }
}
