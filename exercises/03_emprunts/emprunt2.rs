// Une référence `&` ne permet que de lire. Pour modifier la valeur empruntée,
// il faut une référence `&mut`, et cela se voit à trois endroits : la variable,
// l'appel et la signature.

// TODO : cette fonction modifie le texte qu'on lui prête.
fn ajouter_point(phrase: &String) {
    phrase.push('.');
}

fn conclure() -> String {
    let phrase = String::from("Fin");
    ajouter_point(&phrase);
    phrase
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", conclure());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_phrase_se_termine_par_un_point() {
        assert_eq!(conclure(), "Fin.");
    }

    #[test]
    fn ajouter_point_modifie_sur_place() {
        let mut texte = String::from("Stop");
        ajouter_point(&mut texte);
        assert_eq!(texte, "Stop.");
    }
}
