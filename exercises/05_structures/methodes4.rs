// Le premier paramètre d'une méthode dit ce qu'elle fait de la valeur :
// `&self` la lit, `&mut self` la modifie, `self` en prend possession.
// Remplacez chaque `???` par le bon paramètre. Les corps des méthodes sont corrects.

struct Message {
    texte: String,
}

impl Message {
    // TODO : lire suffit.
    fn longueur(???) -> usize {
        self.texte.len()
    }

    // TODO : la méthode modifie le message.
    fn crier(???) {
        self.texte.push('!');
    }

    // TODO : la méthode consomme le message, et rend son texte sans le copier.
    fn en_texte(???) -> String {
        self.texte
    }
}

fn main() {
    // Vous pouvez essayer votre code ici.
    let mut message = Message {
        texte: String::from("gare"),
    };
    message.crier();
    println!("{} {}", message.longueur(), message.en_texte());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_trois_methodes_ensemble() {
        let mut message = Message {
            texte: String::from("gare"),
        };
        assert_eq!(message.longueur(), 4);
        message.crier();
        assert_eq!(message.longueur(), 5);
        assert_eq!(message.en_texte(), "gare!");
    }
}
