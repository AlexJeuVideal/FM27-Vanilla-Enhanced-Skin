//! Fiche staff : Rapports avec les médias puis Réputation sous Personnalité ; infobulle staff : Personnalité,
//! Rapports avec les médias, Réputation sous la liste des postes (port de `staff/staff_fiche.py`).
//!
//! + étoiles de préparateur par atelier sous les attributs (fiche et infobulle), calcul et ordre d'`etoiles_staff`.
//!
//! Appliquer = `elements.appliquer_jobs` ; retirer = modèles d'origine remis (`lancer.retirer_par_restauration`).

use crate::notes::Atelier;
use crate::cellule::typ;
use crate::modele::Modele;
use crate::pouces::{arguments_de, poser_arguments};
use crate::selection::plain;
use crate::staff::{Lecture, Ouvert};
use crate::typetree::Result;
use crate::uiargs::arg_type;
use crate::value::Value;

pub type Ecrit = (usize, i64, Value);

const GROS_BLOC: &str = "PlayerAttributesLargeBlock";
const STAFF: &str = "NonPlayerAttributesBlock";
const STAFF_INFOBULLE: &str = "NonPlayerAttributesBlock_Tooltip";
const VERSION_STAFF_INFOBULLE: &str = "uipicker-staff-infobulle-v3";
const NOM_STAFF_MEDIAS: &str = "UIPickerStaffMedias";
const NOM_STAFF_REPUTATION: &str = "UIPickerStaffReputation";
const NOM_STAFF_BLOC: &str = "UIPickerStaffInfos";
/// étoiles de préparateur : +1 par modif
const NOM_ETOILES: &str = "UIPickerStaffEtoiles-v3";
const PREFIXE_ETOILES: &str = "UIPickerStaffEtoiles";
/// un modèle de FM avec un BindingRemapper
const SRC_RENVOI: &str = "CompetitionStatesLeagueTableStagesCupTieRow_Short";
/// ligne d'attribut de FM (nom traduit + note en couleur) et bulle au survol
const SRC_ATTRIBUT: &str = "NonPlayerAttributeCell";
const SRC_BULLE: &str = "RoleLabelwIcon";

fn named(t: &Modele, nom: &str) -> Vec<i64> {
    t.parcours(None).into_iter().filter(|r| t.nom(*r) == nom).collect()
}

fn premier(t: &Modele, nom: &str) -> Option<i64> {
    t.parcours(None).into_iter().find(|r| t.nom(*r) == nom)
}

fn sd_set(t: &mut Modele, r: i64, k: &str, v: Value) {
    if let Some(sd) = t.sd_mut(r) {
        sd.set(k, v);
    }
}

fn binding(t: &Modele, r: i64) -> Value {
    t.sd(r).and_then(|d| d.get("TextBinding")).cloned().unwrap_or(Value::None)
}

fn sans_marges(t: &Modele, r: i64) -> Vec<String> {
    t.classes(r).into_iter().filter(|c| !c.starts_with("margin-")).collect()
}

/// Sources communes : (gros bloc, cadre Réputation, bloc perso, titre Style médiatique)
struct Sources {
    big: Modele,
    rep_frame: i64,
    personal: Modele,
    media_title: i64,
}

fn sources(l: &Lecture) -> Result<Option<Sources>> {
    let big = l.ouvrir(GROS_BLOC, false)?.map(|o| o.t);
    let personal = l.ouvrir("PersonPersonalBlock", false)?.map(|o| o.t);
    let rep_frame = big.as_ref().and_then(|b| premier(b, "PlayerReputationTextFrame"));
    let media_title = personal.as_ref().and_then(|p| premier(p, "MediaHandlingStyleFrameText"));
    Ok(match (big, rep_frame, personal, media_title) {
        (Some(big), Some(rep_frame), Some(personal), Some(media_title)) => {
            Some(Sources { big, rep_frame, personal, media_title })
        }
        _ => None,
    })
}

