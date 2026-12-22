// Écrivez une fonction qui renvoie le plus grand élément d'une slice.
// On suppose que la slice n'est pas vide.

fn maximum(valeurs: &[i32]) -> i32 {
    // TODO
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", maximum(&[3, 9, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maximum_au_milieu() {
        assert_eq!(maximum(&[3, 9, 4]), 9);
    }

    #[test]
    fn maximum_negatif() {
        assert_eq!(maximum(&[-7, -2, -5, -3]), -2);
    }

    #[test]
    fn un_seul_element() {
        assert_eq!(maximum(&[42]), 42);
    }
}
