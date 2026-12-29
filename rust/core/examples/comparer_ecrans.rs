//! Banc : modèles dont l'arbre (type, nom, classes, style de chaque élément) change entre deux états du jeu, p. ex. 1re pose et
//! réinstallation (doivent être pareils). <dossier A> <dossier B> [nombre de lignes montrées par modèle]
use std::collections::BTreeMap;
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

fn lire(d: &str) -> BTreeMap<String, Vec<String>> {
    let mut out = BTreeMap::new();
    for b in separateur::VTA {
        let a = Atelier::ouvrir(&std::path::Path::new(d).join(b)).unwrap();
        let ids = a.paths();
        // 8 fils par jeu : 14 s -> quelques secondes (2026-12-29) ; morceaux dans l'ordre = même résultat qu'à la suite
        std::thread::scope(|s| {
            let fils: Vec<_> = ids.chunks(ids.len().div_ceil(8).max(1))
                .map(|c| { let a = &a; s.spawn(move || c.iter().filter_map(|p| modele(a, *p)).collect::<Vec<_>>()) }).collect();
            for f in fils { out.extend(f.join().unwrap()); }
        });
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let montre: usize = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(3);
    let (x, y) = std::thread::scope(|s| { let h = s.spawn(|| lire(&a[0])); (h.join().unwrap(), lire(&a[1])) });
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
    println!("{} modèles, {n} différent(s)", x.len());
}
