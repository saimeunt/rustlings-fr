// La signature de `plus_long` dit que son résultat emprunte ses deux arguments : il n'est
// utilisable que tant que les deux sont en vie.
// Sans toucher à `plus_long`, corrigez `titre_gagnant`.

fn plus_long<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn titre_gagnant() -> String {
    let premier = String::from("Dune");
    let gagnant;
    {
        // TODO : `second` disparaît trop tôt.
        let second = String::from("Fondation");
        gagnant = plus_long(&premier, &second);
    }
    gagnant.to_uppercase()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{}", titre_gagnant());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_plus_long_titre() {
        assert_eq!(titre_gagnant(), "FONDATION");
    }
}