/// `staff_rows` : espacements de Personnalité, puis Rapports avec les médias et Réputation à la suite
fn staff_rows(t: &mut Modele, pers: i64, s: &Sources, wrap: bool) -> Result<()> {
    let rep = s.big.enfants(s.rep_frame);
    let (rep_title, rep_value) = (rep[0], rep[1]);
    let parent = t.parent_de(pers).unwrap_or(pers);
    let i = t.enfants(parent).iter().position(|r| *r == pers).unwrap_or(0);
    let mut cl = sans_marges(t, pers);
    cl.push("margin-bottom-global-gap-large".into());
    t.set_classes(pers, cl);
    let head = t.enfants(pers)[0];
    let mut cl = t.classes(head);
    if !cl.iter().any(|c| c == "margin-bottom-global-gap-small") {
        cl.push("margin-bottom-global-gap-small".into());
        t.set_classes(head, cl);
    }
    let media = binding(&s.personal, s.media_title);
    let mut path = Value::map();
    path.set("m_path", Value::from("Person.MediaHandling"));
    let mut direct = Value::map();
    direct.set("Path", path);
    direct.set("Nullable", Value::Int(0));
    let mut valeur_media = Value::map();
    valeur_media.set("m_kind", Value::Int(1));
    valeur_media.set("m_direct", direct);
    valeur_media.set("m_visualFunction", media.get("m_visualFunction").cloned().unwrap_or(Value::None));
    let lignes = [
        (NOM_STAFF_MEDIAS, media.clone(), valeur_media),
        (NOM_STAFF_REPUTATION, binding(&s.big, rep_title), binding(&s.big, rep_value)),
    ];
    for (k, (nm, title_b, value_b)) in lignes.into_iter().enumerate() {
        let new = t.cloner(pers, parent, Some(i + 1 + k))?;
        sd_set(t, new, "name", Value::from(nm));
        let mut cl = sans_marges(t, new);
        if nm != NOM_STAFF_REPUTATION {
            cl.push("margin-bottom-global-gap-large".into());
        }
        t.set_classes(new, cl);
        let kids = t.enfants(new);
        let (head, val) = (kids[0], kids[1]);
        sd_set(t, head, "TextBinding", title_b);
        let mut vb = value_b;
        if vb.get("m_kind").and_then(Value::as_i64) == Some(1) {
            vider_fonction(&mut vb);
        }
        sd_set(t, val, "TextBinding", vb);
    }
    if wrap {
        let rangees: Vec<i64> = t.enfants(parent).into_iter().skip(i).take(3).collect();
        for row in rangees {
            for txt in t.enfants(row).into_iter().take(2) {
                let mut cl: Vec<String> =
                    t.classes(txt).into_iter().filter(|c| c != "content-no-wrap" && c != "content-ellipsis").collect();
                cl.push("content-wrap".into());
                t.set_classes(txt, cl);
            }
        }
    }
    Ok(())
}

fn staff_infos(t: &mut Modele, l: &Lecture) -> Result<Vec<String>> {
    if !named(t, NOM_STAFF_BLOC).is_empty() {
        return Ok(vec![]);
    }
    let anciens: Vec<i64> = named(t, NOM_STAFF_MEDIAS).into_iter().chain(named(t, NOM_STAFF_REPUTATION)).collect();
    let redo = !named(t, NOM_STAFF_MEDIAS).is_empty();
    for r in anciens {
        t.retirer(r);
    }
    let pers = premier(t, "personality");
    let (Some(pers), Some(s)) = (pers, sources(l)?) else {
        return Ok(vec!["Personnalité / Réputation / Style médiatique introuvables, ignoré".into()]);
    };
    let outer = t.parent_de(pers).unwrap_or(pers);
    let i = t.enfants(outer).iter().position(|r| *r == pers).unwrap_or(0);
    let cl = ["column-direction-normal", "align-items-start"].map(String::from);
    let boite = plain(t, outer, i, &cl, NOM_STAFF_BLOC)?;
    t.deplacer(pers, boite, None)?;
    staff_rows(t, pers, &s, false)?;
    Ok(vec![format!(
        "{}Rapports avec les médias + Réputation sous Personnalité",
        if redo { "lignes regroupées : " } else { "" }
    )])
}

