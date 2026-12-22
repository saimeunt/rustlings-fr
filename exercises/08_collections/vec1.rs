// Un `Vec<T>` est un tableau qui peut grandir : ses éléments sont sur le tas.
// On le crée vide avec `Vec::new()`, puis on ajoute à la fin avec `push`.
// Écrivez `carres`, qui renvoie les carrés des entiers de 1 à `n`.

fn carres(n: u32) -> Vec<u32> {
    // TODO
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{:?}", carres(4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_quatre_premiers() {
        assert_eq!(carres(4), vec![1, 4, 9, 16]);
    }

    #[test]
    fn aucun() {
        assert_eq!(carres(0), vec![]);
    }
}
