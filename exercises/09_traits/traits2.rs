// Un trait peut fournir le corps d'une méthode : c'est l'implémentation par défaut, dont
// disposent les types qui ne la redéfinissent pas.
// Donnez à `presenter` une implémentation par défaut, qui renvoie « Je suis » suivi du nom,
// puis laissez `Robot` s'en contenter.

trait Nomme {
    fn nom(&self) -> String;

    // TODO : un corps par défaut, construit avec `self.nom()`.
    fn presenter(&self) -> String;
}

struct Robot;
struct Pirate;

impl Nomme for Robot {
    fn nom(&self) -> String {
        String::from("R2")
    }
}

impl Nomme for Pirate {
    fn nom(&self) -> String {
        String::from("Barbe-Noire")
    }

    fn presenter(&self) -> String {
        String::from("Arrr !")
    }
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!(
        "{} / {} / {}",
        Robot.presenter(),
        Pirate.presenter(),
        Pirate.nom()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_robot_utilise_la_version_par_defaut() {
        assert_eq!(Robot.presenter(), "Je suis R2");
    }

    #[test]
    fn le_pirate_a_la_sienne() {
        assert_eq!(Pirate.presenter(), "Arrr !");
        assert_eq!(Pirate.nom(), "Barbe-Noire");
    }
}