fn staff_tooltip(t: &mut Modele, l: &Lecture) -> Result<Vec<String>> {
    let old = named(t, NOM_STAFF_BLOC);
    if old.iter().any(|r| t.classes(*r).iter().any(|c| c == VERSION_STAFF_INFOBULLE)) {
        return Ok(vec![]);
    }
    for r in &old {
        t.retirer(*r);
    }
    let roles = premier(t, "staff-role");
    let div_model = t
        .parcours(None)
        .into_iter()
        .find(|r| t.classes(*r).iter().any(|c| c == "layout-layout-divider-solid-horizontal"));
    let src = l.ouvrir(STAFF, false)?.map(|o| o.t);
    let pers_src = src.as_ref().and_then(|s| premier(s, "personality"));
    let (Some(roles), Some(div_model), Some(src), Some(pers_src), Some(s)) = (roles, div_model, src, pers_src, sources(l)?)
    else {
        return Ok(vec!["liste des postes / trait / Personnalité / Réputation / Style médiatique introuvables, ignoré".into()]);
    };
    let cl = ["column-direction-normal", "align-items-stretch", "align-self-stretch", VERSION_STAFF_INFOBULLE].map(String::from);
    let n = t.enfants(roles).len();
    let boite = plain(t, roles, n, &cl, NOM_STAFF_BLOC)?;
    if let Some(e) = t.elem_mut(boite) {
        e.set("m_RuleIndex", Value::Int(-1));
    }
    let d = t.cloner_simple(div_model, boite, None)?;
    sd_set(t, d, "name", Value::from(""));
    t.set_classes(d, vec!["layout-layout-divider-solid-horizontal".into(), "margin-vertical-global-gap-large".into()]);
    let pers = t.cloner_externe(&src, pers_src, boite, None)?;
    for r in t.parcours(Some(pers)) {
        if let Some(e) = t.elem_mut(r) {
            if e.get("m_RuleIndex").and_then(Value::as_i64).unwrap_or(-1) >= 0 {
                e.set("m_RuleIndex", Value::Int(-1));
            }
        }
    }
    staff_rows(t, pers, &s, true)?;
    Ok(vec![format!(
        "trait + Personnalité + Rapports avec les médias + Réputation sous la liste des postes{}",
        if old.is_empty() { "" } else { " (refait)" }
    )])
}

