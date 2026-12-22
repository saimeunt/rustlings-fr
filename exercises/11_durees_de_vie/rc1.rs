// Une valeur n'a qu'un propriétaire. Quand plusieurs parties du programme doivent vraiment
// se la partager, `Rc<T>` compte les propriétaires : `Rc::clone(&rc)` en ajoute un, sans
// copier la valeur, qui est libérée quand le dernier disparaît.
// Corrigez `inscrire` : les deux lecteurs empruntent le même livre.

use std::rc::Rc;

struct Livre {
    titre: String,
}

struct Lecteur {
    nom: String,
    livre: Rc<Livre>,
}

fn inscrire(livre: Rc<Livre>) -> (Lecteur, Lecteur) {
    let ana = Lecteur {
        nom: String::from("Ana"),
        // TODO : `livre` est déplacé ici, il manque ensuite pour Bob.
        livre: livre,
    };
    let bob = Lecteur {
        nom: String::from("Bob"),
        livre: livre,
    };
    (ana, bob)
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let livre = Rc::new(Livre {
        titre: String::from("Dune"),
    });
    let (ana, bob) = inscrire(livre);
    println!("{} et {} lisent {}", ana.nom, bob.nom, ana.livre.titre);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_livre_deux_lecteurs() {
        let livre = Rc::new(Livre {
            titre: String::from("Dune"),
        });
        let (ana, bob) = inscrire(livre);
        assert_eq!(ana.nom, "Ana");
        assert_eq!(bob.nom, "Bob");
        assert_eq!(ana.livre.titre, "Dune");
        assert_eq!(Rc::strong_count(&bob.livre), 2);
        assert!(Rc::ptr_eq(&ana.livre, &bob.livre));
    }
}
