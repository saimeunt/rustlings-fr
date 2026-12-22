// `Box<T>` place une valeur sur le tas et en garde le pointeur : la boîte possède la valeur
// et la libère en sortant de sa portée. C'est le pointeur le plus simple pour un type récursif,
// dont la taille serait sinon infinie.
// Corrigez la définition de `Poupee` : une poupée russe contient, ou non, une poupée plus
// petite.

enum Poupee {
    Pleine,
    // TODO : une poupée ne peut pas contenir directement une poupée.
    Creuse(Poupee),
}

fn nombre_de_poupees(poupee: &Poupee) -> u32 {
    match poupee {
        Poupee::Pleine => 1,
        Poupee::Creuse(interieur) => 1 + nombre_de_poupees(interieur),
    }
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let grande = Poupee::Creuse(Box::new(Poupee::Pleine));
    println!("{}", nombre_de_poupees(&grande));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_seule() {
        assert_eq!(nombre_de_poupees(&Poupee::Pleine), 1);
    }

    #[test]
    fn trois_poupees() {
        let petite = Poupee::Pleine;
        let moyenne = Poupee::Creuse(Box::new(petite));
        let grande = Poupee::Creuse(Box::new(moyenne));
        assert_eq!(nombre_de_poupees(&grande), 3);
    }
}
