// Une fonction qui renvoie une référence doit dire d'où elle vient. Avec deux références en
// paramètre, le compilateur ne peut pas le deviner : on l'écrit avec un paramètre de durée de
// vie, `'a`, qui relie le résultat aux paramètres dont il peut provenir.
// Annotez la signature de `plus_court`.

// TODO : `<'a>`, puis `&'a str` là où il le faut.
fn plus_court(a: &str, b: &str) -> &str {
    if a.len() <= b.len() { a } else { b }
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{}", plus_court("un", "trois"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_premier() {
        assert_eq!(plus_court("un", "trois"), "un");
    }

    #[test]
    fn le_second() {
        assert_eq!(plus_court("quatre", "six"), "six");
    }
}
