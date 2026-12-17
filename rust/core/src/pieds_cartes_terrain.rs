//! Tactiques : pieds du joueur sur les cartes du terrain (port de `tactiques/pieds_cartes_terrain.py`, v1).
//!
//! Sur chaque carte du terrain des Tactiques : chaussure de FM pied gauche à gauche des étoiles, pied droit à droite,
//! teintée de la couleur FM du niveau du pied (SIStyleSetter + BindAndMapClassStyleToElement sur la table des pieds
//! de FM, puis règles « .<classe FM> > .chaussure { tint } » dans la feuille intégrée, couleurs recopiées de
//! FigmaGeneratedStyles). Travaille sur la carte telle qu'elle est (après `photos_tactiques`, SUIVANTS) : retirer
//! enlève nos éléments et nos règles sur place.

use crate::club_page_bas::premier;
use crate::modele::{octets, Modele};
use crate::notes::Atelier;
use crate::pouces::{liste_octets, Ecrit};
use crate::staff::{Lecture, Ouvert};
use crate::styles::Feuille;
use crate::typetree::{Error, Result};
use crate::uiargs::{arg_type, build_args, parse_args, write_varint};
use crate::value::Value;

pub const MARQUEUR: &str = "pieds_cartes_terrain";
pub const STYLES_BUNDLE: &str = "ui-styles_assets_default.bundle";
const FEUILLE_FM: &str = "FigmaGeneratedStyles";
const COTE_IMAGE: f64 = 16.0;
const RAPPROCHER: f64 = 1.0;
const RETOURNER: &str = "left";
const CIBLES: [(&str, &str); 3] = [
    ("TacticsPositionCombined", "position.Player"),
    ("PositionIndicatorDetails", "position.Player"),
    ("PositionIndicatorDetailsTouch", "position.Player"),
];
const ECHELLE: i64 = 327681;
const PREFIXE: &str = "UIPickerPiedsCartes";
const NOM: &str = "UIPickerPiedsCartes-v1";
const CLASSE: &str = "uipicker-pieds-cartes-v1";
const CHAUSSURE: &str = "uipicker-pieds-cartes-chaussure";
const ESSAI: (&str, &str) = ("UIPickerEssaiPieds", "uipicker-essai-pieds-chaussure");
const IMAGE_FM: &str = "game-concepts-shoes";
const TABLE: &[u8] = b" 106526b643a418c4c8e20bbdcd5ca56d\x01\x00\x01\x00";
const COLONNE: &str = "StyleClass";
const NIVEAUX: [&str; 6] = ["very-high", "high", "above-average", "below-average", "low", "very-low"];
const CLASSE_FM: &str = "data_display-graphs-stepper-step_indicator-type-checked-size-small-";
const SOURCE_SETTER: (&str, &str) = ("ScoutingReportBlock_Large", "GradeBackgroundColour");
const FONCTION: &str = "ccad53b4192c2ed41ad18bae0726dbe4";
const TEINTE: i64 = 196610;
const FOND: i64 = 458752;
const PIEDS: [(&str, &str); 2] = [("left", ".Footedness.LeftFootedness"), ("right", ".Footedness.RightFootedness")];

/// couleur d'un niveau : [(type, valeur)] (valeur de table, ou index brut hors tables)
pub type Couleurs = Vec<(String, Vec<(i64, Value)>)>;

fn table_de(typ: i64) -> Option<&'static str> {
    match typ {
        2 => Some("floats"),
        3 => Some("dimensions"),
        4 => Some("colors"),
        7 | 8 | 9 => Some("strings"),
        _ => None,
    }
}

fn texte(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

fn i(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(0)
}

fn liste<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k).and_then(Value::as_list).unwrap_or(&[])
}

