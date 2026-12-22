// Le type d'erreur est souvent une énumération : une variante par raison d'échouer.
// L'appelant peut alors réagir différemment à chacune, avec un `match`.
// Écrivez `verifier_age` : un âge négatif ou supérieur à 150 est refusé.

#[derive(Debug, PartialEq)]
enum ErreurAge {
    Negatif,
    TropGrand,
}

fn verifier_age(age: i32) -> Result<u32, ErreurAge> {
    // TODO. Pour convertir un `i32` positif en `u32` : `age as u32`.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!(
        "{:?} {:?} {:?}",
        verifier_age(30),
        verifier_age(-1),
        verifier_age(200)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn des_ages_valides() {
        assert_eq!(verifier_age(0), Ok(0));
        assert_eq!(verifier_age(150), Ok(150));
    }

    #[test]
    fn des_ages_refuses() {
        assert_eq!(verifier_age(-1), Err(ErreurAge::Negatif));
        assert_eq!(verifier_age(151), Err(ErreurAge::TropGrand));
    }
}
