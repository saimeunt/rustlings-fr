// `&tableau[debut..fin]` emprunte une partie d'un tableau, de l'indice `debut` inclus
// à l'indice `fin` exclu.
// Renvoyez le tableau sans son premier ni son dernier élément.

fn sans_les_extremites(valeurs: &[i32; 5]) -> &[i32] {
    // TODO
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", sans_les_extremites(&[1, 2, 3, 4, 5]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn il_reste_les_trois_du_milieu() {
        assert_eq!(sans_les_extremites(&[1, 2, 3, 4, 5]), &[2, 3, 4]);
    }
}