/// background-color des 6 classes de pied de FM (FigmaGeneratedStyles du bundle des styles), dans l'ordre NIVEAUX
pub fn couleurs_fm(a: &Atelier) -> Result<Option<Couleurs>> {
    let Some(pid) = a.noms().into_iter().find(|(p, n)| n == FEUILLE_FM && a.classe_de(*p) == Some(114)).map(|(p, _)| p)
    else {
        return Ok(None);
    };
    let sh = a.lire(pid)?;
    let mut out: Vec<(String, Vec<(i64, Value)>)> = Vec::new();
    for rule in liste(&sh, "m_Rules") {
        for cs in liste(rule, "m_ComplexSelectors") {
            let sel = liste(cs, "m_Selectors");
            if sel.len() != 1 || liste(&sel[0], "m_Parts").len() != 1 {
                continue;
            }
            let v = texte(&liste(&sel[0], "m_Parts")[0], "m_Value");
            let Some(niveau) = v.strip_prefix(CLASSE_FM).filter(|n| NIVEAUX.contains(n)) else { continue };
            let Some(p) = liste(rule, "m_Properties").iter().find(|p| i(p, "m_Id") == FOND) else { continue };
            let mut vals = Vec::new();
            for x in liste(p, "m_Values") {
                let (ty, idx) = (i(x, "m_ValueType"), i(x, "valueIndex"));
                let val = match table_de(ty) {
                    Some(t) => liste(&sh, t).get(idx as usize).cloned().unwrap_or(Value::None),
                    None => Value::Int(idx),
                };
                vals.push((ty, val));
            }
            match out.iter_mut().find(|(n, _)| n == niveau) {
                Some(e) => e.1 = vals,
                None => out.push((niveau.to_string(), vals)),
            }
        }
    }
    if out.len() != NIVEAUX.len() {
        return Ok(None);
    }
    Ok(Some(NIVEAUX.iter().filter_map(|n| out.iter().find(|(x, _)| x == n).cloned()).collect()))
}

/// index d'une valeur dans sa table de la feuille (ajoutée si absente) ; hors tables : la valeur brute
fn index_table(sh: &mut Value, typ: i64, v: &Value) -> i64 {
    let Some(t) = table_de(typ) else { return v.as_i64().unwrap_or(0) };
    if sh.get(t).is_none() {
        sh.set(t, Value::List(vec![]));
    }
    let Some(l) = sh.get_mut(t).and_then(Value::as_list_mut) else { return 0 };
    if let Some(p) = l.iter().position(|x| x == v) {
        return p as i64;
    }
    l.push(v.clone());
    l.len() as i64 - 1
}

fn map(paires: Vec<(&str, Value)>) -> Value {
    let mut d = Value::map();
    for (k, v) in paires {
        d.set(k, v);
    }
    d
}

/// « .<classe FM du niveau> > .chaussure { -unity-background-image-tint-color: <couleur FM> } »
fn regle_teinte(f: &mut Feuille, niveau: &str, vals: &[(i64, Value)]) -> Result<()> {
    let sh = &mut f.valeur;
    let valeurs: Vec<Value> = vals
        .iter()
        .map(|(ty, v)| {
            let idx = index_table(sh, *ty, v);
            map(vec![("m_ValueType", Value::Int(*ty)), ("valueIndex", Value::Int(idx))])
        })
        .collect();
    let regles = sh.get_mut("m_Rules").and_then(Value::as_list_mut).ok_or_else(|| Error("feuille sans m_Rules".into()))?;
    let idx = regles.len() as i64;
    let partie = |v: &str| map(vec![("m_Value", Value::from(v)), ("m_Type", Value::Int(3))]);
    let selecteurs = vec![
        map(vec![("m_Parts", Value::List(vec![partie(&format!("{CLASSE_FM}{niveau}"))])), ("m_PreviousRelationship", Value::Int(0))]),
        map(vec![("m_Parts", Value::List(vec![partie(CHAUSSURE)])), ("m_PreviousRelationship", Value::Int(1))]),
    ];
    let complexe = map(vec![
        ("m_Specificity", Value::Int(20)),
        ("m_Selectors", Value::List(selecteurs)),
        ("ruleIndex", Value::Int(idx)),
    ]);
    let prop = map(vec![
        ("m_Id", Value::Int(TEINTE)),
        ("m_CustomName", Value::from("")),
        ("m_Line", Value::Int(-1)),
        ("m_Values", Value::List(valeurs)),
    ]);
    regles.push(map(vec![
        ("m_ComplexSelectors", Value::List(vec![complexe])),
        ("line", Value::Int(-1)),
        ("m_Properties", Value::List(vec![prop])),
    ]));
    f.modifiee = true;
    Ok(())
}

fn selecteur_a(rule: &Value, classes: &[&str]) -> bool {
    liste(rule, "m_ComplexSelectors").iter().any(|cs| {
        liste(cs, "m_Selectors")
            .iter()
            .any(|s| liste(s, "m_Parts").iter().any(|p| classes.contains(&texte(p, "m_Value").as_str())))
    })
}

/// nos règles (et celles de l'essai) vidées sur place (numéros des autres inchangés)
fn retirer_regles(f: &mut Feuille) {
    let Some(regles) = f.valeur.get_mut("m_Rules").and_then(Value::as_list_mut) else { return };
    let mut change = false;
    for rule in regles.iter_mut() {
        if selecteur_a(rule, &[CHAUSSURE, ESSAI.1]) {
            rule.set("m_ComplexSelectors", Value::List(vec![]));
            rule.set("m_Properties", Value::List(vec![]));
            change = true;
        }
    }
    if change {
        f.modifiee = true;
    }
}

