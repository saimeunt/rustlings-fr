// `"42".parse::<i32>()` renvoie un `Result` : la conversion peut échouer. Le compilateur
// refuse qu'on utilise le résultat comme un nombre sans avoir traité l'erreur.
// Corrigez `decrire` : « le double de 21 est 42 », ou « saisie invalide ».

fn decrire(texte: &str) -> String {
    // TODO : `nombre` est un `Result`. Traitez les deux cas avec un `match`.
    let nombre = texte.parse::<i32>();
    format!("le double de {nombre} est {}", nombre * 2)
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{} / {}", decrire("21"), decrire("vingt"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_nombre() {
        assert_eq!(decrire("21"), "le double de 21 est 42");
    }

    #[test]
    fn autre_chose() {
        assert_eq!(decrire("vingt"), "saisie invalide");
    }
}
