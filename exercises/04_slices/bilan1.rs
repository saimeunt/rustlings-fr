// Une slice est un emprunt : tant qu'elle sert, le texte d'origine ne peut pas être modifié.
// Ici, on veut garder le début de la phrase après l'avoir vidée.
// Résultat attendu : "[bonjour] []".

fn raccourcir() -> String {
    let mut phrase = String::from("bonjour tout le monde");
    // TODO : `debut` doit survivre à `phrase.clear()`.
    let debut = &phrase[..7];
    phrase.clear();
    format!("[{debut}] [{phrase}]")
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", raccourcir());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_debut_est_conserve() {
        assert_eq!(raccourcir(), "[bonjour] []");
    }
}