fn a_nos_regles(f: &Feuille) -> bool {
    liste(&f.valeur, "m_Rules").iter().any(|r| selecteur_a(r, &[CHAUSSURE]))
}

fn nos(t: &Modele) -> Vec<i64> {
    t.parcours(None)
        .into_iter()
        .filter(|&r| {
            let n = t.nom(r);
            n.starts_with(PREFIXE) || n.starts_with(ESSAI.0)
        })
        .collect()
}

fn haut(t: &Modele, r: i64) -> bool {
    t.parent_de(r).map_or(true, |p| {
        let n = t.nom(p);
        !(n.starts_with(PREFIXE) || n.starts_with(ESSAI.0))
    })
}

/// nos éléments (et ceux de l'essai) et nos règles enlevés ; la rangée des étoiles garde son style
fn enlever(o: &mut Ouvert) -> bool {
    let hauts: Vec<i64> = nos(&o.t).into_iter().filter(|&r| haut(&o.t, r)).collect();
    for &r in &hauts {
        o.t.retirer(r);
    }
    retirer_regles(&mut o.f);
    !hauts.is_empty()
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

fn chemin_arg(p: &str) -> Vec<u8> {
    let mut v = vec![1u8];
    v.extend(write_varint(p.len() as u64));
    v.extend_from_slice(p.as_bytes());
    v
}

fn pct(v: f64) -> Value {
    map(vec![("unit", Value::Int(2)), ("value", Value::Float(v))])
}

fn taille() -> Vec<(&'static str, Value)> {
    vec![
        ("width", Value::Float(COTE_IMAGE)),
        ("height", Value::Float(COTE_IMAGE)),
        ("min-width", Value::Float(COTE_IMAGE)),
        ("min-height", Value::Float(COTE_IMAGE)),
        ("max-width", Value::Float(COTE_IMAGE)),
        ("max-height", Value::Float(COTE_IMAGE)),
        ("flex-shrink", Value::Float(0.0)),
    ]
}

/// `arbre.make_visible` (index facultatif) : SIVisible visible si `chemin` est vrai / non nul
fn make_visible(t: &mut Modele, modele: i64, parent: i64, index: Option<usize>, chemin: &str, nom: &str, classes: &[&str]) -> Result<i64> {
    let v = t.cloner_simple(modele, parent, index)?;
    let mut vf = t
        .sd(v)
        .and_then(|d| d.get("Binding"))
        .and_then(|b| b.get("m_visualFunction"))
        .cloned()
        .ok_or_else(|| Error("SIVisible sans liaison".into()))?;
    if let Some(x) = vf.get_mut("m_target") {
        x.set("m_guid", Value::from(""));
    }
    if let Some(x) = vf.get_mut("m_inputs").and_then(|i| i.get_mut("m_variable")) {
        x.set("m_argumentBytes", Value::List(vec![]));
    }
    let direct = map(vec![("Path", map(vec![("m_path", Value::from(chemin))])), ("Nullable", Value::Int(0))]);
    let vide_var = || map(vec![("m_variable", map(vec![("m_argumentBytes", Value::List(vec![]))]))]);
    sd_set(t, v, "name", Value::from(nom));
    sd_set(t, v, "Binding", map(vec![("m_kind", Value::Int(1)), ("m_direct", direct), ("m_visualFunction", vf)]));
    sd_set(
        t,
        v,
        "BindFunction",
        map(vec![("m_target", map(vec![("m_guid", Value::from(""))])), ("m_inputs", vide_var()), ("m_outputs", vide_var())]),
    );
    sd_set(t, v, "InvertDirectBinding", Value::Int(0));
    sd_set(t, v, "StyleClassToApplyOnVisible", Value::from(""));
    t.set_classes(v, classes.iter().map(|c| c.to_string()).collect());
    Ok(v)
}

/// `elements.plain` : VisualElement vide (copie du premier VisualElement simple du modèle)
fn plain(t: &mut Modele, parent: i64, classes: &[&str], nom: &str) -> Result<i64> {
    let modele = premier(t, None, |t, r| {
        t.type_name(r) == "UnityEngine.UIElements.VisualElement"
            && t.template_alias(r).is_empty()
            && t.elem(r).and_then(|e| e.get("m_SerializedData")).is_some()
    })
    .ok_or_else(|| Error("VisualElement modèle introuvable".into()))?;
    let v = t.cloner_simple(modele, parent, None)?;
    sd_set(t, v, "name", Value::from(nom));
    t.set_classes(v, classes.iter().map(|c| c.to_string()).collect());
    Ok(v)
}

fn source_setter(l: &Lecture) -> Result<Option<(Modele, i64)>> {
    let Some(o) = l.ouvrir(SOURCE_SETTER.0, false)? else { return Ok(None) };
    let r = premier(&o.t, None, |s, r| {
        s.nom(r) == SOURCE_SETTER.1
            && s.sd(r)
                .and_then(|d| d.get("BindFunction"))
                .and_then(|b| b.get("m_target"))
                .and_then(|x| x.get("m_guid"))
                .and_then(Value::as_str)
                == Some(FONCTION)
    });
    Ok(r.map(|r| (o.t, r)))
}

fn poser(o: &mut Ouvert, setter: &(Modele, i64), chemin: &str, couleurs: &Couleurs) -> Result<String> {
    let t = &mut o.t;
    let etoiles = premier(t, None, |t, r| t.nom(r) == "Stars");
    let fond = etoiles.and_then(|e| premier(t, None, |t, r| t.nom(r) == "BackgroundColour" && t.parent_de(r) == Some(e)));
    let vis_modele = premier(t, None, |t, r| {
        t.type_name(r).ends_with("SIVisible") && t.sd(r).and_then(|d| d.get("Binding")).is_some_and(|b| matches!(b, Value::Map(_)))
    });
    let (Some(etoiles), Some(fond), Some(vis_modele)) = (etoiles, fond, vis_modele) else {
        return Ok("rangée des étoiles (#Stars > #BackgroundColour, un enfant) introuvable".into());
    };
    if t.enfants(fond).len() != 1 {
        return Ok("rangée des étoiles (#Stars > #BackgroundColour, un enfant) introuvable".into());
    }
    let milieu = t.enfants(fond)[0];
    let f = &mut o.f;
    f.styler(
        t,
        fond,
        &[
            ("flex-direction", Value::from("row")),
            ("justify-content", Value::from("center")),
            ("overflow", Value::from("visible")),
        ],
    )?;
    f.styler(t, milieu, &[("flex-grow", Value::Float(0.0)), ("flex-shrink", Value::Float(0.0))])?;
    f.styler(t, etoiles, &[("overflow", Value::from("visible"))])?;
    let feuille = Value::List(vec![map(vec![("m_FileID", Value::Int(0)), ("m_PathID", Value::Int(f.path_id))])]);
    for (cote, liaison) in PIEDS {
        let index = if cote == "left" { Some(0) } else { None };
        let vis = make_visible(t, vis_modele, fond, index, chemin, &format!("{NOM}-{cote}"), &[CLASSE])?;
        sd_set(t, vis, "name_UxmlAttributeFlags", Value::Int(1));
        regle_vide(t, vis);
        if let Some(e) = t.elem_mut(vis) {
            e.set("m_Stylesheets", feuille.clone());
        }
        f.styler(
            t,
            vis,
            &[
                ("flex-grow", Value::Float(1.0)),
                ("flex-shrink", Value::Float(1.0)),
                ("flex-basis", Value::Float(0.0)),
                ("min-width", Value::Float(0.0)),
                ("align-self", Value::from("stretch")),
                ("overflow", Value::from("visible")),
            ],
        )?;
        // SIStyleSetter de FM : classe du niveau du pied (table des pieds de FM)
        let st = t.cloner_externe(&setter.0, setter.1, vis, None)?;
        for c in t.enfants(st) {
            t.retirer(c);
        }
        sd_set(t, st, "name", Value::from(format!("{NOM}-{cote}-couleur")));
        t.set_classes(st, vec![]);
        regle_vide(t, st);
        if let Some(var) = t
            .sd_mut(st)
            .and_then(|d| d.get_mut("BindFunction"))
            .and_then(|b| b.get_mut("m_inputs"))
            .and_then(|x| x.get_mut("m_variable"))
        {
            let raw = var.get("m_argumentBytes").and_then(octets).unwrap_or_default();
            let mut args = parse_args(&raw)?;
            for a in args.iter_mut() {
                let (ty, j) = arg_type(a)?;
                let val: Option<Vec<u8>> = if ty == "SI.VisualScripting.AssetReferenceVisualArg" {
                    Some(TABLE.to_vec())
                } else if ty == "SI.VisualScripting.StringVisualArg" {
                    Some(chemin_arg(COLONNE))
                } else if ty.starts_with("SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]") {
                    Some(chemin_arg(&format!("{chemin}{liaison}")))
                } else {
                    None
                };
                if let Some(val) = val {
                    let mut n = a[..j].to_vec();
                    n.extend_from_slice(&val);
                    *a = n;
                }
            }
            var.set("m_argumentBytes", liste_octets(&build_args(&args)));
        }
        // la classe FM colore aussi le fond : effacé ; boîte carrée centrée dans la zone (absolue)
        let decal = if cote == "left" { RAPPROCHER } else { -RAPPROCHER };
        let mut css = vec![
            ("background-color", Value::List(vec![Value::Float(0.0); 4])),
            ("position", Value::from("absolute")),
            ("left", pct(50.0)),
            ("top", pct(50.0)),
            ("margin-left", Value::Float(-COTE_IMAGE / 2.0 + decal)),
            ("margin-top", Value::Float(-COTE_IMAGE / 2.0)),
        ];
        css.extend(taille());
        f.styler(t, st, &css)?;
        let ch = plain(t, st, &[IMAGE_FM, CHAUSSURE], &format!("{NOM}-{cote}-chaussure"))?;
        regle_vide(t, ch);
        f.styler(t, ch, &taille())?;
        if cote == RETOURNER {
            let ri = t.elem(ch).and_then(|e| e.get("m_RuleIndex")).and_then(Value::as_i64).unwrap_or(-1);
            let (a, b) = (index_table(&mut f.valeur, 2, &Value::Float(-1.0)), index_table(&mut f.valeur, 2, &Value::Float(1.0)));
            if let Some(props) = f
                .valeur
                .get_mut("m_Rules")
                .and_then(Value::as_list_mut)
                .and_then(|l| l.get_mut(ri as usize))
                .and_then(|r| r.get_mut("m_Properties"))
                .and_then(Value::as_list_mut)
            {
                let v = |x: i64| map(vec![("m_ValueType", Value::Int(2)), ("valueIndex", Value::Int(x))]);
                props.push(map(vec![
                    ("m_Id", Value::Int(ECHELLE)),
                    ("m_CustomName", Value::from("")),
                    ("m_Line", Value::Int(-1)),
                    ("m_Values", Value::List(vec![v(a), v(b)])),
                ]));
            }
        }
    }
    if !a_nos_regles(f) {
        for (niveau, vals) in couleurs {
            regle_teinte(f, niveau, vals)?;
        }
    }
    Ok(format!("chaussures G / D posées dans #Stars ({chemin}.Footedness, couleurs FM)"))
}

fn finir(mut o: Ouvert, ecrits: &mut Vec<Ecrit>) {
    o.t.finir();
    if o.f.modifiee {
        ecrits.push((o.i, o.f.path_id, o.f.valeur));
    }
    ecrits.push((o.i, o.pid, o.t.vers_value()));
}

/// `l` = bundles de modèles ; `styles` = bundle des styles de FM (couleurs des pieds). (ok, messages, écrits)
pub fn appliquer(l: &Lecture, styles: &Atelier) -> Result<(bool, Vec<String>, Vec<Ecrit>)> {
    let (Some(setter), Some(couleurs)) = (source_setter(l)?, couleurs_fm(styles)?) else {
        return Ok((false, vec!["setter ou couleurs de pied de FM introuvables (mise à jour du jeu ?) : rien fait".into()], vec![]));
    };
    let mut msgs = Vec::new();
    let mut ecrits = Vec::new();
    for (modele, chemin) in CIBLES {
        let Some(mut o) = l.ouvrir(modele, false)? else {
            msgs.push(format!("{modele} : introuvable, ignoré"));
            continue;
        };
        let vieux = nos(&o.t);
        if !vieux.is_empty() && vieux.iter().all(|&r| o.t.nom(r).starts_with(NOM)) {
            msgs.push(format!("{modele} : déjà appliqué"));
            continue;
        }
        enlever(&mut o);
        let m = poser(&mut o, &setter, chemin, &couleurs)?;
        msgs.push(format!("{modele} : {m}"));
        if m.contains("introuvable") {
            continue;
        }
        finir(o, &mut ecrits);
    }
    Ok((true, msgs, ecrits))
}

pub fn retirer(l: &Lecture) -> Result<(Vec<String>, Vec<Ecrit>)> {
    let mut msgs = Vec::new();
    let mut ecrits = Vec::new();
    for (modele, _) in CIBLES {
        let Some(mut o) = l.ouvrir(modele, false)? else { continue };
        if enlever(&mut o) {
            msgs.push(format!("{modele} : pieds retirés"));
            finir(o, &mut ecrits);
        }
    }
    if msgs.is_empty() {
        msgs.push("rien à retirer".into());
    }
    Ok((msgs, ecrits))
}
