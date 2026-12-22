// `unwrap()` donne la valeur d'un `Ok`, mais arrête brutalement le programme (`panic`) sur
// un `Err`. À réserver aux cas où l'erreur est impossible.
// Ici, l'erreur est tout à fait possible : sans changer la signature, faites en sorte que
// `lire_port` renvoie le port 8080 quand le texte n'est pas un nombre valide.

fn lire_port(texte: &str) -> u16 {
    // TODO : pas de `panic` sur une saisie invalide.
    texte.parse::<u16>().unwrap()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{} {}", lire_port("3000"), lire_port("abc"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_port_valide() {
        assert_eq!(lire_port("3000"), 3000);
    }

    #[test]
    fn une_saisie_invalide() {
        assert_eq!(lire_port("abc"), 8080);
        assert_eq!(lire_port("70000"), 8080);
    }
}
