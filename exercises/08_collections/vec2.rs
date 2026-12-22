// `for x in &mut v` parcourt un vecteur en donnant, à chaque tour, une référence `&mut` vers
// un élément. Pour modifier l'élément lui-même, il faut la déréférencer avec `*`.
// Corrigez `appliquer_remise`, qui retire 10 à chaque prix.

fn appliquer_remise(prix: &mut Vec<u32>) {
    for p in prix {
        // TODO : `p` est une référence vers un prix.
        p -= 10;
    }
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let mut prix = vec![50, 15, 100];
    appliquer_remise(&mut prix);
    println!("{prix:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tous_les_prix_baissent() {
        let mut prix = vec![50, 15, 100];
        appliquer_remise(&mut prix);
        assert_eq!(prix, vec![40, 5, 90]);
    }
}
