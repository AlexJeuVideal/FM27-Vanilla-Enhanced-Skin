//! Mode Moneyball : grille de la fiche joueur (Vue d'ensemble) imposée (port de `moneyball/mb_grille.py` v1 ; le
//! joueur, 2026-12-12 : « la fiche joueur doit TOUJOURS être la même » ; un testeur gardait le polygone de FM).
//!
//! - ui-tileslayouts, compositions de `PlayerReportOverviewCompositionSet` : chaque place garde ses descriptions
//!   jusqu'à la 1re sans règle de visibilité (celles posées par le skin), configs en Type 1 (« bloc », pas de ⌄),
//!   `m_compositionVersion` = REPERE (périme les dispositions gardées par FM, sert de repère).
//! - Grille de `PlayerReport` (modèles du jeu) : `IsCustomisable` 0 + drapeau 1 (non personnalisable).
//! - Retrait : compositions de FM (sauvegarde) remises ; l'app relance fiche_ordre_tuiles (qui les recalcule
//!   depuis l'original), au lieu du fichier d'état du Python. IsCustomisable d'origine.

use std::collections::{HashMap, HashSet};

use crate::notes::Atelier;
use crate::typetree::Result;
use crate::value::Value;

pub const VERSION: i64 = 1;
const REPERE: i64 = 100 + VERSION;
const ENSEMBLE: &str = "PlayerReportOverviewCompositionSet";
const ECRAN: &str = "PlayerReport";
const CHAMPS: [&str; 2] = ["m_configDescriptions", "m_gridElementConfigs"];
const MONOBEHAVIOUR: i32 = 114;

fn version(tt: &Value) -> i64 {
    tt.get("m_compositionVersion").and_then(Value::as_i64).unwrap_or(0)
}

fn marquee(tt: &Value) -> bool {
    (100..200).contains(&version(tt))
}

fn pptr_local(v: &Value) -> Option<i64> {
    (v.get("m_FileID").and_then(Value::as_i64).unwrap_or(0) == 0).then(|| v.get("m_PathID").and_then(Value::as_i64)).flatten()
}

/// (path_id de l'ensemble, path_id de ses compositions)
pub fn ensemble(a: &Atelier) -> Result<Option<(i64, Vec<i64>)>> {
    for (pid, nom) in a.noms() {
        if nom != ENSEMBLE {
            continue;
        }
        let tt = a.lire(pid)?;
        let mut comps = Vec::new();
        let vals = tt.get("m_gridBreakpointCompositionData").and_then(|d| d.get("m_values")).and_then(Value::as_list);
        for e in vals.unwrap_or(&[]) {
            for r in e.get("m_value").and_then(Value::as_list).unwrap_or(&[]) {
                if let Some(p) = pptr_local(r) {
                    if a.classe_de(p).is_some() && !comps.contains(&p) {
                        comps.push(p);
                    }
                }
            }
        }
        return Ok(Some((pid, comps)));
    }
    Ok(None)
}

/// {path_id: ID} des descriptions de tuiles du bundle
fn ids_descriptions(a: &Atelier) -> HashMap<i64, String> {
    let mut out = HashMap::new();
    for pid in a.paths() {
        if a.classe_de(pid) != Some(MONOBEHAVIOUR) {
            continue;
        }
        if let Ok(tt) = a.lire(pid) {
            if let Some(id) = tt.get("<ID>k__BackingField").and_then(Value::as_str) {
                out.insert(pid, id.to_string());
            }
        }
    }
    out
}

fn est_grille(d: &Value, pid_ensemble: i64) -> bool {
    d.get("IsCustomisable").is_some()
        && d.get("Bindings")
            .and_then(|b| b.get("m_gridCompositionSet"))
            .and_then(|s| s.get("m_PathID"))
            .and_then(Value::as_i64)
            == Some(pid_ensemble)
}

fn grille_ecran(tt: &Value, pid_ensemble: i64) -> Option<&Value> {
    tt.get("references")?.get("RefIds")?.as_list()?.iter().filter_map(|r| r.get("data")).find(|d| est_grille(d, pid_ensemble))
}

