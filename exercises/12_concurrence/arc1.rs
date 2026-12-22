// Pour partager une même valeur entre plusieurs threads, il faut plusieurs propriétaires :
// c'est le rôle de `Rc`. Mais son compteur n'est pas protégé contre les accès simultanés,
// et le compilateur refuse de l'envoyer dans un thread. `Arc` est sa version atomique, avec
// la même interface.
// Corrigez le programme, sans copier le vecteur.

use std::rc::Rc;
use std::thread;

fn somme_et_maximum(valeurs: Vec<u32>) -> (u32, Option<u32>) {
    // TODO : `Rc` ne peut pas changer de thread.
    let valeurs = Rc::new(valeurs);

    let pour_la_somme = Rc::clone(&valeurs);
    let additionneur = thread::spawn(move || pour_la_somme.iter().sum());

    let pour_le_maximum = Rc::clone(&valeurs);
    let chercheur = thread::spawn(move || pour_le_maximum.iter().copied().max());

    (additionneur.join().unwrap(), chercheur.join().unwrap())
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", somme_et_maximum(vec![3, 9, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn des_valeurs() {
        assert_eq!(somme_et_maximum(vec![3, 9, 4]), (16, Some(9)));
    }

    #[test]
    fn aucune_valeur() {
        assert_eq!(somme_et_maximum(vec![]), (0, None));
    }
}
