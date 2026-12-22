// Une énumération est un type dont les valeurs possibles sont listées une à une : ses
// variantes. On les désigne par `Type::Variante`.
// Déclarez les trois variantes dont le programme a besoin.

#[derive(Debug, PartialEq)]
enum Feu {
    // TODO
}

fn premier_feu() -> Feu {
    Feu::Rouge
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?} {:?} {:?}", premier_feu(), Feu::Orange, Feu::Vert);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_trois_variantes_existent() {
        assert_eq!(premier_feu(), Feu::Rouge);
        assert_ne!(Feu::Orange, Feu::Vert);
    }
}
