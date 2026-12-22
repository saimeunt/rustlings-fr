// Bonus. Écrivez une fonction qui modifie un nombre chez l'appelant :
// s'il dépasse `maximum`, il est ramené à `maximum` ; sinon, il ne change pas.

fn plafonner(valeur: &mut i32, maximum: i32) {
    // TODO
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let mut vitesse = 140;
    plafonner(&mut vitesse, 130);
    println!("{vitesse}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_valeur_trop_grande_est_ramenee_au_maximum() {
        let mut vitesse = 140;
        plafonner(&mut vitesse, 130);
        assert_eq!(vitesse, 130);
    }

    #[test]
    fn une_valeur_acceptable_ne_change_pas() {
        let mut vitesse = 90;
        plafonner(&mut vitesse, 130);
        assert_eq!(vitesse, 90);
    }
}