/// Les 9 ateliers en étoiles sous les attributs, dans l'ordre de l'écran Affectations ; montrés quand la fiche montre les
/// attributs d'entraîneur (condition de FM). Fiche : 3 colonnes de 3 (le Grand n'a qu'environ 70 px de libre), lignes qui
/// s'aèrent s'il y a la place, « i » + calcul au survol. Infobulle : 2 colonnes, sans « i » (pas de bulle dans une bulle).
fn etoiles(o: &mut Ouvert, l: &Lecture, fiche: bool, tx: &dyn Fn(&str, &str) -> String, suffixe: &str) -> Result<Vec<String>> {
    use crate::etoiles_staff::{cellule_libre, etoiles_personne, ATELIERS};
    let nom = format!("{NOM_ETOILES}{suffixe}");
    if premier(&o.t, &nom).is_some() {
        return Ok(vec![]);
    }
    let anciens: Vec<i64> = o.t.parcours(None).into_iter().filter(|r| o.t.nom(*r).starts_with(PREFIXE_ETOILES)).collect();
    for r in anciens {
        o.t.retirer(r);
    }
    let renvoi = l.ouvrir(SRC_RENVOI, false)?.map(|x| x.t);
    let remap = renvoi.as_ref().and_then(|m| m.parcours(None).into_iter().find(|r| typ(m, *r) == "BindingRemapper"));
    let si = premier(&o.t, "coaching-attributes-visible");
    let corps = premier(&o.t, "attributes-container");
    let titre = premier(&o.t, "Header-Mental").and_then(|h| o.t.enfants(h).first().copied());
    let trait_h = o.t.parcours(None).into_iter().find(|r| o.t.classes(*r).iter().any(|c| c == "layout-layout-divider-solid-horizontal"));
    let aide = if fiche { Aide::charger(l, tx)? } else { None };
    let (Some(renvoi), Some(remap), Some(si), Some(corps), Some(titre), Some(trait_h), Some(cellule)) =
        (renvoi, remap, si, corps, titre, trait_h, cellule_libre(l)?)
    else {
        return Ok(vec!["étoiles de préparateur : attributs introuvables, ignoré".into()]);
    };
    let mut msgs = vec!["étoiles de préparateur par atelier sous les attributs".to_string()];
    if fiche && aide.is_none() {
        msgs.push("calcul des étoiles au survol : modèle de FM absent, sans".into());
    }
    let px = |v: i64| Value::Int(v);
    degager(o, corps, fiche)?;
    let parent = o.t.parent_de(corps).unwrap_or(corps);
    let place = o.t.enfants(parent).iter().position(|r| *r == corps).unwrap_or(0) + 1;
    let bloc = o.t.cloner(si, parent, Some(place))?;
    for k in o.t.enfants(bloc) {
        o.t.retirer(k);
    }
    sd_set(&mut o.t, bloc, "name", Value::from(nom.as_str()));
    o.t.set_classes(bloc, vec!["align-self-stretch-class".into()]);
    o.f.styler(&mut o.t, bloc, &[("flex-grow", px(1)), ("flex-shrink", px(0))])?;
    let d = o.t.cloner_simple(trait_h, bloc, None)?;
    sd_set(&mut o.t, d, "name", Value::from(""));
    o.t.set_classes(d, vec!["layout-layout-divider-solid-horizontal".into()]);
    o.f.styler(&mut o.t, d, &[("flex-shrink", px(0)), ("margin-top", px(3)), ("margin-bottom", px(3))])?;
    let deux = boite(&mut o.t, bloc, 1, &["row-direction-normal".to_string()], "")?;
    o.f.styler(&mut o.t, deux, &[("flex-grow", px(1))])?;
    // fiche : attaque / défense / ballon en colonnes (tactique, technique), gardien / physique / CPA sur la 3e ligne
    let colonnes: &[&[usize]] = if fiche { &[&[0, 1, 6], &[2, 3, 7], &[4, 5, 8]] } else { &[&[0, 1, 2, 3, 4], &[5, 6, 7, 8]] };
    let (bas, haut) = if fiche { (20, 28) } else { (22, 22) };
    for (c, rangs) in colonnes.iter().enumerate() {
        let col = boite(&mut o.t, deux, c, &["column-direction-normal".to_string()], "")?;
        o.f.styler(&mut o.t, col, &[("flex-grow", px(1)), ("flex-shrink", px(1)), ("flex-basis", px(0)), ("min-width", px(0))])?;
        for (k, i) in rangs.iter().enumerate() {
            let (_, a, b, numero) = ATELIERS[*i];
            let cl = ["row-direction-normal", "align-items-center", "margin-horizontal-global-gap-regular"].map(String::from);
            let ligne = boite(&mut o.t, col, k, &cl, "")?;
            o.f.styler(&mut o.t, ligne, &[("flex-basis", px(bas)), ("flex-grow", px(1)), ("flex-shrink", px(0)), ("max-height", px(haut))])?;
            let nom = texte(o, titre, ligne, &["body-md", "global-text-primary", "content-no-wrap", "content-ellipsis"])?;
            o.f.styler(&mut o.t, nom, &[("flex-shrink", px(1)), ("flex-grow", px(1)), ("min-width", px(0))])?;
            texte_numero(&mut o.t, nom, numero as i32)?;
            etoiles_personne(&mut o.t, ligne, &cellule, (&renvoi, remap), a, b)?;
            if let Some(aide) = &aide {
                aide.poser(o, ligne, titre, (a, b, numero as i32))?;
            }
        }
    }
    Ok(msgs)
}

