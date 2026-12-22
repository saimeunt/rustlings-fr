// Par défaut, une variable Rust ne peut pas être modifiée après sa déclaration.
// Corrigez la fonction : un seul mot à ajouter.

fn total_des_points() -> u32 {
    // TODO : cette variable doit pouvoir changer.
    let total = 0;
    total += 10;
    total += 5;
    total
}

fn main() {
    // Vous pouvez essayer votre fonction ici.
    println!("{:?}", total_des_points());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_total_vaut_15() {
        assert_eq!(total_des_points(), 15);
    }
}
