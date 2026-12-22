// Toutes les références d'une signature ne sont pas liées au résultat. Ici, le résultat est
// toujours un morceau de `texte`, jamais de `prefixe`.
// Annotez la signature en ne liant au résultat que ce qui doit l'être : le test garde le
// résultat après la disparition du préfixe.

// TODO : des durées de vie, mais pas partout.
fn sans_prefixe(texte: &str, prefixe: &str) -> &str {
    texte.strip_prefix(prefixe).unwrap_or(texte)
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{}", sans_prefixe("refaire", "re"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_prefixe_peut_disparaitre() {
        let texte = String::from("refaire");
        let resultat;
        {
            let prefixe = String::from("re");
            resultat = sans_prefixe(&texte, &prefixe);
        }
        assert_eq!(resultat, "faire");
    }

    #[test]
    fn sans_le_prefixe_attendu() {
        assert_eq!(sans_prefixe("faire", "re"), "faire");
    }
}