/// Place pour les étoiles : « Attributs clé » à gauche sous les postes ; fiche : marges resserrées, liste à sa hauteur ;
/// infobulle : cadre de 7 rangées (voir `grille`) au lieu des 476 px de FM.
fn degager(o: &mut Ouvert, corps: i64, fiche: bool) -> Result<()> {
    let px = |v: i64| Value::Int(v);
    if let (Some(cle), Some(postes)) = (premier(&o.t, "frame-staff"), premier(&o.t, "staff-role")) {
        if o.t.parent_de(cle) != Some(postes) {
            let i = o.t.enfants(postes).iter().position(|r| o.t.nom(*r) == NOM_STAFF_BLOC);
            o.t.deplacer(cle, postes, i)?;
            o.t.set_classes(cle, ["row-direction-normal", "align-items-center"].map(String::from).to_vec());
            if let Some(e) = o.t.elem_mut(cle) {
                e.set("m_RuleIndex", Value::Int(-1));
            }
            o.f.styler(&mut o.t, cle, &[("flex-shrink", px(0)), ("margin-top", px(10)), ("margin-left", px(8))])?;
        }
    }
    if fiche {
        o.f.styler(&mut o.t, corps, &[("flex-grow", px(0)), ("flex-shrink", px(1))])?;
        for (nom, css) in [
            ("Buttons", vec![("margin-bottom", px(6))]),
            ("Header-Coaching", vec![("margin-top", px(5)), ("margin-bottom", px(5))]),
            ("Header-Scouting", vec![("margin-top", px(5)), ("margin-bottom", px(5))]),
            ("Header-Medical", vec![("margin-top", px(5)), ("margin-bottom", px(5))]),
            ("Header-Mental", vec![("margin-top", px(5)), ("margin-bottom", px(5))]),
            ("Header-Knowledge", vec![("margin-top", px(5)), ("margin-bottom", px(5))]),
        ] {
            if let Some(r) = premier(&o.t, nom) {
                o.f.styler(&mut o.t, r, &css)?;
            }
        }
    } else {
        for (nom, mini) in [("main-block", 558), ("staff-attributes", 534)] {
            if let Some(r) = premier(&o.t, nom) {
                o.f.styler(&mut o.t, r, &[("height-auto", px(2)), ("min-height", px(mini))])?;
            }
        }
    }
    // ce qui déborde sans se voir faisait défiler la page ; sur la racine, sans arrondi (sinon bord en escalier)
    if let Some(racine) = o.t.racine().and_then(|r| o.t.enfants(r).first().copied()) {
        o.f.styler(&mut o.t, racine, &[("overflow", Value::from("hidden"))])?;
    }
    Ok(())
}

const GRILLE_FICHE: &str = "NonPlayerReportOverviewGridComposition-Large";
const GRILLE_INFOBULLE: &str = "NonPlayerReportPreviewTooltipGridComposition";
const TUILE_ATTRIBUTS: &str = "NonPlayerAttributesBlockDescription";

/// Fiche : les tuiles du bas prennent les colonnes en trop (Moyen, Petit) ; infobulle : 7 rangées au lieu de 6.
/// Repart toujours de l'origine ; `retirer` = la remet.
pub fn grille(a: &mut Atelier, orig: &Atelier, retirer: bool) -> Result<(bool, Vec<String>)> {
    let fixer = |v: &mut Value, zone: &str, k: &str, n: i64| {
        if let Some(z) = v.get_mut(zone) {
            z.set(k, Value::Int(n));
        }
    };
    let (mut change, mut msgs) = (false, vec![]);
    let noms = orig.noms();
    for nom in [GRILLE_FICHE, GRILLE_INFOBULLE, TUILE_ATTRIBUTS] {
        let Some(pid) = noms.iter().find(|(_, n)| n.as_str() == nom).map(|(p, _)| *p) else {
            msgs.push(format!("{nom} : introuvable (renommé par une mise à jour ?), ignoré"));
            continue;
        };
        let mut v = orig.lire(pid)?;
        let cle = if nom == TUILE_ATTRIBUTS { "<Configurations>k__BackingField" } else { "m_gridComponents" };
        if let Some(l) = v.get_mut(cle).and_then(Value::as_list_mut).filter(|_| !retirer) {
            match nom {
                GRILLE_FICHE => l.iter_mut().skip(1).for_each(|c| fixer(c, "m_maxSize", "x", 100)),
                GRILLE_INFOBULLE => l.iter_mut().for_each(|c| {
                    fixer(c, "m_location", "height", 7);
                    fixer(c, "m_minSize", "y", 7);
                }),
                _ => {
                    // le modèle de l'infobulle, proposé aussi à la nouvelle taille
                    let taille = |c: &&Value, k: &str| c.get("Size").and_then(|s| s.get(k)).and_then(Value::as_i64);
                    if let Some(mut c) = l.iter().find(|c| taille(c, "x") == Some(10) && taille(c, "y") == Some(6)).cloned() {
                        fixer(&mut c, "Size", "y", 7);
                        l.push(c);
                    }
                }
            }
        }
        if !a.lire(pid)?.egal_py(&v) {
            a.poser(pid, v);
            change = true;
        }
    }
    msgs.push(format!("tuiles du bas et hauteur de l'infobulle : {}", if retirer { "d'origine" } else { "en place" }));
    Ok((change, msgs))
}

