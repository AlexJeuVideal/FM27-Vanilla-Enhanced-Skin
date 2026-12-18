//! Entraînement : camembert de compréhension tactique par séance (port de `entrainement/comprehension_seances.py`, v1) ; v2 :
//! cases de la Vue d'ensemble sans relais `team` (elles reçoivent déjà l'équipe affichée ; le redéfinir en human.team
//! remettait les entraînements de l'équipe première dans ceux de la réserve et des jeunes).
//!
//! Le camembert de compréhension tactique actuelle de l'équipe (celui de l'écran Efficacité tactique) au bout à droite
//! de chaque séance tactique : liste des séances (TrainingCategoryRadioButton, onglet Compréhension tactique), blocs de
//! Nouveau programme, et avec l'option `comprehension_seances_vue` = oui les cases de la Vue d'ensemble.
//! Relais `team` = human.team (BindingRemapper typé Team) > relais de la tuile Efficacité tactique > liste des domaines
//! (WrappedObjectList) ; cellule = modèle libre PlayerFitnessCell réécrit (copie de TacticalEffectivenessKeyFactorCell)
//! qui ne garde que le domaine de la séance.

use crate::club_page_bas::premier;
use crate::modele::{octets, Modele};
use crate::pastilles::{egal, visible_model};
use crate::pouces::{liste_octets, Ecrit};
use crate::staff::{Lecture, Ouvert};
use crate::typetree::{Error, Result};
use crate::uiargs::{arg_type, build_args, parse_args, write_varint};
use crate::value::Value;

pub const MARQUEUR: &str = "comprehension_seances";
pub const OPTION: &str = "comprehension_seances_vue";
const MODELE: &str = "TrainingCategoryRadioButton";
const SOURCE_RELAIS: &str = "TacticalEffectivenessUnderstandingBreakdown";
const SOURCE_TUILE: &str = "TacticalEffectivenessTile_4x4";
const SOURCE_LISTE: &str = "TrainingSessionDetails";
const CELLULE_LIBRE: &str = "PlayerFitnessCell";
const GUID_CELLULE: &str = "b6f948e6e6a405b4aa10b011b821c0c4";
const LISTE_DOMAINES: &str = "effectiveness.TacticalUnderstanding.TacticalAreasKeyFactors";
const MODELE_PLANNING: &str = "Training_TrainingSession_Any_Flex_Edit_Custom";
const MODELES_VUE: [&str; 3] = [
    "Training_TrainingSession_Any_MaxRes",
    "Training_TrainingSession_Any_StandardRes",
    "Training_TrainingSession_Any_Flex",
];
const MODELES_ESSAI: [&str; 1] = ["Training_TrainingSession_Any_Flex_Edit_Session"];
const PREFIXES: [&str; 2] = ["UIPickerComprehension", "UIPickerEssaiComprehension"];
const NOM: &str = "UIPickerComprehension-v2";
const CLASSE: &str = "uipicker-comprehension-v2";
const TYPE_EQUIPE: i64 = 1145176088;
const CATEGORIE_TACTIQUE: i32 = 0;

fn notre(n: &str) -> bool {
    PREFIXES.iter().any(|p| n.starts_with(p))
}

fn nos_elements(t: &Modele) -> Vec<i64> {
    t.parcours(None).into_iter().filter(|&r| notre(&t.nom(r))).collect()
}

fn hauts(t: &Modele) -> Vec<i64> {
    nos_elements(t).into_iter().filter(|&r| t.parent_de(r).map_or(true, |p| !notre(&t.nom(p)))).collect()
}

fn sd_set(t: &mut Modele, r: i64, k: &str, v: Value) {
    if let Some(sd) = t.sd_mut(r) {
        sd.set(k, v);
    }
}

fn regle_vide(t: &mut Modele, r: i64) {
    if let Some(e) = t.elem_mut(r) {
        e.set("m_RuleIndex", Value::Int(-1));
    }
}

fn ajouter_classes(t: &mut Modele, r: i64, cls: &[&str]) {
    let mut c = t.classes(r);
    c.extend(cls.iter().map(|x| x.to_string()));
    t.set_classes(r, c);
}

/// nom + classes (hors uipicker-) + `classes` + CLASSE
fn marquer(t: &mut Modele, r: i64, nom: &str, classes: &[&str]) {
    sd_set(t, r, "name", Value::from(nom));
    let mut c: Vec<String> = t.classes(r).into_iter().filter(|x| !x.starts_with("uipicker-")).collect();
    c.extend(classes.iter().map(|x| x.to_string()));
    c.push(CLASSE.into());
    t.set_classes(r, c);
}

