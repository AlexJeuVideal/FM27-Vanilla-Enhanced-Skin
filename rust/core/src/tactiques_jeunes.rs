//! tactiques_jeunes (Rust seulement, 2026-12-18 ; reprend l'essai Python essai_tactiques_jeunes v1, VU en jeu).
//!
//! Effectif : entrée « Tactiques » dans le menu de chaque équipe de jeunes / réserve, comme celle de l'équipe
//! première. Le menu est décrit dans les données `SquadSubtabs` (ui-globalnavigation) : l'entrée « Tactics » de
//! « First Team » est recopiée en 2e position de « Youth Team 1 / 2 / 3 », avec l'équipe et la condition d'affichage
//! de leur propre 1re entrée (Squad). Libellé = texte de FM, déjà traduit.
//!
//! Travaille sur l'état actuel et ne touche que ses entrées (debug_name `UIPicker Tactics…`, aussi celles de
//! l'essai) : cohabite avec kinito_calendrier_rencontres (autre objet) et essai_ecrans_console (même objet, entrées
//! `UIPicker Console…`), dans n'importe quel ordre.

use crate::typetree::{Error, Result};
use crate::value::Value;
use crate::Atelier;

pub const MARQUEUR: &str = "tactiques_jeunes";
pub const BUNDLE: &str = "ui-globalnavigation_assets_all.bundle";
pub const DONNEES: &str = "SquadSubtabs";
pub const PREFIXE: &str = "UIPicker Tactics";
/// debug_name de nos entrées : celui de l'essai v1, dont l'entrée est identique
pub const NOM: &str = "UIPicker Tactics v1";
const PREMIERE: &str = "First Team";
const SOURCE: &str = "Tactics";
pub const JEUNES: [&str; 3] = ["Youth Team 1", "Youth Team 2", "Youth Team 3"];
/// chemin de l'équipe première dans l'entrée recopiée (casse ignorée)
const EQUIPE_ADULTE: &str = "human.team";

fn nom(v: &Value) -> &str {
    v.get("debug_name").and_then(Value::as_str).unwrap_or("")
}

fn rid(v: &Value) -> Option<i64> {
    v.get("rid").and_then(Value::as_i64)
}

fn refs(tt: &Value) -> &[Value] {
    tt.get("references").and_then(|r| r.get("RefIds")).and_then(Value::as_list).unwrap_or(&[])
}

fn refs_mut(tt: &mut Value) -> Option<&mut Vec<Value>> {
    tt.get_mut("references")?.get_mut("RefIds")?.as_list_mut()
}

fn menu<'a>(tt: &'a Value, n: &str) -> Option<&'a Value> {
    tt.get("m_submenus")?.as_list()?.iter().find(|s| nom(s) == n)
}

/// Sous-entrées d'un menu : (référence entière, données), dans l'ordre affiché.
fn enfants<'a>(tt: &'a Value, entree: &'a Value) -> Vec<(&'a Value, &'a Value)> {
    let liste = entree.get("ChildList").and_then(Value::as_list).unwrap_or(&[]);
    liste
        .iter()
        .filter_map(rid)
        .filter_map(|i| refs(tt).iter().find(|r| rid(r) == Some(i)))
        .filter_map(|r| r.get("data").map(|d| (r, d)))
        .collect()
}

/// Chemin de l'équipe passée à l'écran par une entrée (argument « team »).
fn equipe(entree: &Value) -> Option<String> {
    let args = entree.get("PropertyValue")?.get("m_openEvent")?.get("m_argumentBindings")?.as_list()?;
    let a = args.iter().find(|a| a.get("name").and_then(Value::as_str).is_some_and(|n| n.eq_ignore_ascii_case("team")))?;
    Some(a.get("path")?.get("m_path")?.as_str()?.to_string()).filter(|s| !s.is_empty())
}

/// human.Team / human.team.X -> `<equipe>` / `<equipe>.X`
fn rechemin(p: &str, equipe: &str) -> String {
    match p.get(..EQUIPE_ADULTE.len()) {
        Some(d) if d.eq_ignore_ascii_case(EQUIPE_ADULTE) => {
            let reste = &p[EQUIPE_ADULTE.len()..];
            if reste.is_empty() || reste.starts_with('.') { format!("{equipe}{reste}") } else { p.to_string() }
        }
        _ => p.to_string(),
    }
}

/// Retire nos entrées ; renvoie leur nombre.
pub fn enlever(tt: &mut Value) -> usize {
    let nos: Vec<i64> =
        refs(tt).iter().filter(|r| r.get("data").is_some_and(|d| nom(d).starts_with(PREFIXE))).filter_map(rid).collect();
    if nos.is_empty() {
        return 0;
    }
    let a_nous = |v: &Value| rid(v).is_some_and(|i| nos.contains(&i));
    if let Some(l) = refs_mut(tt) {
        l.retain(|r| !a_nous(r));
    }
    for s in tt.get_mut("m_submenus").and_then(Value::as_list_mut).into_iter().flatten() {
        if let Some(l) = s.get_mut("ChildList").and_then(Value::as_list_mut) {
            l.retain(|c| !a_nous(c));
        }
    }
    nos.len()
}

