// Bonus. Un palindrome se lit de la même façon dans les deux sens : « kayak », « été ».
// `texte.chars().rev()` parcourt les caractères en partant de la fin.

fn est_un_palindrome(texte: &str) -> bool {
    // TODO
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", est_un_palindrome("kayak"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn des_palindromes() {
        assert!(est_un_palindrome("kayak"));
        assert!(est_un_palindrome("été"));
        assert!(est_un_palindrome("a"));
    }

    #[test]
    fn des_mots_ordinaires() {
        assert!(!est_un_palindrome("rust"));
        assert!(!est_un_palindrome("étés"));
    }
}
