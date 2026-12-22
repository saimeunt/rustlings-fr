// Chercher sans boucle : `.any(closure)` dit si au moins une valeur convient, `.all(closure)`
// si toutes conviennent, `.find(closure)` renvoie la première qui convient, dans une `Option`.
// Écrivez les trois fonctions.

fn contient_un_negatif(valeurs: &[i32]) -> bool {
    // TODO
    todo!()
}

fn tous_majeurs(ages: &[u32]) -> bool {
    // TODO : tous les âges sont-ils d'au moins 18 ans ?
    todo!()
}

fn premier_multiple_de_7(valeurs: &[i32]) -> Option<&i32> {
    // TODO
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!(
        "{} {} {:?}",
        contient_un_negatif(&[3, -1]),
        tous_majeurs(&[18, 17]),
        premier_multiple_de_7(&[3, 14])
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any() {
        assert!(contient_un_negatif(&[3, -1, 4]));
        assert!(!contient_un_negatif(&[3, 0, 4]));
    }

    #[test]
    fn all() {
        assert!(tous_majeurs(&[18, 40, 25]));
        assert!(!tous_majeurs(&[18, 17]));
        assert!(tous_majeurs(&[]));
    }

    #[test]
    fn find() {
        assert_eq!(premier_multiple_de_7(&[3, 14, 21]), Some(&14));
        assert_eq!(premier_multiple_de_7(&[3, 5]), None);
    }
}