/// Bulle du calcul : les attributs de l'atelier (nom et note de FM) et leur poids.
pub(crate) struct Aide {
    attribut: Ouvert,
    ligne: i64,
    bulle: Ouvert,
    survol: i64,
    total: String,
}

impl Aide {
    pub(crate) fn charger(l: &Lecture, tx: &dyn Fn(&str, &str) -> String) -> Result<Option<Aide>> {
        let total = tx("Total sur 300 : une demi-étoile tous les 30 points", "Total out of 300: half a star every 30 points");
        let (Some(attribut), Some(bulle)) = (l.ouvrir(SRC_ATTRIBUT, true)?, l.ouvrir(SRC_BULLE, true)?) else { return Ok(None) };
        let ligne = premier(&attribut.t, "container");
        let survol = bulle.t.parcours(None).into_iter().find(|r| typ(&bulle.t, *r) == "Tooltip");
        Ok(ligne.zip(survol).map(|(ligne, survol)| Aide { attribut, ligne, bulle, survol, total }))
    }

    pub(crate) fn poser(&self, o: &mut Ouvert, hote: i64, titre: i64, (a, b, numero): (&str, &str, i32)) -> Result<()> {
        let px = |v: i64| Value::Int(v);
        let n = o.t.enfants(hote).len();
        let i = boite(&mut o.t, hote, n, &["ui-concepts-more-info_small".to_string()], "")?;
        o.f.styler(&mut o.t, i, &[("width", px(12)), ("height", px(12)), ("margin-left", px(6)), ("flex-shrink", px(0))])?;
        // sur toute la ligne : le survol des étoiles ouvre aussi le calcul
        let bulle = o.t.cloner_externe(&self.bulle.t, self.survol, hote, None)?;
        for k in o.t.enfants(bulle) {
            o.t.retirer(k);
        }
        let boite_ = boite(&mut o.t, bulle, 0, &["column-direction-normal".to_string()], "")?;
        o.f.styler(&mut o.t, boite_, &[("width", px(280))])?;
        let t = texte(o, titre, boite_, &["body-md-strong", "global-text-primary"])?;
        texte_numero(&mut o.t, t, numero)?;
        o.f.styler(&mut o.t, t, &[("margin-bottom", px(4))])?;
        let mut poids = if a == b { vec![(a, 9)] } else { vec![(a, 6), (b, 3)] };
        poids.extend([("Motivating", 2), ("Determination", 2), ("Authority", 2)]);
        for (attribut, x) in poids {
            let r = o.t.cloner_externe(&self.attribut.t, self.ligne, boite_, None)?;
            o.f.copier_de(&self.attribut.f, &mut o.t, r)?;
            sd_set(&mut o.t, r, "name", Value::from(""));
            o.f.styler(&mut o.t, r, &[("height", px(24)), ("flex-shrink", px(0))])?;
            for k in o.t.parcours(Some(r)) {
                match typ(&o.t, k) {
                    "SIText" => {
                        if let Some(b) = o.t.sd_mut(k).and_then(|d| d.get_mut("TextBinding")) {
                            crate::ecrans::lier(b, &format!("Person.{attribut}Attribute.Name"));
                        }
                    }
                    "BindingRemapper" => {
                        let m = [("minValue", "PropertyValue"), ("propertyValue", "DisplayString")]
                            .map(|(de, champ)| crate::ecrans::mapping(de, &format!("Person.{attribut}Attribute.{champ}"), 0));
                        sd_set(&mut o.t, k, "Mappings", Value::List(m.to_vec()));
                        o.f.styler(&mut o.t, k, &[("margin-left", px(8))])?;
                    }
                    _ => {}
                }
            }
            // le nom prend la place : note puis poids à droite
            if let Some(nom) = o.t.enfants(r).first().copied() {
                o.f.styler(&mut o.t, nom, &[("flex-grow", px(1)), ("flex-shrink", px(1)), ("min-width", px(0))])?;
            }
            let p = texte(o, titre, r, &["body-sm", "global-text-secondary", "content-no-wrap"])?;
            texte_fixe(&mut o.t, p, &format!("x{x}"));
            o.f.styler(&mut o.t, p, &[("width", px(24)), ("margin-left", px(8)), ("flex-shrink", px(0))])?;
        }
        o.t.copier_usings(&self.attribut.t, self.ligne);
        let bas = texte(o, titre, boite_, &["body-sm", "global-text-secondary", "content-wrap"])?;
        texte_fixe(&mut o.t, bas, &self.total);
        o.f.styler(&mut o.t, bas, &[("margin-top", px(6))])
    }
}

