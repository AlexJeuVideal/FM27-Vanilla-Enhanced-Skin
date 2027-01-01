//! Banc : modèles dont l'arbre (type, nom, classes, style de chaque élément) change entre deux états du jeu, p. ex. 1re pose et
//! réinstallation (doivent être pareils). <dossier A> <dossier B> [nombre de lignes montrées par modèle]
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use fm27_core::{modele::Modele, separateur, styles::Feuille, value::Value, Atelier};

/// Un modèle : (nom, une ligne par élément)
fn modele(a: &Atelier, p: i64) -> Option<(String, Vec<String>)> {
    if a.classe_de(p) != Some(114) { return None }
    let Ok(tt) = a.lire(p) else { return None };
    if tt.get("inlineSheet").is_none() { return None }
    let nom = tt.get("m_Name").and_then(Value::as_str).unwrap_or("").to_string();
    let Ok(f) = Feuille::lire(a, &tt) else { return None };
    let Ok(t) = Modele::depuis(tt) else { return None };
    let l = t.parcours(None).into_iter().map(|r| {
        let i = t.elem(r).and_then(|x| x.get("m_RuleIndex")).and_then(Value::as_i64).unwrap_or(-1);
        let mut st: Vec<String> = if i < 0 { vec![] } else { f.valeurs(i as usize).unwrap_or_default().iter().map(|x| format!("{x:?}")).collect() };
        st.sort();
        let mut cl: Vec<String> = t.classes(r).into_iter().map(|c| match c.rsplit_once("-r") {
            Some((x, n)) if n.parse::<i64>().is_ok() => format!("{x}-r"), // n° de règle gardé dans le nom
            _ => c,
        }).collect();
        cl.sort();
        let (mut n, mut p) = (0, r);
        while let Some(q) = t.parent_de(p) { n += 1; p = q; }
        format!("{n} {} #{} .{} | {}", t.type_name(r), t.nom(r), cl.join("."), st.join(" "))
    }).collect();
    Some((nom, l))
}

fn lire(d: &str, bundles: &[&str]) -> BTreeMap<String, Vec<String>> {
    let mut out = BTreeMap::new();
    for b in bundles {
        let a = Atelier::ouvrir(&std::path::Path::new(d).join(b)).unwrap();
        let ids = a.paths();
        // 8 fils par jeu, chacun prend le modèle suivant (les gros ne bloquent pas un morceau) ; remis dans l'ordre = même résultat qu'à la suite
        let suivant = AtomicUsize::new(0);
        let mut lus: Vec<(usize, (String, Vec<String>))> = std::thread::scope(|s| {
            let fils: Vec<_> = (0..8).map(|_| s.spawn(|| {
                let mut l = vec![];
                while let Some(p) = { let i = suivant.fetch_add(1, Ordering::Relaxed); ids.get(i).map(|p| (i, *p)) } {
                    if let Some(m) = modele(&a, p.1) { l.push((p.0, m)) }
                }
                l
            })).collect();
            fils.into_iter().flat_map(|f| f.join().unwrap()).collect()
        });
        lus.sort_by_key(|x| x.0);
        out.extend(lus.into_iter().map(|x| x.1));
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let montre: usize = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(3);
    // fichier identique des deux côtés = aucun écran changé : pas relu
    let octets = |d: &str, b: &str| std::fs::read(std::path::Path::new(d).join(b)).unwrap();
    let bundles: Vec<&str> = separateur::VTA.iter().copied().filter(|b| octets(&a[0], b) != octets(&a[1], b)).collect();
    let (x, y) = std::thread::scope(|s| { let h = s.spawn(|| lire(&a[0], &bundles)); let y = lire(&a[1], &bundles); (h.join().unwrap(), y) });
    let mut n = 0;
    for (nom, lx) in &x {
        let vide = vec![];
        let ly = y.get(nom).unwrap_or(&vide);
        if lx == ly { continue }
        n += 1;
        println!("## {nom} : {} -> {} éléments", lx.len(), ly.len());
        let mut compte: BTreeMap<&String, i64> = BTreeMap::new();
        for l in lx { *compte.entry(l).or_default() -= 1; }
        for l in ly { *compte.entry(l).or_default() += 1; }
        for (l, k) in compte.iter().filter(|(_, k)| **k != 0).take(montre) { println!("  {k:+} {}", l.chars().take(260).collect::<String>()); }
    }
    println!("{} modèles relus dans {} fichier(s) changé(s) sur {}, {n} différent(s)", x.len(), bundles.len(), separateur::VTA.len());
}
