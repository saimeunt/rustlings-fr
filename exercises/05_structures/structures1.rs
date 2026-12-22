// Une structure regroupe plusieurs valeurs sous un même nom, chacune dans un champ nommé
// et typé, comme une `struct` en C ou les attributs d'une classe.
// Déclarez les deux champs de `Livre` : un titre (`String`) et un nombre de pages (`u32`).

struct Livre {
    // TODO : les champs `titre` et `pages`.
}

fn resume(livre: &Livre) -> String {
    format!("{} ({} pages)", livre.titre, livre.pages)
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let livre = Livre {
        titre: String::from("Dune"),
        pages: 612,
    };
    println!("{}", resume(&livre));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_resume_cite_les_deux_champs() {
        let livre = Livre {
            titre: String::from("Dune"),
            pages: 612,
        };
        assert_eq!(resume(&livre), "Dune (612 pages)");
    }
}
