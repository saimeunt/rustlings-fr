// Pour créer une valeur, on écrit le nom de la structure puis chaque champ avec sa valeur.
// Il n'y a pas de valeur par défaut : tous les champs doivent être donnés.
// Complétez `origine` et `sur_la_diagonale`.

struct Point {
    x: i32,
    y: i32,
}

fn origine() -> Point {
    // TODO : le point (0, 0).
    todo!()
}

fn sur_la_diagonale(n: i32) -> Point {
    // TODO : le point (n, n).
    todo!()
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let p = sur_la_diagonale(3);
    println!("{} {} {}", origine().x, p.x, p.y);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn l_origine() {
        let p = origine();
        assert_eq!((p.x, p.y), (0, 0));
    }

    #[test]
    fn la_diagonale() {
        let p = sur_la_diagonale(7);
        assert_eq!((p.x, p.y), (7, 7));
    }
}
