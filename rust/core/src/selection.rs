//! Briques communes des écrans (nées de `selection_top50`, abandonnée le 2026-12-30).

use crate::modele::Modele;
use crate::typetree::{Error, Result};
use crate::value::Value;

pub type Ecrit = (usize, i64, Value);

fn sd_set(t: &mut Modele, r: i64, k: &str, v: Value) {
    if let Some(sd) = t.sd_mut(r) {
        sd.set(k, v);
    }
}

/// `elements.plain` : VisualElement vide (copie superficielle), nom et classes
pub(crate) fn plain(t: &mut Modele, parent: i64, index: usize, classes: &[String], nom: &str) -> Result<i64> {
    let mut modele = None;
    if let Some(racine) = t.racine() {
        let mut pile = vec![racine];
        while let Some(r) = pile.pop() {
            if t.type_name(r) == "UnityEngine.UIElements.VisualElement"
                && t.template_alias(r).is_empty()
                && t.elem(r).and_then(|e| e.get("m_SerializedData")).is_some()
            {
                modele = Some(r);
                break;
            }
            let enfants = t.enfants(r);
            for &e in enfants.iter().rev() {
                pile.push(e);
            }
        }
    }
    let modele = modele.ok_or_else(|| Error("aucun VisualElement modèle".into()))?;
    let v = t.cloner_simple(modele, parent, Some(index))?;
    sd_set(t, v, "name", Value::from(nom));
    t.set_classes(v, classes.to_vec());
    Ok(v)
}
