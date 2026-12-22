// Une méthode qui modifie la valeur prend `&mut self` : c'est un emprunt en écriture.
// Corrigez les deux méthodes qui en ont besoin, et seulement celles-là.

struct Compte {
    solde: i64,
}

impl Compte {
    // TODO : certaines de ces méthodes modifient le compte.
    fn solde(&self) -> i64 {
        self.solde
    }

    fn deposer(&self, montant: i64) {
        self.solde += montant;
    }

    fn vider(&self) -> i64 {
        let ancien = self.solde;
        self.solde = 0;
        ancien
    }
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let mut compte = Compte { solde: 10 };
    compte.deposer(5);
    println!("{} {}", compte.solde(), compte.vider());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deposer_puis_vider() {
        let mut compte = Compte { solde: 10 };
        compte.deposer(5);
        compte.deposer(20);
        assert_eq!(compte.solde(), 35);
        assert_eq!(compte.vider(), 35);
        assert_eq!(compte.solde(), 0);
    }

    #[test]
    fn lire_n_exige_pas_mut() {
        let compte = Compte { solde: 3 };
        assert_eq!(compte.solde(), 3);
    }
}
