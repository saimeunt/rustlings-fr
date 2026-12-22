// Contrairement à une fonction, une closure peut utiliser les variables qui l'entourent :
// elle les capture. Et une fonction peut recevoir une closure en paramètre, avec le type
// `impl Fn(i32) -> i32`.
// Complétez `remise` : elle applique deux fois de suite la réduction à un prix.

fn appliquer_deux_fois(valeur: i32, operation: impl Fn(i32) -> i32) -> i32 {
    operation(operation(valeur))
}

fn remise(prix: i32, reduction: i32) -> i32 {
    // TODO : passez une closure qui retire `reduction`.
    appliquer_deux_fois(prix, todo!())
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{}", remise(100, 15));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deux_reductions() {
        assert_eq!(remise(100, 15), 70);
        assert_eq!(remise(50, 0), 50);
    }

    #[test]
    fn avec_une_autre_closure() {
        assert_eq!(appliquer_deux_fois(3, |x| x * x), 81);
    }
}
