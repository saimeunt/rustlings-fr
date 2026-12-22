// À vous d'écrire une fonction qui prend une valeur, la modifie et la rend.
// Le paramètre vous appartient : vous pouvez le déclarer `mut`.

fn avec_point(phrase: String) -> String {
    // TODO : ajoutez un point à la fin de la phrase, puis rendez-la.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", avec_point(String::from("Fin")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_point_est_ajoute() {
        assert_eq!(avec_point(String::from("Fin")), "Fin.");
    }

    #[test]
    fn on_peut_enchainer() {
        let phrase = avec_point(String::from("Fin"));
        let phrase = avec_point(phrase);
        assert_eq!(phrase, "Fin..");
    }
}
