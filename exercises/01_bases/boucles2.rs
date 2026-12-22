// `loop` répète sans fin, jusqu'à un `break`. Et `break` peut donner sa valeur à la boucle.
// Corrigez la fonction : elle renvoie le premier multiple de `diviseur` à partir de `depart`.

fn premier_multiple(diviseur: u32, depart: u32) -> u32 {
    let mut candidat = depart;
    loop {
        if candidat % diviseur == 0 {
            // TODO : la boucle doit s'arrêter ici, et valoir `candidat`.
        }
        candidat += 1;
    }
}

fn main() {
    // Vous pouvez essayer votre fonction ici.
    println!("{:?}", premier_multiple(7, 30));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premier_multiple_de_7_a_partir_de_30() {
        assert_eq!(premier_multiple(7, 30), 35);
    }

    #[test]
    fn le_depart_est_deja_un_multiple() {
        assert_eq!(premier_multiple(5, 20), 20);
    }
}
