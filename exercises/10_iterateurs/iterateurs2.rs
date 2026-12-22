// `.filter(closure)` ne garde que les valeurs pour lesquelles la closure renvoie `true`.
// La closure reçoit une référence vers l'élément de l'itérateur.
// Écrivez `mots_longs`, qui garde les mots de plus de 4 lettres.
// `.iter()` parcourt des références vers les éléments ; `.copied()`, placé avant `.collect()`,
// redonne les éléments eux-mêmes (ici des `&str`, qui se copient).
// Le `'a` de la signature est une durée de vie : il dit que les mots renvoyés sont ceux de la
// slice reçue. Nul besoin de le comprendre pour résoudre l'exercice.

fn mots_longs<'a>(mots: &[&'a str]) -> Vec<&'a str> {
    // TODO : sans boucle `for`. La signature est correcte, n'y touchez pas.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!(
        "{:?}",
        mots_longs(&["le", "crabe", "aime", "la", "rouille"])
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_tri() {
        assert_eq!(
            mots_longs(&["le", "crabe", "aime", "la", "rouille"]),
            vec!["crabe", "rouille"]
        );
    }

    #[test]
    fn rien_a_garder() {
        assert!(mots_longs(&["un", "deux"]).is_empty());
    }
}
