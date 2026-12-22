// La mutabilité porte sur la variable entière, jamais sur un champ isolé : pour modifier un
// champ à travers une référence, il faut une référence `&mut`.
// Corrigez la signature de `feter_anniversaire`.

struct Personne {
    nom: String,
    age: u32,
}

// TODO : la fonction modifie la personne de l'appelant.
fn feter_anniversaire(personne: &Personne) {
    personne.age += 1;
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let mut ana = Personne {
        nom: String::from("Ana"),
        age: 20,
    };
    feter_anniversaire(&mut ana);
    println!("{} a {} ans", ana.nom, ana.age);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_an_de_plus() {
        let mut ana = Personne {
            nom: String::from("Ana"),
            age: 20,
        };
        feter_anniversaire(&mut ana);
        feter_anniversaire(&mut ana);
        assert_eq!(ana.age, 22);
        assert_eq!(ana.nom, "Ana");
    }
}
