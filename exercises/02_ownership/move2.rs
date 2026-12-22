// Le droit de modifier une valeur appartient à la variable qui la possède, pas à la valeur.
// Ici, `phrase` devient propriétaire du texte : à elle de dire si elle compte le modifier.

fn completer() -> String {
    let debut = String::from("Bonjour");
    // TODO : `phrase` doit pouvoir être modifiée.
    let phrase = debut;
    phrase.push_str(", Rust !");
    phrase
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", completer());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_phrase_est_complete() {
        assert_eq!(completer(), "Bonjour, Rust !");
    }
}
