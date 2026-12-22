// À travers une référence `&mut` vers un nombre, on atteint la valeur avec `*`.
// Écrivez le corps de la fonction.

fn incrementer(compteur: &mut u32) {
    // TODO : ajoutez 1 à la valeur empruntée.
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let mut n = 0;
    incrementer(&mut n);
    println!("{n}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_compteur_avance() {
        let mut visites = 0;
        incrementer(&mut visites);
        incrementer(&mut visites);
        assert_eq!(visites, 2);
    }
}