fn grille_ecran_mut(tt: &mut Value, pid_ensemble: i64) -> Option<&mut Value> {
    tt.get_mut("references")?
        .get_mut("RefIds")?
        .as_list_mut()?
        .iter_mut()
        .filter_map(|r| r.get_mut("data"))
        .find(|d| est_grille(d, pid_ensemble))
}

/// ID des tuiles qui ont une vraie règle de visibilité (fonction vide = toujours visible)
fn avec_regle(d: &Value, out: &mut HashSet<String>) {
    match d {
        Value::Map(kv) => {
            for (k, v) in kv {
                if k == "m_gridElementVisiblityFunctions" {
                    for e in v.as_list().unwrap_or(&[]) {
                        let guid = e
                            .get("m_itemB")
                            .and_then(|b| b.get("m_target"))
                            .and_then(|t| t.get("m_guid"))
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        if !guid.is_empty() {
                            if let Some(a) = e.get("m_itemA").and_then(Value::as_str) {
                                out.insert(a.to_string());
                            }
                        }
                    }
                }
                avec_regle(v, out);
            }
        }
        Value::List(l) => l.iter().for_each(|x| avec_regle(x, out)),
        _ => {}
    }
}

/// (indice de l'atelier, path_id) du modèle PlayerReport qui porte la grille de l'ensemble, et ses règles
fn trouver_ecran(ateliers: &[Atelier], pid_ensemble: i64) -> Result<Option<(usize, i64, HashSet<String>)>> {
    for (i, a) in ateliers.iter().enumerate() {
        for (pid, nom) in a.noms() {
            if nom != ECRAN {
                continue;
            }
            let tt = a.lire(pid)?;
            if let Some(d) = grille_ecran(&tt, pid_ensemble) {
                let mut regles = HashSet::new();
                avec_regle(d, &mut regles);
                return Ok(Some((i, pid, regles)));
            }
        }
    }
    Ok(None)
}

/// place c : descriptions jusqu'à la 1re sans règle, leurs configs en Type 1 ; texte du choix
fn imposer(c: &mut Value, ids: &HashMap<i64, String>, regles: &HashSet<String>) -> String {
    let mut garde: Vec<Value> = Vec::new();
    for d in c.get("m_configDescriptions").and_then(Value::as_list).unwrap_or(&[]) {
        garde.push(d.clone());
        let cle = pptr_local(d).and_then(|p| ids.get(&p));
        if !cle.is_some_and(|k| regles.contains(k)) {
            break;
        }
    }
    let mut confs: Vec<Value> = c
        .get("m_gridElementConfigs")
        .and_then(Value::as_list)
        .unwrap_or(&[])
        .iter()
        .filter(|g| g.get("Description").is_some_and(|d| garde.iter().any(|x| x.egal_py(d))))
        .cloned()
        .collect();
    for g in confs.iter_mut() {
        g.set("Type", Value::Int(1));
    }
    let texte: Vec<String> =
        garde.iter().map(|d| pptr_local(d).and_then(|p| ids.get(&p)).cloned().unwrap_or_else(|| "?".into())).collect();
    c.set("m_configDescriptions", Value::List(garde));
    c.set("m_gridElementConfigs", Value::List(confs));
    texte.join("/")
}

fn nom(tt: &Value) -> String {
    tt.get("m_Name").and_then(Value::as_str).unwrap_or("").to_string()
}

/// compositions de FM (sauvegarde) par nom
fn compositions_fm(orig: &Atelier) -> Result<HashMap<String, Value>> {
    let mut out = HashMap::new();
    if let Some((_, comps)) = ensemble(orig)? {
        for p in comps {
            let tt = orig.lire(p)?;
            out.insert(nom(&tt), tt);
        }
    }
    Ok(out)
}

/// remet les champs des places et la version de la composition de FM
fn rendre(tt: &mut Value, fm: &Value) {
    tt.set("m_compositionVersion", Value::Int(version(fm)));
    let places: HashMap<String, Value> = fm
        .get("m_gridComponents")
        .and_then(Value::as_list)
        .unwrap_or(&[])
        .iter()
        .filter_map(|c| c.get("m_elementID").and_then(Value::as_str).map(|id| (id.to_string(), c.clone())))
        .collect();
    if let Some(comps) = tt.get_mut("m_gridComponents").and_then(Value::as_list_mut) {
        for c in comps.iter_mut() {
            let id = c.get("m_elementID").and_then(Value::as_str).unwrap_or("").to_string();
            if let Some(p) = places.get(&id) {
                for k in CHAMPS {
                    if let Some(v) = p.get(k) {
                        c.set(k, v.clone());
                    }
                }
            }
        }
    }
}

