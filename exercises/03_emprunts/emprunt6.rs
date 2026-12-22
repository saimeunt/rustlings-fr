// Une référence ne peut pas vivre plus longtemps que la valeur qu'elle désigne.
// Cette fonction essaie de renvoyer une référence vers une variable locale,
// qui sera libérée à la fin de la fonction. Corrigez-la.
// Le message du compilateur parle de « lifetime » (durée de vie) et propose d'annoter la
// signature : ce n'est pas la piste à suivre ici, il suffit de changer ce que la fonction renvoie.

// TODO : que faut-il renvoyer pour que le texte survive à la fonction ?
fn creer() -> &String {
    let texte = String::from("tout neuf");
    &texte
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", creer());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_texte_est_cree() {
        assert_eq!(creer(), "tout neuf");
    }
}
