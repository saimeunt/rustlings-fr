// Bonus. Une énumération, un `match` et une `Option` ensemble.
// Écrivez `calculer`, qui applique l'opération aux deux nombres. Une division par zéro
// donne `None`.

enum Operation {
    Addition,
    Soustraction,
    Multiplication,
    Division,
}

fn calculer(operation: &Operation, a: i32, b: i32) -> Option<i32> {
    // TODO
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!(
        "{:?} {:?}",
        calculer(&Operation::Addition, 7, 3),
        calculer(&Operation::Soustraction, 7, 3)
    );
    println!(
        "{:?} {:?}",
        calculer(&Operation::Multiplication, 7, 3),
        calculer(&Operation::Division, 7, 0)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_operations_simples() {
        assert_eq!(calculer(&Operation::Addition, 7, 3), Some(10));
        assert_eq!(calculer(&Operation::Soustraction, 7, 3), Some(4));
        assert_eq!(calculer(&Operation::Multiplication, 7, 3), Some(21));
    }

    #[test]
    fn la_division() {
        assert_eq!(calculer(&Operation::Division, 7, 3), Some(2));
        assert_eq!(calculer(&Operation::Division, 7, 0), None);
    }
}