/// Pose (ou retire) la grille imposée. `tuiles` / `orig_tuiles` : ui-tileslayouts (en cours / sauvegarde) ;
/// `ateliers` : bundles des modèles (PlayerReport). Rend (tuiles changé, messages).
pub fn executer(
    tuiles: &mut Atelier,
    orig_tuiles: &Atelier,
    ateliers: &mut [Atelier],
    originaux: &[Option<Atelier>],
    retirer: bool,
) -> Result<(bool, Vec<String>)> {
    let Some((pid_ens, comps)) = ensemble(tuiles)? else {
        return Ok((false, vec![format!("{ENSEMBLE} introuvable (renommé par une mise à jour ?), grille de la fiche laissée au choix")]));
    };
    let Some((i_ecran, pid_ecran, regles)) = trouver_ecran(ateliers, pid_ens)? else {
        return Ok((false, vec![format!("{ECRAN} : grille introuvable (le jeu a changé ?), grille de la fiche laissée au choix")]));
    };
    let mut msgs = Vec::new();
    let mut change = false;
    let fm = compositions_fm(orig_tuiles)?;
    let ids = if retirer { HashMap::new() } else { ids_descriptions(tuiles) };
    for p in comps {
        let mut tt = tuiles.lire(p)?;
        let n = nom(&tt);
        if retirer {
            if !marquee(&tt) {
                continue;
            }
            let Some(f) = fm.get(&n) else { continue };
            rendre(&mut tt, f);
            msgs.push(format!("{n} : rendue au choix (composition de FM, fiche_ordre_tuiles la refait)"));
        } else {
            if version(&tt) == REPERE {
                continue;
            }
            if marquee(&tt) {
                let Some(f) = fm.get(&n) else { continue };
                rendre(&mut tt, f);
            }
            let mut faits = Vec::new();
            if let Some(cs) = tt.get_mut("m_gridComponents").and_then(Value::as_list_mut) {
                for c in cs.iter_mut() {
                    let id = c.get("m_elementID").and_then(Value::as_str).unwrap_or("").to_string();
                    faits.push(format!("{id}={}", imposer(c, &ids, &regles)));
                }
            }
            tt.set("m_compositionVersion", Value::Int(REPERE));
            msgs.push(format!("{n} : {}", faits.join(" | ")));
        }
        tuiles.poser(p, tt);
        change = true;
    }
    // grille de PlayerReport : non personnalisable (0, drapeau 1) ou d'origine
    let mut tt = ateliers[i_ecran].lire(pid_ecran)?;
    let voulu = if retirer {
        let o = originaux.get(i_ecran).and_then(Option::as_ref).and_then(|a| a.lire(pid_ecran).ok());
        let d_o = o.as_ref().and_then(|o| grille_ecran(o, pid_ens));
        let g = |k: &str| d_o.and_then(|d| d.get(k)).and_then(Value::as_i64).unwrap_or(0);
        (g("IsCustomisable"), g("IsCustomisable_UxmlAttributeFlags"))
    } else {
        (0, 1)
    };
    if let Some(d) = grille_ecran_mut(&mut tt, pid_ens) {
        let actuel = (
            d.get("IsCustomisable").and_then(Value::as_i64).unwrap_or(0),
            d.get("IsCustomisable_UxmlAttributeFlags").and_then(Value::as_i64).unwrap_or(0),
        );
        if actuel != voulu {
            d.set("IsCustomisable", Value::Int(voulu.0));
            d.set("IsCustomisable_UxmlAttributeFlags", Value::Int(voulu.1));
            ateliers[i_ecran].poser(pid_ecran, tt);
            msgs.push(format!(
                "{ECRAN} : grille de la fiche {}",
                if voulu.1 == 0 { "personnalisable (d'origine)" } else { "non personnalisable (IsCustomisable 0)" }
            ));
        }
    }
    Ok((change, msgs))
}
