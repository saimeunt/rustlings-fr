// Une fonction générique s'écrit une fois, pour tous les types : le paramètre de type se
// déclare entre chevrons après le nom, `fn f<T>(…)`.
// Rendez `dernier` générique, pour qu'elle accepte une slice de n'importe quel type.

// TODO : cette fonction ne devrait pas être réservée aux `i32`.
fn dernier(valeurs: &[i32]) -> Option<&i32> {
    valeurs.last()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?} {:?}", dernier(&[1, 2, 3]), dernier(&["a", "b"]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn des_entiers() {
        assert_eq!(dernier(&[1, 2, 3]), Some(&3));
    }

    #[test]
    fn des_textes() {
        assert_eq!(dernier(&["a", "b"]), Some(&"b"));
    }

    #[test]
    fn rien() {
        let vide: [f64; 0] = [];
        assert_eq!(dernier(&vide), None);
    }
}