fn chemin_arg(p: &str) -> Vec<u8> {
    let mut v = vec![1u8];
    v.extend(write_varint(p.len() as u64));
    v.extend_from_slice(p.as_bytes());
    v
}

fn map(paires: Vec<(&str, Value)>) -> Value {
    let mut d = Value::map();
    for (k, v) in paires {
        d.set(k, v);
    }
    d
}

/// sources lues une fois : BindingRemapper typé équipe, liaisons de la tuile, liste des domaines, SIVisible de FM
struct Sources {
    relais: (Modele, i64),
    tuile: Vec<Value>,
    liste: (Modele, i64),
    vis: (Modele, i64),
}

fn sources(l: &Lecture) -> Result<std::result::Result<Sources, String>> {
    let relais = l.ouvrir(SOURCE_RELAIS, false)?.and_then(|o| {
        let r = premier(&o.t, None, |s, r| {
            s.type_name(r).ends_with("BindingRemapper")
                && s.sd(r).and_then(|d| d.get("Mappings")).and_then(Value::as_list).is_some_and(|ms| {
                    ms.iter().any(|m| m.get("type").and_then(|t| t.get("id")).and_then(Value::as_i64) == Some(TYPE_EQUIPE))
                })
        })?;
        Some((o.t, r))
    });
    let Some(relais) = relais else {
        return Ok(Err(format!("{SOURCE_RELAIS} : BindingRemapper typé équipe introuvable")));
    };
    let tuile = l.ouvrir(SOURCE_TUILE, false)?.and_then(|o| {
        o.t.toutes_refs()
            .filter(|x| x.get("type").and_then(|t| t.get("class")).and_then(Value::as_str).is_some_and(|c| c.starts_with("BindingRemapperComponent")))
            .filter_map(|x| x.get("data").and_then(|d| d.get("Mappings")).and_then(Value::as_list))
            .find(|ms| ms.iter().any(|m| m.get("from").and_then(Value::as_str) == Some("tactic")))
            .map(|ms| ms.to_vec())
    });
    let Some(tuile) = tuile.filter(|ms| !ms.is_empty()) else {
        return Ok(Err(format!("{SOURCE_TUILE} : relais de la tuile introuvable")));
    };
    let liste = l.ouvrir(SOURCE_LISTE, false)?.and_then(|o| {
        let r = premier(&o.t, None, |s, r| s.nom(r) == "tactical-focus-list")?;
        Some((o.t, r))
    });
    let Some(liste) = liste else {
        return Ok(Err(format!("{SOURCE_LISTE} : liste #tactical-focus-list introuvable")));
    };
    let Some(vis) = visible_model(l)? else {
        return Ok(Err("SIVisible (BindIntToVisible) de FM introuvable".into()));
    };
    Ok(Ok(Sources { relais, tuile, liste, vis }))
}

#[allow(clippy::too_many_arguments)]
fn relais(t: &mut Modele, s: &(Modele, i64), parent: i64, index: Option<usize>, nom: &str, de: &str, vers: &str, typ: i64) -> Result<i64> {
    let r = t.cloner_externe(&s.0, s.1, parent, index)?;
    for c in t.enfants(r) {
        t.retirer(c);
    }
    if let Some(sd) = t.sd_mut(r) {
        let mut m = sd.get("Mappings").and_then(Value::as_list).and_then(|l| l.first()).cloned().unwrap_or(Value::map());
        m.set("from", Value::from(de));
        m.set("to", map(vec![("m_path", Value::from(vers))]));
        m.set("type", map(vec![("id", Value::Int(typ))]));
        sd.set("Mappings", Value::List(vec![m]));
    }
    t.set_classes(r, vec![]);
    regle_vide(t, r);
    marquer(t, r, nom, &["row-direction-normal"]);
    Ok(r)
}

fn relais_tuile(t: &mut Modele, s: &Sources, parent: i64, index: Option<usize>, nom: &str) -> Result<i64> {
    let r = relais(t, &s.relais, parent, index, nom, "x", "x", 0)?;
    sd_set(t, r, "Mappings", Value::List(s.tuile.clone()));
    Ok(r)
}

