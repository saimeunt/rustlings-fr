// Tant qu'une référence `&` est encore utilisée, la valeur ne peut pas être modifiée.
// Ici, `apercu` doit garder le texte tel qu'il était avant l'ajout.
// Résultat attendu : "début -> début, fin".

fn journal() -> String {
    let mut texte = String::from("début");
    // TODO : `apercu` emprunte `texte`, qui est modifié juste après.
    let apercu = &texte;
    texte.push_str(", fin");
    format!("{apercu} -> {texte}")
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", journal());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn l_apercu_garde_l_ancien_texte() {
        assert_eq!(journal(), "début -> début, fin");
    }
}
