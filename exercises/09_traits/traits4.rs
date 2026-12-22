// Beaucoup de comportements de la bibliothèque standard sont des traits. `Display` est celui
// de l'affichage avec `{}` ; il donne aussi la méthode `to_string()`.
// Implémentez `Display` pour `Heure`, au format « 9h05 ».

use std::fmt;

struct Heure {
    heures: u32,
    minutes: u32,
}

impl fmt::Display for Heure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO : `write!(f, "…", …)` s'utilise comme `format!`.
        todo!()
    }
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let heure = Heure {
        heures: 9,
        minutes: 5,
    };
    println!("{heure}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_matin() {
        let heure = Heure {
            heures: 9,
            minutes: 5,
        };
        assert_eq!(heure.to_string(), "9h05");
    }

    #[test]
    fn le_soir() {
        let heure = Heure {
            heures: 18,
            minutes: 30,
        };
        assert_eq!(format!("Rendez-vous à {heure}"), "Rendez-vous à 18h30");
    }
}