fn liste_camemberts(t: &mut Modele, s: &Sources, parent: i64, nom: &str) -> Result<i64> {
    let r = t.cloner_externe(&s.liste.0, s.liste.1, parent, None)?;
    for c in t.enfants(r) {
        t.retirer(c);
    }
    if let Some(sd) = t.sd_mut(r) {
        if let Some(var) = sd
            .get_mut("VisualFuncBinding")
            .and_then(|b| b.get_mut("m_inputs"))
            .and_then(|x| x.get_mut("m_variable"))
        {
            let raw = var.get("m_argumentBytes").and_then(octets).unwrap_or_default();
            let mut args = parse_args(&raw)?;
            for a in args.iter_mut() {
                let (ty, j) = arg_type(a)?;
                if ty.starts_with("SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]") {
                    let mut n = a[..j].to_vec();
                    n.extend_from_slice(&chemin_arg(LISTE_DOMAINES));
                    *a = n;
                }
            }
            var.set("m_argumentBytes", liste_octets(&build_args(&args)));
        }
        if let Some(it) = sd.get_mut("ItemTemplate") {
            it.set("m_AssetGUID", Value::from(GUID_CELLULE));
        }
        sd.set("ItemParamName", Value::from("factor"));
    }
    regle_vide(t, r);
    t.set_classes(r, vec![]);
    marquer(t, r, nom, &["row-direction-normal"]);
    Ok(r)
}

fn nouveau_visible(t: &mut Modele, vis: &(Modele, i64), parent: i64, index: Option<usize>, nom: &str, liaison: Value, classes: &[&str]) -> Result<i64> {
    let v = t.cloner_externe(&vis.0, vis.1, parent, index)?;
    for c in t.enfants(v) {
        t.retirer(c);
    }
    t.retirer_styles(v);
    sd_set(t, v, "name", Value::from(nom));
    sd_set(t, v, "Binding", liaison);
    t.set_classes(v, classes.iter().map(|c| c.to_string()).collect());
    Ok(v)
}

fn finir(mut o: Ouvert, ecrits: &mut Vec<Ecrit>) {
    o.t.finir();
    if o.f.modifiee {
        ecrits.push((o.i, o.f.path_id, o.f.valeur));
    }
    ecrits.push((o.i, o.pid, o.t.vers_value()));
}

/// réécrit le modèle libre CELLULE_LIBRE (camembert + infobulle de FM, seulement le domaine de la séance)
fn cellule(l: &Lecture, s: &Sources, ecrits: &mut Vec<Ecrit>) -> Result<Option<String>> {
    let Some(mut o) = l.ouvrir(CELLULE_LIBRE, false)? else {
        return Ok(Some(format!("{CELLULE_LIBRE} / TacticalEffectivenessKeyFactorCell introuvable")));
    };
    let Some(k) = l.ouvrir("TacticalEffectivenessKeyFactorCell", false)? else {
        return Ok(Some(format!("{CELLULE_LIBRE} / TacticalEffectivenessKeyFactorCell introuvable")));
    };
    if o.t.parcours(None).into_iter().any(|r| o.t.nom(r).starts_with(NOM)) {
        return Ok(None);
    }
    let t = &mut o.t;
    let racine = t.racine().ok_or_else(|| Error(format!("{CELLULE_LIBRE} sans racine")))?;
    for c in t.enfants(racine) {
        t.retirer(c);
    }
    let kracine = k.t.racine().ok_or_else(|| Error("TacticalEffectivenessKeyFactorCell sans racine".into()))?;
    let Some(&kr) = k.t.enfants(kracine).first() else {
        return Ok(Some(format!("{CELLULE_LIBRE} / TacticalEffectivenessKeyFactorCell introuvable")));
    };
    let r = t.cloner_externe(&k.t, kr, racine, None)?;
    t.copier_usings(&k.t, kr);
    for x in t.parcours(Some(r)) {
        if t.elem(x).is_some_and(|e| e.get("m_RuleIndex").is_some()) {
            regle_vide(t, x);
        }
    }
    sd_set(t, r, "name", Value::from(format!("{NOM}-cellule")));
    // paramètres « item » (liste) / « event » (blocs), facultatifs
    let comps: Vec<i64> = t
        .sd(r)
        .and_then(|d| d.get("m_components"))
        .and_then(Value::as_list)
        .map(|l| l.iter().filter_map(|c| c.get("rid").and_then(Value::as_i64)).collect())
        .unwrap_or_default();
    for c in comps {
        if !t.type_ref(c).is_some_and(|x| x.starts_with("BindingExpectComponent")) {
            continue;
        }
        let Some(ps) = t.reference_mut(c).and_then(|x| x.get_mut("data")).and_then(|d| d.get_mut("Parameters")).and_then(Value::as_list_mut)
        else {
            continue;
        };
        for nom_p in ["item", "event"] {
            if ps.iter().any(|p| p.get("name").and_then(Value::as_str) == Some(nom_p)) {
                continue;
            }
            let Some(mut p) = ps.last().cloned() else { continue };
            p.set("name", Value::from(nom_p));
            p.set("type", map(vec![("id", Value::Int(0))]));
            p.set("isOptional", Value::Int(1));
            p.set(
                "defaultValue",
                map(vec![
                    ("m_kind", Value::Int(1)),
                    ("Path", map(vec![("m_path", Value::from("const.NullRef"))])),
                    ("m_scopeValue", map(vec![("m_serializedData", Value::from(""))])),
                ]),
            );
            ps.push(p);
        }
    }
    let enfants = t.enfants(r);
    let debut = enfants.iter().position(|&c| t.type_ref(c) != Some("UxmlObjectAsset")).unwrap_or(enfants.len());
    let contenu: Vec<i64> = enfants[debut..].to_vec();
    ajouter_classes(t, r, &["justify-content-center"]);
    for (chemin, quoi) in [("item.PropertyValue", "ligne"), ("event.SessionType", "bloc")] {
        for n in 0..8 {
            let v1 = nouveau_visible(t, &s.vis, r, None, &format!("{NOM}-{quoi}-{n}"), egal(&s.vis, chemin, n)?, &["justify-content-center"])?;
            let v2 = nouveau_visible(
                t,
                &s.vis,
                v1,
                Some(0),
                &format!("{NOM}-domaine-{}", n + 13),
                egal(&s.vis, "factor.Type", n + 13)?,
                &["justify-content-center"],
            )?;
            for &c in &contenu {
                t.cloner(c, v2, None)?;
            }
        }
    }
    for c in contenu {
        t.retirer(c);
    }
    finir(o, ecrits);
    Ok(None)
}

