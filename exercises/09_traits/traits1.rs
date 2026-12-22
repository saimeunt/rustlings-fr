// Un trait décrit un comportement : une liste de méthodes qu'un type s'engage à fournir.
// C'est l'équivalent d'une interface en Java. On l'implémente avec `impl Trait for Type`.
// Implémentez `Parlant` pour `Chat` : un chat dit « miaou ».

trait Parlant {
    fn parler(&self) -> String;
}

struct Chien;
struct Chat;

impl Parlant for Chien {
    fn parler(&self) -> String {
        String::from("ouaf")
    }
}

// TODO : `impl Parlant for Chat`

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{} {}", Chien.parler(), Chat.parler());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chacun_son_cri() {
        assert_eq!(Chien.parler(), "ouaf");
        assert_eq!(Chat.parler(), "miaou");
    }
}
