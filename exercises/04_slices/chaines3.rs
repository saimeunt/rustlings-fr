// En mémoire, une chaîne Rust est en UTF-8 : un caractère occupe de 1 à 4 octets, et
// `len()` compte les octets. Pour parcourir les caractères, on utilise `.chars()`.
// Comptez combien de fois `lettre` apparaît dans `texte`.

fn compter(texte: &str, lettre: char) -> usize {
    // TODO
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", compter("été réussi", 'é'));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lettre_sans_accent() {
        assert_eq!(compter("anticonstitutionnellement", 't'), 5);
    }

    #[test]
    fn lettre_accentuee() {
        assert_eq!(compter("été réussi", 'é'), 3);
    }

    #[test]
    fn lettre_absente() {
        assert_eq!(compter("rust", 'z'), 0);
    }
}
