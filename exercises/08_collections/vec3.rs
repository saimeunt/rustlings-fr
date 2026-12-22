// `v[i]` arrête le programme si l'indice est hors limites. `v.get(i)` renvoie une
// `Option<&T>` : `None` quand l'élément n'existe pas.
// Corrigez `temperature` : elle renvoie « pas de relevé » quand le jour demandé n'existe pas,
// au lieu de faire paniquer le programme.

fn temperature(releves: &[i32], jour: usize) -> String {
    // TODO : `jour` peut dépasser la fin des relevés.
    format!("{} degrés", releves[jour])
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{}", temperature(&[12, 15, 9], 1));
    println!("{}", temperature(&[12, 15, 9], 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_jour_connu() {
        assert_eq!(temperature(&[12, 15, 9], 1), "15 degrés");
    }

    #[test]
    fn un_jour_inconnu() {
        assert_eq!(temperature(&[12, 15, 9], 3), "pas de relevé");
        assert_eq!(temperature(&[], 0), "pas de relevé");
    }
}
