// Une fonction, deux raisons d'échouer : le texte n'est pas un nombre, ou le nombre n'est pas
// une note sur 20.
// Écrivez `lire_note`. Ici `?` ne convient pas tel quel : l'erreur de `parse` n'est pas une
// `ErreurNote`, c'est à vous de la traduire.
// Convertissez le texte en `u32` : un nombre négatif est alors refusé par `parse`, et compte
// donc comme `PasUnNombre`.

#[derive(Debug, PartialEq)]
enum ErreurNote {
    PasUnNombre,
    HorsBareme,
}

fn lire_note(texte: &str) -> Result<u32, ErreurNote> {
    // TODO
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!(
        "{:?} {:?} {:?}",
        lire_note("15"),
        lire_note("dix"),
        lire_note("21")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn des_notes_valides() {
        assert_eq!(lire_note("0"), Ok(0));
        assert_eq!(lire_note("20"), Ok(20));
    }

    #[test]
    fn pas_un_nombre() {
        assert_eq!(lire_note("dix"), Err(ErreurNote::PasUnNombre));
        assert_eq!(lire_note("-3"), Err(ErreurNote::PasUnNombre));
    }

    #[test]
    fn hors_bareme() {
        assert_eq!(lire_note("21"), Err(ErreurNote::HorsBareme));
    }
}
