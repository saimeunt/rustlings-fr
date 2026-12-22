// Certaines méthodes consomment l'itérateur pour produire une seule valeur :
// `.sum()` additionne, `.count()` compte, `.max()` et `.min()` renvoient une `Option`.
// Écrivez les trois fonctions, sans boucle.

fn total(prix: &[u32]) -> u32 {
    // TODO
    todo!()
}

fn nombre_de_gratuits(prix: &[u32]) -> usize {
    // TODO : combien de prix valent 0 ?
    todo!()
}

fn plus_cher(prix: &[u32]) -> Option<u32> {
    // TODO : `.copied()` transforme les `&u32` en `u32`.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let prix = [12, 0, 30, 0, 5];
    println!(
        "{} {} {:?}",
        total(&prix),
        nombre_de_gratuits(&prix),
        plus_cher(&prix)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn des_prix() {
        let prix = [12, 0, 30, 0, 5];
        assert_eq!(total(&prix), 47);
        assert_eq!(nombre_de_gratuits(&prix), 2);
        assert_eq!(plus_cher(&prix), Some(30));
    }

    #[test]
    fn aucun_prix() {
        assert_eq!(total(&[]), 0);
        assert_eq!(nombre_de_gratuits(&[]), 0);
        assert_eq!(plus_cher(&[]), None);
    }
}
