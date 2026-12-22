// On peut redéclarer une variable du même nom avec `let` : c'est le shadowing.
// La nouvelle variable peut même avoir un autre type.
// Corrigez la fonction sans ajouter `mut` et sans inventer un nouveau nom.

fn longueur_du_mot() -> usize {
    let mot = "ferris";
    // TODO : ici, `mot` doit devenir un nombre.
    mot = mot.len();
    println!("Le mot a {mot} lettres.");
    mot
}

fn main() {
    // Vous pouvez essayer votre fonction ici.
    println!("{:?}", longueur_du_mot());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ferris_a_six_lettres() {
        assert_eq!(longueur_du_mot(), 6);
    }
}