fn retirer_cellule(l: &Lecture, ecrits: &mut Vec<Ecrit>) -> Result<Option<String>> {
    let Some(o) = l.ouvrir(CELLULE_LIBRE, false)? else { return Ok(None) };
    if nos_elements(&o.t).is_empty() {
        return Ok(None);
    }
    let Some(orig) = l.original(o.i, o.pid) else {
        return Ok(Some(format!("{CELLULE_LIBRE} : pas d'original, laissé tel quel")));
    };
    ecrits.push((o.i, o.pid, orig));
    Ok(Some(format!("{CELLULE_LIBRE} : modèle d'origine remis")))
}

fn retirer_bloc(l: &Lecture, modele: &str, ecrits: &mut Vec<Ecrit>) -> Result<Option<String>> {
    let Some(mut o) = l.ouvrir(modele, false)? else { return Ok(None) };
    let rs = hauts(&o.t);
    if rs.is_empty() {
        return Ok(None);
    }
    for r in rs {
        o.t.retirer(r);
    }
    finir(o, ecrits);
    Ok(Some(format!("{modele} : camembert retiré")))
}

/// `relais_equipe` : `team` = human.team ; non = l'équipe que la case reçoit
fn bloc_camembert(l: &Lecture, s: &Sources, modele: &str, relais_equipe: bool, ecrits: &mut Vec<Ecrit>) -> Result<String> {
    let Some(mut o) = l.ouvrir(modele, false)? else { return Ok(format!("{modele} introuvable")) };
    if o.t.parcours(None).into_iter().any(|r| o.t.nom(r).starts_with(NOM)) {
        return Ok(format!("{modele} : déjà appliqué"));
    }
    let t = &mut o.t;
    for r in hauts(t) {
        t.retirer(r);
    }
    let nom = premier(t, None, |t, r| t.nom(r) == "Name");
    let Some((nom, ligne)) = nom.and_then(|n| t.parent_de(n).map(|p| (n, p))) else {
        return Ok(format!("{modele} : #Name ou relais introuvable"));
    };
    let i = t.enfants(ligne).iter().position(|&c| c == nom).unwrap_or(0) + 1;
    let mut rs = Vec::new();
    let r2 = if relais_equipe {
        let r1 = relais(t, &s.relais, ligne, Some(i), &format!("{NOM}-bloc-relais-equipe"), "team", "human.team", TYPE_EQUIPE)?;
        rs.push(r1);
        relais_tuile(t, s, r1, None, &format!("{NOM}-bloc-relais-tuile"))?
    } else {
        relais_tuile(t, s, ligne, Some(i), &format!("{NOM}-bloc-relais-tuile"))?
    };
    rs.push(r2);
    let lc = liste_camemberts(t, s, r2, &format!("{NOM}-bloc-camemberts"))?;
    for x in rs {
        ajouter_classes(t, x, &["align-items-center", "flex-no-shrink-class", "flex-grow-class", "justify-content-end"]);
    }
    ajouter_classes(t, lc, &["align-items-center", "flex-no-shrink-class"]);
    finir(o, ecrits);
    Ok(format!("{modele} : camembert posé"))
}

