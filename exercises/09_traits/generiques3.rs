// Une structure peut être générique, comme `Option<T>` ou `Vec<T>`. Ses méthodes s'écrivent
// dans un bloc `impl<T> Nom<T>`.
// Rendez `Boite` générique : elle doit pouvoir contenir une valeur de n'importe quel type.

// TODO : `Boite<T>`, avec un contenu de type `T`.
struct Boite {
    contenu: i32,
}

impl Boite {
    fn new(contenu: i32) -> Self {
        Self { contenu }
    }

    fn ouvrir(self) -> i32 {
        self.contenu
    }
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!(
        "{} {}",
        Boite::new(42).ouvrir(),
        Boite::new("surprise").ouvrir()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_boite_d_entier() {
        assert_eq!(Boite::new(42).ouvrir(), 42);
    }

    #[test]
    fn une_boite_de_texte() {
        let boite = Boite::new(String::from("surprise"));
        assert_eq!(boite.ouvrir(), "surprise");
    }
}
