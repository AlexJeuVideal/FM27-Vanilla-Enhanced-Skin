//! Banc d'un écran moderne : <dossier des bundles> <dossier des originaux> <écran> [retirer] ; écrit dans le dossier donné.
use fm27_core::{ecrans, gardien, separateur, staff::Lecture, Atelier};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (d, o) = (std::path::Path::new(&a[0]), std::path::Path::new(&a[1]));
    let e = ecrans::ecran(&a[2]).expect("écran");
    let retirer = a.get(3).is_some_and(|x| x == "retirer");
    let noms: Vec<&str> = [separateur::VTA[0], separateur::VTA[1]].into_iter().chain(e.bundles.iter().copied()).collect();
    let mut ateliers: Vec<Atelier> = noms.iter().map(|b| Atelier::ouvrir(&d.join(b)).unwrap()).collect();
    let orig: Vec<Option<Atelier>> = noms.iter().map(|b| Atelier::ouvrir(&o.join(b)).ok()).collect();
    let (modeles, autres) = ateliers.split_at_mut(2);
    let l = Lecture { ateliers: modeles, originaux: &orig[..2] };
    let c = ecrans::Contexte { l: &l, autres: &orig[2..], tx: &|fr, _| fr.to_string(), suffixe: String::new(), theme: false, option: &|n| std::env::var(n).ok(), couleur: &|n| std::env::var(format!("couleur_{n}")).ok(), mod_stats: ecrans::mod_stats(d) };
    let (ok, mut msgs, ecrits) = if retirer { (e.retirer)(&c, false) } else { (e.appliquer)(&c) }.unwrap();
    assert!(ok, "{msgs:?}");
    if let Some(f) = e.autres {
        msgs.extend(f(autres, &orig[2..], retirer, false).unwrap());
    }
    ecrans::poser_ecrits(&mut ateliers, ecrits).unwrap();
    msgs.iter().for_each(|m| println!("{m}"));
    let g = gardien::Gardien::nouveau(o, Default::default());
    for (x, n) in ateliers.iter_mut().zip(&noms) {
        println!("{n} : {:?}", x.sauver_dans(&d.join(n), &g));
    }
}
