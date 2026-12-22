// Dans une signature de fonction, le type de chaque paramètre est obligatoire,
// ainsi que le type de retour s'il y en a un (après `->`).
// Complétez la signature : les dimensions sont des `u32`.

// TODO : complétez la signature.
fn aire_du_rectangle(largeur, hauteur) {
    largeur * hauteur
}

fn main() {
    // Vous pouvez essayer votre fonction ici.
    println!("{:?}", aire_du_rectangle(3, 4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aire_de_3_par_4() {
        assert_eq!(aire_du_rectangle(3, 4), 12);
    }
}
