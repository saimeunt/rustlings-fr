// Bonus. La suite de Fibonacci : F(0) = 0, F(1) = 1, puis chaque terme est la somme
// des deux précédents : 0, 1, 1, 2, 3, 5, 8, 13…
// Écrivez la fonction avec une boucle, sans récursivité.

fn fibonacci(n: u32) -> u64 {
    // TODO : renvoyez F(n).
    todo!()
}

fn main() {
    // Vous pouvez essayer votre fonction ici.
    println!("{:?}", fibonacci(7));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_premiers_termes() {
        assert_eq!(fibonacci(0), 0);
        assert_eq!(fibonacci(1), 1);
        assert_eq!(fibonacci(2), 1);
        assert_eq!(fibonacci(7), 13);
    }

    #[test]
    fn un_grand_terme() {
        assert_eq!(fibonacci(90), 2_880_067_194_370_816_120);
    }
}
