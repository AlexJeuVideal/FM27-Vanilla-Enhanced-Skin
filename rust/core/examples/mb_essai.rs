//! Essai du mode Moneyball sur un dossier de bundles (rien d'écrit) : messages des étapes.
use fm27_core::{moneyball, separateur, Atelier};

fn main() {
    let dossier = std::env::args().nth(1).expect("dossier des bundles");
    let mut ateliers: Vec<Atelier> =
        separateur::VTA.iter().map(|b| Atelier::ouvrir(&std::path::Path::new(&dossier).join(b)).unwrap()).collect();
    let originaux: Vec<Option<Atelier>> = ateliers.iter().map(|_| None).collect();
    match moneyball::appliquer(&mut ateliers, &originaux, true) {
        Ok(m) => m.iter().for_each(|x| println!("{x}")),
        Err(e) => println!("ERREUR {e}"),
    }
}
