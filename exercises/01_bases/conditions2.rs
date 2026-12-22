// Un `if` utilisé comme expression doit donner une valeur dans tous les cas,
// et toutes ses branches doivent avoir le même type.
// Complétez la fonction : 'A' à partir de 16, 'B' à partir de 12, 'C' à partir de 8, 'D' sinon.

fn mention(note: u32) -> char {
    // TODO : il manque des cas.
    if note >= 16 {
        'A'
    }
}

fn main() {
    // Vous pouvez essayer votre fonction ici.
    println!("{:?}", mention(13));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toutes_les_mentions() {
        assert_eq!(mention(18), 'A');
        assert_eq!(mention(13), 'B');
        assert_eq!(mention(9), 'C');
        assert_eq!(mention(3), 'D');
    }

    #[test]
    fn les_seuils() {
        assert_eq!(mention(16), 'A');
        assert_eq!(mention(12), 'B');
        assert_eq!(mention(8), 'C');
        assert_eq!(mention(7), 'D');
    }
}
