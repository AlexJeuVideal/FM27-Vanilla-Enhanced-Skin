//! Rapport d'équipe ▾ d'un club ou d'une sélection : entrée « Profondeur de l'effectif » (essai Python essai_rapport_profondeur).
//! Le rapport a cet onglet et son écran existe (TeamReportSquadDepth), mais aucun menu de FM ne l'ouvre : l'entrée « Analyse de
//! l'équipe » est recopiée juste après elle-même. Texte = le titre de l'écran, déjà traduit par FM.

use super::*;

pub const BUNDLES: &[&str] = &["gamemodules_assets_gameworld.bundle"];
const DONNEES: [&str; 2] = ["ClubEntitySubtabs", "NationalTeamEntitySubtabs"];
/// écran de l'entrée recopiée
const SOURCE: &str = "c96dcfb35ffe9974ea5215f25cd54dc3";
/// écran ouvert et son numéro (ui-panelids)
const CIBLE: &str = "73c92a4a9a1881640b63843a7ec91d50";
const CIBLE_UID: i64 = 1222066432;
const TITRE: i64 = 39791;
/// 6e onglet du rapport d'équipe
const ONGLET: &str = "const.Five";
/// préfixe : `club_amical::nettoyer_menus` laisse nos entrées
pub(crate) const PREFIXE: &str = "UIPicker Squad Depth";
const NOM: &str = "UIPicker Squad Depth v1";

fn refs(tt: &Value) -> &[Value] {
    va(tt, &["references", "RefIds"]).and_then(Value::as_list).unwrap_or(&[])
}

fn a_nous(tt: &Value) -> bool {
    refs(tt).iter().any(|r| va(r, &["data", "debug_name"]).and_then(Value::as_str).is_some_and(|n| n.starts_with(PREFIXE)))
}

/// l'entrée ajoutée dans les menus d'origine
fn ajouter(mut tt: Value) -> Result<Value> {
    let rid_de = |x: &Value| x.get("rid").and_then(Value::as_i64);
    let par_rid: HashMap<i64, Value> = refs(&tt).iter().filter_map(|r| Some((rid_de(r)?, r.clone()))).collect();
    let ecran = |x: &Value| -> Option<String> {
        let r = par_rid.get(&rid_de(x)?)?;
        Some(va(r, &["data", "PropertyValue", "m_panelIDRef", "m_AssetGUID"])?.as_str()?.to_string())
    };
    let mut rid = par_rid.keys().max().copied().unwrap_or(0);
    let mut neuves = Vec::new();
    for s in tt.get_mut("m_submenus").and_then(Value::as_list_mut).into_iter().flatten() {
        let Some(enfants) = s.get_mut("ChildList").and_then(Value::as_list_mut) else { continue };
        let Some(i) = enfants.iter().position(|x| ecran(x).as_deref() == Some(SOURCE)) else { continue };
        if enfants.iter().any(|x| ecran(x).as_deref() == Some(CIBLE)) {
            return Err(Error("les menus de FM ont déjà la Profondeur de l'effectif".into()));
        }
        rid += 1;
        let mut r = rid_de(&enfants[i]).and_then(|n| par_rid.get(&n)).cloned().ok_or_else(|| absent("entrée du menu"))?;
        r.set("rid", Value::Int(rid));
        let d = r.get_mut("data").ok_or_else(|| absent("entrée du menu"))?;
        d.set("debug_name", Value::from(NOM));
        let p = d.get_mut("PropertyValue").ok_or_else(|| absent("entrée du menu"))?;
        poser(p, &["m_displayValue", "GameID"], Value::Int(TITRE));
        poser(p, &["m_panelIDRef", "m_AssetGUID"], Value::from(CIBLE));
        poser(p, &["m_openEvent", "m_panelReference", "asset", "m_AssetGUID"], Value::from(CIBLE));
        poser(p, &["m_panelUID"], Value::Int(CIBLE_UID));
        let arguments = va_mut(p, &["m_openEvent", "m_argumentBindings"]).and_then(Value::as_list_mut);
        let onglet = arguments.into_iter().flatten().find(|a| txt(a, "name").eq_ignore_ascii_case("selectedtabindex"));
        poser(onglet.ok_or_else(|| absent("onglet du rapport d'équipe"))?, &["path", "m_path"], Value::from(ONGLET));
        let mut enfant = enfants[i].clone();
        enfant.set("rid", Value::Int(rid));
        enfants.insert(i + 1, enfant);
        neuves.push(r);
    }
    if neuves.is_empty() {
        return Err(absent("menu du rapport d'équipe"));
    }
    va_mut(&mut tt, &["references", "RefIds"]).and_then(Value::as_list_mut).ok_or_else(|| absent("références du menu"))?.extend(neuves);
    Ok(tt)
}

pub fn modeles(_: &Contexte) -> Result<Pose> {
    Ok((true, vec![], vec![]))
}

pub fn retirer(_: &Contexte, _classique: bool) -> Result<Pose> {
    Ok((true, vec![], vec![]))
}

pub fn autres(a: &mut [Atelier], o: &[Option<Atelier>], retirer: bool, _classique: bool) -> Result<Vec<String>> {
    let (a, orig) = (&mut a[0], o[0].as_ref().ok_or_else(|| absent("menus d'origine"))?);
    let (mut msgs, mut voulus) = (Vec::new(), Vec::new());
    for nom in DONNEES {
        let pid = a.par_nom(nom).ok_or_else(|| absent(nom))?;
        let pose = a_nous(&a.lire(pid)?);
        if pose != retirer {
            continue; // déjà dans l'état voulu
        }
        let tt = orig.lire(pid)?;
        if a_nous(&tt) {
            return Err(Error(format!("{nom} : pas de sauvegarde d'origine propre, rien enregistré")));
        }
        msgs.push(format!("{nom} : {}", if retirer { "menu de FM remis" } else { "Profondeur de l'effectif ajoutée" }));
        voulus.push((pid, if retirer { tt } else { ajouter(tt)? }));
    }
    for (pid, tt) in voulus {
        a.poser(pid, tt);
    }
    if msgs.is_empty() && !retirer {
        msgs.push("Profondeur de l'effectif : déjà posée".into());
    }
    Ok(msgs)
}
