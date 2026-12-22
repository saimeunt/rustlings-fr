// Les méthodes s'enchaînent : chacune prend un itérateur et en rend un autre. Rien n'est
// calculé avant la méthode finale, qui consomme la chaîne.
// Écrivez `somme_des_carres_impairs` : la somme des carrés des nombres impairs.

fn somme_des_carres_impairs(valeurs: &[i32]) -> i32 {
    // TODO : filter, puis map, puis sum.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{}", somme_des_carres_impairs(&[1, 2, 3, 4, 5]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_melange() {
        assert_eq!(somme_des_carres_impairs(&[1, 2, 3, 4, 5]), 35);
    }

    #[test]
    fn des_negatifs() {
        assert_eq!(somme_des_carres_impairs(&[-3, -2]), 9);
    }

    #[test]
    fn rien() {
        assert_eq!(somme_des_carres_impairs(&[]), 0);
    }
}
