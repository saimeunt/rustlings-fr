// Cette fonction compile, mais un test échoue : elle doit renvoyer 1 + 2 + … + n.
// Trouvez l'erreur dans la boucle.

fn somme_jusqu_a(n: u32) -> u32 {
    let mut somme = 0;
    // TODO : cette boucle s'arrête trop tôt.
    for i in 1..n {
        somme += i;
    }
    somme
}

fn main() {
    // Vous pouvez essayer votre fonction ici.
    println!("{:?}", somme_jusqu_a(4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn somme_jusqu_a_4() {
        assert_eq!(somme_jusqu_a(4), 10);
    }

    #[test]
    fn somme_jusqu_a_100() {
        assert_eq!(somme_jusqu_a(100), 5050);
    }

    #[test]
    fn somme_jusqu_a_0() {
        assert_eq!(somme_jusqu_a(0), 0);
    }
}
