//! Transferts d'un pays ou d'un continent (et leurs blocs des Infos) : cases à cocher et Ctrl + clic, comme l'effectif
//! (essai Python essai_selection_transferts v1, validé par le joueur le 2026-12-30). FM : SelectionMode 0 ici, 3 dans l'effectif.

use super::*;

const MODELE: &str = "TransferBlockMainFrame";
const CLASSE: &str = "uipicker-selection-transferts-v1";
/// la nôtre et celle de l'essai Python
const PREFIXES: [&str; 2] = ["uipicker-selection-transferts-v", "uipicker-essai-selection-transferts-v"];
/// SI.UI.VirtualisedList.SelectionModes
const AUCUNE: i64 = 0;
const PLUSIEURS: i64 = 3;

fn regler(c: &Contexte, activer: bool) -> Result<Pose> {
    let mut o = c.actuel(MODELE)?;
    let r = premier(&o.t, None, |r| o.t.nom(r) == "table" && typ(&o.t, r).ends_with("StreamedTable")).ok_or_else(|| absent(format!("{MODELE} : #table")))?;
    let avant = o.t.classes(r);
    let mut classes: Vec<String> = avant.iter().filter(|x| !PREFIXES.iter().any(|p| x.starts_with(p))).cloned().collect();
    if activer {
        classes.push(CLASSE.into());
    }
    if classes == avant {
        return Ok((true, vec![], vec![]));
    }
    o.t.set_classes(r, classes);
    sd_set(&mut o.t, r, "SelectionMode", Value::Int(if activer { PLUSIEURS } else { AUCUNE }));
    let msg = if activer { "Transferts : sélection de plusieurs joueurs" } else { "Transferts : sélection remise comme FM" };
    Ok((true, vec![msg.into()], ecrire(o, None)?))
}

pub const ECRAN: Ecran = Ecran {
    nom: "selection_transferts",
    parent: None,
    appliquer: |c| regler(c, true),
    retirer: |c, _| regler(c, false),
    bundles: &[],
    autres: None,
};