/// SIText à nous, copie de `modele` sans son nom ni sa règle
fn texte(o: &mut Ouvert, modele: i64, parent: i64, classes: &[&str]) -> Result<i64> {
    let x = o.t.cloner(modele, parent, None)?;
    sd_set(&mut o.t, x, "name", Value::from(""));
    o.t.set_classes(x, classes.iter().map(|c| c.to_string()).collect());
    if let Some(e) = o.t.elem_mut(x) {
        e.set("m_RuleIndex", Value::Int(-1));
    }
    Ok(x)
}

fn vider_fonction(b: &mut Value) {
    if let Some(f) = b.get_mut("m_visualFunction") {
        if let Some(x) = f.get_mut("m_target") {
            x.set("m_guid", Value::from(""));
        }
        if let Some(x) = f.get_mut("m_inputs").and_then(|x| x.get_mut("m_variable")) {
            x.set("m_argumentBytes", Value::List(vec![]));
        }
    }
}

fn texte_fixe(t: &mut Modele, r: i64, texte: &str) {
    if let Some(sd) = t.sd_mut(r) {
        crate::ecrans::fixer_texte(sd, texte);
        if let Some(b) = sd.get_mut("TextBinding") {
            vider_fonction(b);
        }
    }
}

/// `plain` sans la règle recopiée du modèle (largeur fixe de l'infobulle)
fn boite(t: &mut Modele, parent: i64, i: usize, cl: &[String], nom: &str) -> Result<i64> {
    let b = plain(t, parent, i, cl, nom)?;
    if let Some(e) = t.elem_mut(b) {
        e.set("m_RuleIndex", Value::Int(-1));
    }
    Ok(b)
}

/// texte du jeu par son numéro, sur une liaison traduite de FM
fn texte_numero(t: &mut Modele, r: i64, numero: i32) -> Result<()> {
    let vf = t.sd_mut(r).and_then(|d| d.get_mut("TextBinding")).and_then(|b| b.get_mut("m_visualFunction"));
    let Some(vf) = vf else { return Ok(()) };
    let mut args = arguments_de(vf)?;
    for a in args.iter_mut() {
        let (ty, j) = arg_type(a)?;
        if ty.ends_with("TranslationID]") {
            a.truncate(j);
            a.extend(numero.to_le_bytes());
            a.extend(b"\x01\x08UIPicker");
        }
    }
    poser_arguments(vf, &args);
    Ok(())
}

/// `appliquer_jobs` : [(modèle, job)] ; un message « introuvable » = rien écrit, aucun message = déjà appliqué.
/// `suffixe` : langue des textes à nous (« » en français), une autre langue = reposé
pub fn appliquer(l: &Lecture, tx: &dyn Fn(&str, &str) -> String, suffixe: &str) -> Result<(bool, Vec<String>, Vec<Ecrit>)> {
    type Job = fn(&mut Modele, &Lecture) -> Result<Vec<String>>;
    let jobs: [(&str, Job); 2] = [(STAFF, staff_infos), (STAFF_INFOBULLE, staff_tooltip)];
    let mut msgs = Vec::new();
    let mut ecrits = Vec::new();
    for (modele, job) in jobs {
        let Some(mut o) = l.ouvrir(modele, false)? else {
            msgs.push(format!("{modele} : introuvable (renommé par une mise à jour ?), ignoré"));
            continue;
        };
        let mut m = job(&mut o.t, l)?;
        m.extend(etoiles(&mut o, l, modele == STAFF, tx, suffixe)?);
        msgs.extend(m.iter().map(|x| format!("{modele} : {x}")));
        if m.iter().all(|x| x.contains("introuvable")) {
            if m.is_empty() {
                msgs.push(format!("{modele} : déjà appliqué"));
            }
            continue;
        }
        o.t.finir();
        if o.f.modifiee {
            ecrits.push((o.i, o.f.path_id, o.f.valeur.clone()));
        }
        ecrits.push((o.i, o.pid, o.t.vers_value()));
    }
    Ok((true, msgs, ecrits))
}
