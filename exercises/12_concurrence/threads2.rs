// Un thread peut vivre plus longtemps que la fonction qui l'a lancé : sa closure n'a pas le
// droit d'emprunter les variables locales. Le mot-clé `move`, devant la closure, lui fait
// prendre possession de ce qu'elle utilise.
// Corrigez `compter_les_mots`.

use std::thread;

fn compter_les_mots(texte: String) -> usize {
    // TODO : la closure emprunte `texte`.
    let ouvrier = thread::spawn(|| texte.split_whitespace().count());
    ouvrier.join().unwrap()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!(
        "{}",
        compter_les_mots(String::from("le crabe aime la rouille"))
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cinq_mots() {
        assert_eq!(
            compter_les_mots(String::from("le crabe aime la rouille")),
            5
        );
    }

    #[test]
    fn aucun_mot() {
        assert_eq!(compter_les_mots(String::new()), 0);
    }
}
