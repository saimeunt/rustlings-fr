// Une fonction peut accepter « n'importe quel type qui implémente ce trait » : le paramètre
// s'écrit `&impl Trait`.
// Corrigez `facture`, pour qu'elle accepte un `Livre` aussi bien qu'un `Cafe`.

trait Vendable {
    fn prix(&self) -> u32;
}

struct Livre {
    pages: u32,
}

struct Cafe;

impl Vendable for Livre {
    fn prix(&self) -> u32 {
        5 + self.pages / 100
    }
}

impl Vendable for Cafe {
    fn prix(&self) -> u32 {
        2
    }
}

// TODO : cette fonction n'accepte que les livres.
fn facture(article: &Livre, quantite: u32) -> u32 {
    article.prix() * quantite
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!(
        "{} {}",
        facture(&Livre { pages: 320 }, 2),
        facture(&Cafe, 3)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn des_livres() {
        assert_eq!(facture(&Livre { pages: 320 }, 2), 16);
    }

    #[test]
    fn des_cafes() {
        assert_eq!(facture(&Cafe, 3), 6);
    }
}
