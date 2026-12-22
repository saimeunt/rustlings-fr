// Un module regroupe du code sous un nom. Tout ce qu'il contient est privé par défaut :
// invisible depuis l'extérieur du module. Le mot-clé `pub` rend un élément public.
// Rendez accessible ce dont `prix_ttc` a besoin, et rien de plus.

mod facture {
    // TODO : une seule de ces deux fonctions doit devenir publique.
    fn ajouter_la_tva(prix_ht: u32) -> u32 {
        prix_ht + tva(prix_ht)
    }

    fn tva(prix_ht: u32) -> u32 {
        prix_ht / 5
    }
}

fn prix_ttc(prix_ht: u32) -> u32 {
    facture::ajouter_la_tva(prix_ht)
}

fn main() {
    // Vous pouvez essayer votre code ici.
    println!("{}", prix_ttc(100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vingt_pour_cent_de_plus() {
        assert_eq!(prix_ttc(100), 120);
        assert_eq!(prix_ttc(50), 60);
    }
}
