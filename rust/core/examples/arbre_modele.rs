//! Banc des écrans modernes : arbre lisible d'un modèle (type, nom, classes, styles, données sans identifiants), à comparer par diff.
//! <dossier des bundles> <modèle>...
use fm27_core::{separateur, staff::Lecture, value::Value, Atelier};

const IGNORES: [&str; 6] = ["rid", "uxmlAssetId", "m_Id", "m_ParentId", "m_OrderInDocument", "DebugDisplay"];

fn plat(v: &Value) -> String {
    if let Some(m) = v.as_map() {
        let l: Vec<String> = m.iter().filter(|(k, _)| !IGNORES.contains(&k.as_str())).map(|(k, x)| (k, plat(x))).filter(|(_, x)| !matches!(x.as_str(), "0" | "\"\"" | "[]" | "{}" | "Bool(false)")).map(|(k, x)| format!("{k}:{x}")).collect();
        return format!("{{{}}}", l.join(","));
    }
    if let Some(l) = v.as_list() {
        if !l.is_empty() && l.iter().all(|x| x.as_i64().is_some()) {
            let b: Vec<u8> = l.iter().map(|x| x.as_i64().unwrap() as u8).collect();
            return format!("o\"{}\"", b.escape_ascii());
        }
        return format!("[{}]", l.iter().map(plat).collect::<Vec<_>>().join(","));
    }
    if let Some(f) = v.as_f64() {
        return format!("{}", (f * 1000.0).round() / 1000.0);
    }
    v.as_str().map(|s| format!("{s:?}")).unwrap_or_else(|| format!("{v:?}"))
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let d = std::path::Path::new(&a[0]);
    let ateliers: Vec<Atelier> = separateur::VTA.iter().take(2).map(|b| Atelier::ouvrir(&d.join(b)).unwrap()).collect();
    let l = Lecture { ateliers: &ateliers, originaux: &[None, None] };
    for m in &a[1..] {
        let Some(o) = l.ouvrir(m, false).unwrap() else { println!("## {m} introuvable"); continue };
        println!("## {m}");
        for r in o.t.parcours(None) {
            let mut n = 0;
            let mut p = r;
            while let Some(q) = o.t.parent_de(p) { n += 1; p = q; }
            let e = o.t.elem(r);
            let i = e.and_then(|e| e.get("m_RuleIndex")).and_then(Value::as_i64).unwrap_or(-1);
            let mut st: Vec<String> = if i >= 0 { o.f.valeurs(i as usize).unwrap().iter().map(|(id, n, v)| format!("{id}{n}={}", v.iter().map(|x| plat(&x.1)).collect::<Vec<_>>().join("/"))).collect() } else { vec![] };
            st.sort();
            let mut cl = o.t.classes(r);
            cl.sort();
            let sur = e.and_then(|e| e.get("m_SerializedDataOverride")).and_then(Value::as_list).unwrap_or(&[]).iter()
                .filter_map(|s| s.get("m_SerializedData")?.get("rid")?.as_i64()).filter_map(|x| o.t.reference(x)?.get("data").map(plat)).collect::<Vec<_>>().join(";");
            println!("{}{} {} #{} .{} | {} | {} | {}", " ".repeat(n), n, o.t.type_name(r).rsplit('.').next().unwrap_or(""), o.t.nom(r) + "@" + o.t.template_alias(r), cl.join("."), st.join(" "), o.t.sd(r).map(plat).unwrap_or_default(), sur);
        }
    }
}
