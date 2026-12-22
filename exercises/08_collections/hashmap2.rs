// `get(cle)` renvoie une `Option<&V>` : la clé peut être absente.
// Corrigez `prix_de`, qui renvoie 0 pour un article inconnu.

use std::collections::HashMap;

fn prix_de(tarifs: &HashMap<String, u32>, article: &str) -> u32 {
    // TODO : `get` renvoie une `Option<&u32>`.
    tarifs.get(article)
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let mut tarifs = HashMap::new();
    tarifs.insert(String::from("café"), 2);
    println!(
        "{} {}",
        prix_de(&tarifs, "café"),
        prix_de(&tarifs, "chocolat")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connu_ou_inconnu() {
        let mut tarifs = HashMap::new();
        tarifs.insert(String::from("café"), 2);
        tarifs.insert(String::from("thé"), 3);
        assert_eq!(prix_de(&tarifs, "thé"), 3);
        assert_eq!(prix_de(&tarifs, "chocolat"), 0);
    }
}
