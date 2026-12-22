// Une fonction renvoie la valeur de sa dernière expression.
// Cette fonction ne compile pas : trouvez le caractère en trop.

fn cube(x: i32) -> i32 {
    // TODO : pourquoi cette fonction ne renvoie-t-elle rien ?
    x * x * x;
}

fn main() {
    // Vous pouvez essayer votre fonction ici.
    println!("{:?}", cube(3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cube_de_3() {
        assert_eq!(cube(3), 27);
    }

    #[test]
    fn cube_d_un_negatif() {
        assert_eq!(cube(-2), -8);
    }
}
