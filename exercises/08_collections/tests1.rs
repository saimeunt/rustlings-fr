// Depuis le début, vos exercices sont vérifiés par des tests. Un test est une fonction
// marquée `#[test]`, dans un module `tests` qui n'est compilé que par `cargo test`.
// `assert_eq!(a, b)` échoue si `a` et `b` diffèrent, `assert!(condition)` si elle est fausse.
// À vous d'écrire les tests : remplacez chaque `???`.

fn est_bissextile(annee: u32) -> bool {
    (annee % 4 == 0 && annee % 100 != 0) || annee % 400 == 0
}

fn jours_en_fevrier(annee: u32) -> u32 {
    if est_bissextile(annee) { 29 } else { 28 }
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{} {}", est_bissextile(2024), jours_en_fevrier(2023));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_annees_bissextiles() {
        // TODO : 2024 et 2000 sont bissextiles.
        assert!(???);
        assert!(???);
    }

    #[test]
    fn les_annees_ordinaires() {
        // TODO : 2023 et 1900 ne le sont pas.
        assert!(???);
        assert!(???);
    }

    #[test]
    fn fevrier() {
        // TODO : comparez `jours_en_fevrier` avec le nombre de jours attendu.
        assert_eq!(???, 29);
        assert_eq!(???, 28);
    }
}