/// Copie de l'entrée « Tactics » pour l'équipe du menu dont `modele` est la 1re entrée.
fn copie(source: &Value, modele: &Value, equipe: &str, rid: i64) -> Option<Value> {
    let mut r = source.clone();
    r.set("rid", Value::Int(rid));
    let d = r.get_mut("data")?;
    d.set("debug_name", Value::from(NOM));
    let pv = d.get_mut("PropertyValue")?;
    for a in pv.get_mut("m_openEvent")?.get_mut("m_argumentBindings")?.as_list_mut()? {
        let p = a.get_mut("path")?;
        let neuf = rechemin(p.get("m_path")?.as_str()?, equipe);
        p.set("m_path", Value::from(neuf.as_str()));
    }
    pv.get_mut("m_objectUniqueIDBindingPath")?.set("m_path", Value::from(format!("{equipe}.UniqueId").as_str()));
    let conditions = modele.get("PropertyValue")?.get("m_conditionGates").cloned().unwrap_or(Value::List(vec![]));
    pv.set("m_conditionGates", conditions);
    Some(r)
}

/// Pose nos entrées (les anciennes d'abord retirées). Erreur si rien n'a pu être posé.
pub fn ajouter(tt: &mut Value) -> Result<Vec<String>> {
    enlever(tt);
    let source = menu(tt, PREMIERE)
        .and_then(|p| enfants(tt, p).into_iter().find(|(_, d)| nom(d) == SOURCE))
        .map(|(r, _)| r.clone())
        .ok_or_else(|| Error(format!("{DONNEES} : « {SOURCE} » introuvable dans « {PREMIERE} »")))?;
    let mut msgs = Vec::new();
    let mut posees = 0;
    for j in JEUNES {
        let Some(entree) = menu(tt, j) else {
            msgs.push(format!("{j} : introuvable, sauté"));
            continue;
        };
        let sous = enfants(tt, entree);
        // une version de FM qui l'aurait déjà : ne pas la mettre en double
        if sous.iter().any(|(_, d)| nom(d) == SOURCE) {
            msgs.push(format!("{j} : Tactiques déjà proposé par FM, sauté"));
            continue;
        }
        let modele = sous.first().map_or(entree, |(_, d)| *d);
        let neuf = refs(tt).iter().filter_map(rid).max().unwrap_or(0) + 1;
        let Some(r) = equipe(modele).and_then(|e| copie(&source, modele, &e, neuf)) else {
            msgs.push(format!("{j} : équipe introuvable, sauté"));
            continue;
        };
        let mut lien = Value::map();
        lien.set("rid", Value::Int(neuf));
        let liste = tt
            .get_mut("m_submenus")
            .and_then(Value::as_list_mut)
            .and_then(|l| l.iter_mut().find(|s| nom(s) == j))
            .and_then(|s| s.get_mut("ChildList"))
            .and_then(Value::as_list_mut)
            .ok_or_else(|| Error(format!("{DONNEES} : menu « {j} » sans liste (introuvable)")))?;
        liste.insert(liste.len().min(1), lien);
        refs_mut(tt).ok_or_else(|| Error(format!("{DONNEES} : références introuvables")))?.push(r);
        posees += 1;
        msgs.push(format!("{j} : Tactiques ajouté"));
    }
    if posees == 0 {
        return Err(Error(format!("{DONNEES} : {}", msgs.join(" ; "))));
    }
    Ok(msgs)
}

/// Pose nos entrées dans le bundle ouvert ; `false` = déjà en place (rien écrit).
pub fn appliquer(a: &mut Atelier) -> Result<bool> {
    let pid = a.par_nom(DONNEES).ok_or_else(|| Error(format!("données {DONNEES} introuvables")))?;
    let avant = a.lire(pid)?;
    let mut tt = avant.clone();
    ajouter(&mut tt)?;
    if tt == avant {
        return Ok(false);
    }
    a.poser(pid, tt);
    Ok(true)
}

/// Retire nos entrées (et celles de l'essai) ; `false` = rien à retirer.
pub fn retirer(a: &mut Atelier) -> Result<bool> {
    let Some(pid) = a.par_nom(DONNEES) else { return Ok(false) };
    let mut tt = a.lire(pid)?;
    if enlever(&mut tt) == 0 {
        return Ok(false);
    }
    a.poser(pid, tt);
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::rechemin;

    #[test]
    fn chemins_de_l_equipe() {
        assert_eq!(rechemin("human.Team", "x.Y"), "x.Y");
        assert_eq!(rechemin("human.team.Tactic", "x.Y"), "x.Y.Tactic");
        assert_eq!(rechemin("human.teamcontainer.Z", "x.Y"), "human.teamcontainer.Z");
        assert_eq!(rechemin("const.True", "x.Y"), "const.True");
    }
}
