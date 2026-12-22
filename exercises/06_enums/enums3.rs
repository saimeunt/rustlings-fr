// Chaque variante peut transporter ses propres données. Le `match` les récupère en leur
// donnant un nom dans le motif : `Forme::Carre(cote) => …`.
// Écrivez `aire`.

enum Forme {
    Carre(u32),
    Rectangle(u32, u32),
}

fn aire(forme: &Forme) -> u32 {
    // TODO : un `match` avec une branche par variante.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!(
        "{} {}",
        aire(&Forme::Carre(4)),
        aire(&Forme::Rectangle(3, 5))
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_carre() {
        assert_eq!(aire(&Forme::Carre(4)), 16);
    }

    #[test]
    fn un_rectangle() {
        assert_eq!(aire(&Forme::Rectangle(3, 5)), 15);
    }
}
