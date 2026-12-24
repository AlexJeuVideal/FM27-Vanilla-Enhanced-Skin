//! Banc : styles cassés dans TOUS les modèles posés (règle vidée ou absente encore portée, classe `uipicker-…` qui a perdu
//! sa règle par rapport à un autre état du jeu, vue Moneyball dont un voisin n'est plus caché).
//! <dossier des bundles> [<dossier de référence>]
use std::collections::{BTreeMap, BTreeSet};
use fm27_core::{modele::Modele, separateur, styles::Feuille, value::Value, Atelier};

type Etat = BTreeMap<String, (BTreeSet<String>, BTreeSet<String>)>; // modèle -> (défauts, classes à règle)

fn lire(d: &str) -> Etat {
    let mut out = Etat::new();
    for b in separateur::VTA {
        let a = Atelier::ouvrir(&std::path::Path::new(d).join(b)).unwrap();
        for p in a.paths() {
            if a.classe_de(p) != Some(114) { continue }
            let Ok(tt) = a.lire(p) else { continue };
            if tt.get("inlineSheet").is_none() { continue }
            let nom = tt.get("m_Name").and_then(Value::as_str).unwrap_or("").to_string();
            let Ok(f) = Feuille::lire(&a, &tt) else { continue };
            let Ok(t) = Modele::depuis(tt) else { continue };
            let vide: Vec<Value> = vec![];
            let regles = f.valeur.get("m_Rules").and_then(Value::as_list).unwrap_or(&vide);
            let e = out.entry(nom).or_default();
            for rg in regles {
                if rg.get("m_Properties").and_then(Value::as_list).is_none_or(|l| l.is_empty()) { continue }
                for s in rg.get("m_ComplexSelectors").and_then(Value::as_list).unwrap_or(&[]) {
                    for x in s.get("m_Selectors").and_then(Value::as_list).unwrap_or(&[]).iter().filter_map(|x| x.get("m_Parts")?.as_list()).flatten() {
                        if let Some(v) = x.get("m_Value").and_then(Value::as_str) { e.1.insert(v.to_string()); }
                    }
                }
            }
            for r in t.parcours(None) {
                let i = t.elem(r).and_then(|x| x.get("m_RuleIndex")).and_then(Value::as_i64).unwrap_or(-1);
                if i >= 0 && f.valeurs(i as usize).map_or(true, |v| v.is_empty()) {
                    e.0.insert(format!("règle {i} vide ou absente : {} #{} .{}", t.type_name(r), t.nom(r), t.classes(r).join(".")));
                }
                for c in t.classes(r) {
                    if ["uipicker-mb-cache", "uipicker-mb-masque"].contains(&c.as_str()) && !e.1.contains(&c) {
                        e.0.insert(format!("classe {c} sans règle"));
                    }
                }
                if t.nom(r) == "UIPickerMoneyball" {
                    for k in t.parent_de(r).map(|p| t.enfants(p)).unwrap_or_default() {
                        if k != r && !t.classes(k).iter().any(|c| c == "uipicker-mb-cache") {
                            e.0.insert(format!("attributs visibles sous la pizza : {} #{} .{}", t.type_name(k), t.nom(k), t.classes(k).join(".")));
                        }
                    }
                }
            }
        }
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let etat = lire(&a[0]);
    let base = a.get(1).map(|d| lire(d)).unwrap_or_default();
    let mut n = 0;
    for (nom, (defauts, classes)) in &etat {
        let (avant, regles) = base.get(nom).cloned().unwrap_or_default();
        for d in defauts.difference(&avant) { println!("{nom} : {d}"); n += 1; }
        for c in regles.difference(classes).filter(|c| c.starts_with("uipicker")) { println!("{nom} : règle de .{c} disparue"); n += 1; }
    }
    println!("{} modèles lus, {n} défaut(s)", etat.len());
    std::process::exit((n > 0) as i32);
}
