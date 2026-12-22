// `Rc::strong_count(&rc)` donne le nombre de propriétaires actuels de la valeur.
// Lisez le programme, puis remplacez chaque `???` par le nombre attendu.

use std::rc::Rc;

fn observer() -> (usize, usize, usize) {
    let a = Rc::new(String::from("partagé"));
    let premier = Rc::strong_count(&a);

    let b = Rc::clone(&a);
    let deuxieme;
    {
        let c = Rc::clone(&b);
        deuxieme = Rc::strong_count(&c);
    }

    drop(b);
    let troisieme = Rc::strong_count(&a);
    (premier, deuxieme, troisieme)
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", observer());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_trois_releves() {
        // TODO : remplacez chaque `???`.
        assert_eq!(observer(), (???, ???, ???));
    }
}
