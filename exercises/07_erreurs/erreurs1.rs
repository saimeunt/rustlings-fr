// Rust n'a pas d'exceptions. Une fonction qui peut échouer le dit dans son type de retour :
// `Result<T, E>` vaut `Ok(valeur)` en cas de succès, `Err(erreur)` sinon.
// Corrigez `diviser` pour qu'elle renvoie bien un `Result`.

fn diviser(a: i32, b: i32) -> Result<i32, String> {
    // TODO : envelopper les deux valeurs renvoyées.
    if b == 0 {
        return String::from("division par zéro");
    }
    a / b
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?} {:?}", diviser(12, 4), diviser(12, 0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_succes() {
        assert_eq!(diviser(12, 4), Ok(3));
    }

    #[test]
    fn un_echec() {
        assert_eq!(diviser(12, 0), Err(String::from("division par zéro")));
    }
}
