// Bonus. Écrivez une fonction qui reçoit deux chaînes et les rend dans l'ordre inverse.
// Aucune copie n'est nécessaire : les valeurs changent seulement de propriétaire.

fn echanger(a: String, b: String) -> (String, String) {
    // TODO
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", echanger(String::from("un"), String::from("deux")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_chaines_sont_echangees() {
        let (premier, second) = echanger(String::from("un"), String::from("deux"));
        assert_eq!(premier, "deux");
        assert_eq!(second, "un");
    }
}
