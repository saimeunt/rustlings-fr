// Bilan : possession, copie, emprunt en lecture, emprunt en écriture.
// Corrigez `rapport` sans modifier les deux premières fonctions.
// Résultat attendu : "Rust / Rust! / 5".

fn ajouter_exclamation(texte: &mut String) {
    texte.push('!');
}

fn longueur(texte: &str) -> usize {
    texte.len()
}

fn rapport() -> String {
    // TODO : quatre corrections à faire dans cette fonction.
    let message = String::from("Rust");
    let copie = message;
    ajouter_exclamation(&message);
    let n = longueur(message);
    format!("{copie} / {message} / {n}")
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", rapport());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_rapport_est_complet() {
        assert_eq!(rapport(), "Rust / Rust! / 5");
    }
}
