// En Rust, `if` est une expression : il a une valeur, celle de la branche choisie.
// Écrivez la fonction sans utiliser `return`.

fn plus_grand(a: i32, b: i32) -> i32 {
    // TODO : renvoyez le plus grand des deux nombres.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre fonction ici.
    println!("{:?}", plus_grand(9, 4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_premier_est_plus_grand() {
        assert_eq!(plus_grand(9, 4), 9);
    }

    #[test]
    fn le_second_est_plus_grand() {
        assert_eq!(plus_grand(-3, 2), 2);
    }

    #[test]
    fn egalite() {
        assert_eq!(plus_grand(5, 5), 5);
    }
}