fn liste_seances(l: &Lecture, s: &Sources, ecrits: &mut Vec<Ecrit>) -> Result<String> {
    let Some(mut o) = l.ouvrir(MODELE, false)? else { return Ok(format!("{MODELE} introuvable")) };
    let anciens = nos_elements(&o.t);
    if !anciens.is_empty() && anciens.iter().all(|&r| o.t.nom(r).starts_with(NOM)) {
        return Ok(format!("{MODELE} : déjà appliqué"));
    }
    let t = &mut o.t;
    for r in hauts(t) {
        t.retirer(r);
    }
    let src = premier(t, None, |t, r| {
        t.type_name(r).ends_with("SIText") && t.liaison(r, "TextBinding").as_deref() == Some("item.DisplayValue") && !notre(&t.nom(r))
    });
    let Some((src, ligne)) = src.and_then(|n| t.parent_de(n).map(|p| (n, p))) else {
        return Ok(format!("{MODELE} : texte item.DisplayValue introuvable"));
    };
    let pos = t.enfants(ligne).iter().position(|&c| c == src).unwrap_or(0) + 1;
    let r1 = relais(t, &s.relais, ligne, Some(pos), &format!("{NOM}-relais-equipe"), "team", "human.team", TYPE_EQUIPE)?;
    let r2 = relais_tuile(t, s, r1, None, &format!("{NOM}-relais-tuile"))?;
    for x in [r1, r2] {
        ajouter_classes(t, x, &["flex-grow-class", "justify-content-end", "align-items-center"]);
    }
    let onglet = nouveau_visible(
        t,
        &s.vis,
        r2,
        None,
        &format!("{NOM}-onglet-tactique"),
        egal(&s.vis, "trainingsessioncategory", CATEGORIE_TACTIQUE)?,
        &["row-direction-normal", "align-items-center", CLASSE],
    )?;
    let lc = liste_camemberts(t, s, onglet, &format!("{NOM}-camemberts"))?;
    ajouter_classes(t, lc, &["align-items-center"]);
    finir(o, ecrits);
    Ok(format!("{MODELE} : camemberts posés (onglet Compréhension tactique)"))
}

/// `l` = bundles VTA (global, gameworld). (ok, messages, écrits)
pub fn appliquer(l: &Lecture, avec_vue: bool) -> Result<(bool, Vec<String>, Vec<Ecrit>)> {
    let mut ecrits = Vec::new();
    let mut msgs = Vec::new();
    for m in MODELES_ESSAI {
        msgs.extend(retirer_bloc(l, m, &mut ecrits)?);
    }
    let s = match sources(l)? {
        Ok(s) => s,
        Err(m) => return Ok((false, vec![m], vec![])),
    };
    if let Some(m) = cellule(l, &s, &mut ecrits)? {
        return Ok((false, vec![format!("{m} : rien fait")], vec![]));
    }
    msgs.push(bloc_camembert(l, &s, MODELE_PLANNING, true, &mut ecrits)?);
    for m in MODELES_VUE {
        if avec_vue {
            msgs.push(bloc_camembert(l, &s, m, false, &mut ecrits)?);
        } else {
            msgs.push(retirer_bloc(l, m, &mut ecrits)?.unwrap_or_else(|| format!("{m} : rien (option Vue d'ensemble : non)")));
        }
    }
    msgs.push(liste_seances(l, &s, &mut ecrits)?);
    let echec = msgs.iter().any(|m| m.contains("introuvable"));
    Ok((!echec, msgs, ecrits))
}

pub fn retirer(l: &Lecture) -> Result<(Vec<String>, Vec<Ecrit>)> {
    let mut ecrits = Vec::new();
    let mut msgs: Vec<String> = Vec::new();
    msgs.extend(retirer_cellule(l, &mut ecrits)?);
    for m in std::iter::once(MODELE_PLANNING).chain(MODELES_VUE).chain(MODELES_ESSAI) {
        msgs.extend(retirer_bloc(l, m, &mut ecrits)?);
    }
    if let Some(mut o) = l.ouvrir(MODELE, false)? {
        let rs = hauts(&o.t);
        if !rs.is_empty() {
            for r in rs {
                o.t.retirer(r);
            }
            finir(o, &mut ecrits);
            msgs.push(format!("{MODELE} : camemberts retirés"));
        }
    }
    if msgs.is_empty() {
        msgs.push("rien à retirer".into());
    }
    Ok((msgs, ecrits))
}
