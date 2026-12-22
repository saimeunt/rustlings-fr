// Une variante peut aussi avoir des champs nommés, comme une structure, ou ne rien
// transporter du tout.
// Écrivez `executer`, qui renvoie la nouvelle position d'un robot sur une ligne :
// `Avancer` ajoute ses pas, `Reculer` les retire, `Retour` ramène à la position 0.

enum Commande {
    Avancer { pas: i32 },
    Reculer { pas: i32 },
    Retour,
}

fn executer(position: i32, commande: &Commande) -> i32 {
    // TODO
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let position = executer(0, &Commande::Avancer { pas: 5 });
    let position = executer(position, &Commande::Reculer { pas: 2 });
    println!("{position} {}", executer(position, &Commande::Retour));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avancer_et_reculer() {
        assert_eq!(executer(10, &Commande::Avancer { pas: 5 }), 15);
        assert_eq!(executer(10, &Commande::Reculer { pas: 12 }), -2);
    }

    #[test]
    fn retour_au_depart() {
        assert_eq!(executer(10, &Commande::Retour), 0);
    }
}
