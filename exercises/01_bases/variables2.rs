// Rust ne convertit jamais un type numérique en un autre sans qu'on le demande.
// Corrigez la fonction pour qu'elle renvoie bien la moyenne, avec ses décimales.

fn moyenne(somme: i32, nombre: i32) -> f64 {
    // TODO : la division de deux entiers donne un entier, pas un f64.
    somme / nombre
}

fn main() {
    // Vous pouvez essayer votre fonction ici.
    println!("{:?}", moyenne(7, 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_moyenne_garde_ses_decimales() {
        assert_eq!(moyenne(7, 2), 3.5);
    }

    #[test]
    fn la_moyenne_tombe_juste() {
        assert_eq!(moyenne(10, 5), 2.0);
    }
}
