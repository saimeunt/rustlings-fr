// Un littéral comme "Rust" est une `&str` : une vue sur du texte rangé dans le programme.
// Une `String` possède son texte. On ne passe pas de l'une à l'autre sans le dire.

fn langage() -> String {
    // TODO : ce littéral n'est pas une `String`.
    "Rust"
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", langage());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_langage_est_rust() {
        assert_eq!(langage(), "Rust");
    }
}
