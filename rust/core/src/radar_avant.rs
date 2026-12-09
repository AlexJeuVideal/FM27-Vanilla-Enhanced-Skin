//! FM 27.2 a sorti le radar des attributs (FMSpiderChart) de `PlayerAttributesLargeBlock` dans son propre modèle
//! (`PlayerAttributesSpiderChart`, 2 instances : colonne Polygone et colonne étendue) et changé les largeurs des
//! colonnes. Le skin (fiche, infobulle, rapport, en-têtes, Guru) est réglé sur l'ancien bloc : `deplier` le remet à
//! l'identique d'avant la MAJ (mêmes éléments, classes, styles intégrés et 7 réglages de colonnes), à l'ouverture
//! par `Lecture::ouvrir`. Sans instance du modèle radar (jeu d'avant, ou déjà déplié) : rien.

use crate::staff::{Lecture, Ouvert};
use crate::typetree::Result;
use crate::value::Value;

pub const BLOC: &str = "PlayerAttributesLargeBlock";
const MODELE_RADAR: &str = "PlayerAttributesSpiderChart";
const COLONNE: &str = "AttributeSpiderChart";
const ETENDUE: &str = "AttributeSpiderChartExpanded";
const TRAIT: &str = "layout-divider-solid-vertical-3";
/// Classes d'avant (FM 27.1) des conteneurs du radar (colonne Polygone et colonne étendue).
const CLASSES_COLONNE: [&str; 6] = [
    "column-direction-normal",
    "margin-right-global-gap-large",
    "align-items-center",
    "justify-content-center",
    "flex-grow-class",
    "align-self-stretch",
];
const CLASSES_RADAR: [&str; 4] =
    ["fmspiderchartlarge", "data_display-graph-spider-graph-labelled--tile-x-large", "justify-content-end", "attributespiderchartplayerreport"];
const CLASSES_TRAIT: [&str; 2] = ["margin-horizontal-global-gap-large", "margin-bottom-global-gap-regular"];
const LARGEUR_ETENDUE: f64 = 400.0;
/// Réglages d'avant de l'ExpandableContentElement : (taille, marge, priorité) par enfant.
const COLONNES: [(f64, f64, i64); 7] =
    [(380.0, 0.0, 0), (1.0, 24.0, 0), (860.0, 0.0, 0), (1.0, 24.0, 0), (295.0, 0.0, 1), (1.0, 24.0, 0), (400.0, 0.0, 0)];

fn premier(o: &Ouvert, depuis: Option<i64>, pred: impl Fn(i64) -> bool) -> Option<i64> {
    o.t.parcours(depuis).into_iter().find(|&r| pred(r))
}

fn styler_radar(o: &mut Ouvert, r: i64) -> Result<()> {
    o.t.set_classes(r, CLASSES_RADAR.iter().map(|s| s.to_string()).collect());
    if let Some(sd) = o.t.sd_mut(r) {
        sd.set("name", Value::from(""));
        sd.set("name_UxmlAttributeFlags", Value::Int(0));
    }
    o.f.styler(
        &mut o.t,
        r,
        &[("align-self", Value::from("center")), ("flex-grow", Value::Float(1.0)), ("align-content", Value::from("stretch"))],
    )
}

/// Remet l'ancien radar dans le bloc ouvert ; `true` si quelque chose a changé.
pub fn deplier(l: &Lecture, o: &mut Ouvert) -> Result<bool> {
    let instances: Vec<i64> = o.t.parcours(None).into_iter().filter(|&r| o.t.template_alias(r) == MODELE_RADAR).collect();
    if instances.is_empty() {
        return Ok(false);
    }
    let Some(src) = l.ouvrir(MODELE_RADAR, true)? else { return Ok(false) };
    let Some(chart) = src.t.parcours(None).into_iter().find(|&r| src.t.type_name(r).ends_with("FMSpiderChart")) else {
        return Ok(false);
    };
    let Some(exp) = premier(o, None, |r| o.t.type_name(r).ends_with("ExpandableContentElement")) else { return Ok(false) };
    let etendue = premier(o, None, |r| o.t.nom(r) == ETENDUE);
    for inst in instances {
        let Some(parent) = o.t.parent_de(inst) else { continue };
        let pos = o.t.enfants(parent).iter().position(|&c| c == inst);
        o.t.retirer(inst);
        let hote = if Some(parent) == etendue {
            // colonne étendue : le radar directement dedans
            parent
        } else {
            // colonne Polygone (dans l'aiguillage) : VisualElement #AttributeSpiderChart > radar
            let cl: Vec<&str> = CLASSES_COLONNE.to_vec();
            o.t.creer_element_simple(parent, pos, &cl, COLONNE)?
        };
        let at = if hote == parent { pos } else { Some(0) };
        let r = o.t.cloner_externe(&src.t, chart, hote, at)?;
        o.t.retirer_styles(r);
        styler_radar(o, r)?;
    }
    if let Some(et) = etendue {
        // trait vertical sorti de la colonne étendue, juste avant elle (comme avant)
        if let Some(tr) = premier(o, Some(et), |r| o.t.nom(r) == TRAIT) {
            let pos = o.t.enfants(exp).iter().position(|&c| c == et);
            o.t.deplacer(tr, exp, pos)?;
            o.t.set_classes(tr, CLASSES_TRAIT.iter().map(|s| s.to_string()).collect());
            if let Some(e) = o.t.elem_mut(tr) {
                e.set("m_RuleIndex", Value::Int(-1));
            }
            o.f.styler(&mut o.t, tr, &[("align-self", Value::from("stretch"))])?;
        }
        o.t.set_classes(et, CLASSES_COLONNE.iter().map(|s| s.to_string()).collect());
        if let Some(e) = o.t.elem_mut(et) {
            e.set("m_RuleIndex", Value::Int(-1));
        }
        o.f.styler(&mut o.t, et, &[("min-width", Value::Float(LARGEUR_ETENDUE))])?;
    }
    if let Some(sets) = o.t.sd_mut(exp).and_then(|d| d.get_mut("Settings")).and_then(|s| s.get_mut("m_settings")).and_then(Value::as_list_mut) {
        if let Some(modele) = sets.first().cloned() {
            sets.clear();
            for (taille, marge, prio) in COLONNES {
                let mut s = modele.clone();
                s.set("PredefinedSize", Value::Float(taille));
                s.set("Margin", Value::Float(marge));
                s.set("Priority", Value::Int(prio));
                s.set("UsePredefinedOnly", Value::Int(0));
                sets.push(s);
            }
        }
    }
    Ok(true)
}
