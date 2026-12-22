// Rust n'a pas de `null`. Une valeur qui peut manquer a le type `Option<T>` : elle vaut
// `Some(valeur)` ou `None`.
// Corrigez `diviser` : elle renvoie `None` quand le diviseur est nul.

fn diviser(a: i32, b: i32) -> Option<i32> {
    // TODO : traiter le cas `b == 0`, et renvoyer une `Option`.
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
    fn une_division_possible() {
        assert_eq!(diviser(12, 4), Some(3));
    }

    #[test]
    fn une_division_par_zero() {
        assert_eq!(diviser(12, 0), None);
    }
}
