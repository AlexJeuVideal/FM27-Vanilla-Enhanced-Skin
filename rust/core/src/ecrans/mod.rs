//! Écrans modernes (skin v2.36) : Hiérarchie, Cercles d'amis, page club, Vue d'ensemble de la Dynamique, Prêts, Vue
//! d'ensemble du Staff. En Rust seulement (pas de script Python). Chaque écran passe APRÈS la fonction classique du même
//! écran ; option « classique » (ou fonction classique pas posée) = l'écran moderne est défait.
//! Ici : réglages communs, fonds, effets (survol, clic) et `P`, l'assembleur de morceaux de FM.
//!
//! Données et textes = liaisons de FM recopiées ; textes à nous par `tx(fr, en)` (relevés par traductions_relever.py).

use crate::hierarchie::{
    bouton, mapv, pct, plein, premier, regle_vide, sans_cadre, sans_clic, sd_set, typ, vide, vider, visible_direct,
    visible_entier, Sources, MODE_AFFICHAGE, OP_EGAL, OP_INF_EGAL, SELECTION, TYPE_PERSONNE,
};
use crate::modele::{octets, Modele};
use crate::pouces::{arguments_de, evenement_copie, liste_octets, poser_arguments, valeur};
use crate::staff::{Lecture, Ouvert};
use crate::typetree::{Error, Result};
use crate::Atelier;
use crate::uiargs::{arg_type, make_comparison_binding};
use crate::value::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub type Ecrit = (usize, i64, Value);
pub type Pose = (bool, Vec<String>, Vec<Ecrit>);
pub(crate) type Css = Vec<(&'static str, Value)>;

/// Style intégré : `css! { "left" => 0, "width" => pct(50.0) }` (nombre = px)
macro_rules! css {
    ($($k:literal => $v:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut v: $crate::ecrans::Css = Vec::new();
        $(v.push(($k, $crate::value::Value::from($v)));)*
        v
    }};
}
pub(crate) use css;

pub mod avant_match;
pub mod carriere;
pub mod cercles;
pub mod club;
pub mod club_ensemble;
pub mod competition;
pub mod data_competition;
pub mod data_equipe;
pub mod data_hub;
pub mod dynamique;
pub mod etat_esprit;
pub mod fiche;
pub mod finances;
pub mod gagnants_prix;
pub mod hierarchie;
pub mod histoire;
pub mod honneurs;
pub(crate) mod match_commun;
pub mod medical;
pub mod nxgn;
pub mod portail;
pub mod prets;
pub mod profil_entraineur;
pub mod profondeur;
pub mod rang;
pub mod rapport_grille;
pub mod rapport_match;
pub mod staff;
pub mod transferts;
pub mod vision;

/// Option de chaque écran : « moderne » (de base) ou « classique » (l'écran d'avant la v2.36)
pub const CLASSIQUE: &str = "classique";
/// (ateliers des `bundles`, originaux, retirer, fonction classique posée) -> messages ; écrit dans les ateliers
type Autres = fn(&mut [Atelier], &[Option<Atelier>], bool, bool) -> Result<Vec<String>>;

pub struct Ecran {
    /// fonction, marqueur et option du même nom
    pub nom: &'static str,
    /// fonction classique du même écran (None : la version classique est l'écran de FM)
    pub parent: Option<&'static str>,
    pub appliquer: fn(&Contexte) -> Result<Pose>,
    /// (contexte, la fonction classique est posée)
    pub retirer: fn(&Contexte, bool) -> Result<Pose>,
    /// bundles en plus des modèles, et leur part : (ateliers, originaux, retirer, fonction classique posée)
    pub bundles: &'static [&'static str],
    pub autres: Option<Autres>,
}

pub const ECRANS: &[Ecran] = &[
    Ecran { nom: "ecran_hierarchie", parent: Some("hierarchie_pyramide"), appliquer: hierarchie::appliquer, retirer: hierarchie::retirer, bundles: &[], autres: None },
    Ecran { nom: "ecran_cercles", parent: Some("cercles_amis_cartes"), appliquer: cercles::appliquer, retirer: cercles::retirer, bundles: &[], autres: None },
    Ecran { nom: "ecran_dynamique", parent: Some("dynamique_vue_ensemble"), appliquer: dynamique::appliquer, retirer: dynamique::retirer, bundles: dynamique::BUNDLES, autres: Some(dynamique::grille) },
    Ecran { nom: "ecran_staff", parent: Some("staff_fm24"), appliquer: staff::appliquer, retirer: staff::retirer, bundles: staff::BUNDLES, autres: Some(staff::autres) },
    Ecran { nom: "ecran_club", parent: Some("club_page_bas"), appliquer: club::appliquer, retirer: club::retirer, bundles: &[], autres: None },
    Ecran { nom: "ecran_prets", parent: None, appliquer: prets::appliquer, retirer: prets::retirer, bundles: &[], autres: None },
    Ecran { nom: "ecran_etat_esprit", parent: Some("etat_esprit_fm24"), appliquer: etat_esprit::appliquer, retirer: etat_esprit::retirer, bundles: &[], autres: None },
    Ecran { nom: "ecran_finances", parent: Some("finances_tuile_unique"), appliquer: finances::appliquer, retirer: finances::retirer, bundles: &[], autres: None },
    Ecran { nom: "ecran_portail", parent: None, appliquer: portail::appliquer, retirer: portail::retirer, bundles: portail::BUNDLES, autres: Some(portail::autres) },
    Ecran { nom: "ecran_medical", parent: None, appliquer: medical::appliquer, retirer: medical::retirer, bundles: medical::BUNDLES, autres: Some(medical::autres) },
    Ecran { nom: "ecran_profil_entraineur", parent: None, appliquer: profil_entraineur::appliquer, retirer: profil_entraineur::retirer, bundles: profil_entraineur::BUNDLES, autres: Some(profil_entraineur::autres) },
    Ecran { nom: "ecran_data_hub", parent: None, appliquer: data_hub::appliquer, retirer: data_hub::retirer, bundles: data_hub::BUNDLES, autres: Some(data_hub::grille) },
    Ecran { nom: "ecran_club_ensemble", parent: Some("club_vue_ensemble"), appliquer: club_ensemble::appliquer, retirer: club_ensemble::retirer, bundles: &[], autres: None },
    Ecran { nom: "ecran_vision", parent: None, appliquer: vision::appliquer, retirer: vision::retirer, bundles: vision::BUNDLES, autres: Some(vision::autres) },
    Ecran { nom: "ecran_avant_match", parent: None, appliquer: avant_match::appliquer, retirer: avant_match::retirer, bundles: &[], autres: None },
    Ecran { nom: "ecran_histoire", parent: Some("club_histoire"), appliquer: histoire::appliquer, retirer: histoire::retirer, bundles: &[], autres: None },
    Ecran { nom: "ecran_honneurs", parent: None, appliquer: honneurs::appliquer, retirer: honneurs::retirer, bundles: &[], autres: None },
    Ecran { nom: "ecran_rapport_match", parent: None, appliquer: rapport_match::appliquer, retirer: rapport_match::retirer, bundles: rapport_grille::BUNDLES, autres: Some(rapport_grille::autres) },
    Ecran { nom: "rapport_profondeur", parent: None, appliquer: profondeur::modeles, retirer: profondeur::retirer, bundles: profondeur::BUNDLES, autres: Some(profondeur::autres) },
    Ecran { nom: "competition_vue", parent: None, appliquer: competition::appliquer, retirer: competition::retirer, bundles: competition::BUNDLES, autres: Some(competition::grilles) },
    Ecran { nom: "ecran_data_equipe", parent: None, appliquer: data_equipe::appliquer, retirer: data_equipe::retirer, bundles: data_equipe::BUNDLES, autres: Some(data_equipe::autres) },
    Ecran { nom: "ecran_data_competition", parent: None, appliquer: data_competition::appliquer, retirer: data_competition::retirer, bundles: data_competition::BUNDLES, autres: Some(data_competition::autres) },
    crate::moneyball::comparaison::ECRAN,
    crate::moneyball::fiche_data::ECRAN,
    crate::moneyball::polygone_club::ECRAN,
    carriere::ECRAN,
    fiche::ECRAN,
    rang::ECRAN,
    nxgn::ECRAN,
    transferts::ECRAN,
    gagnants_prix::ECRAN,
];

pub fn ecran(nom: &str) -> Option<&'static Ecran> {
    ECRANS.iter().find(|e| e.nom == nom)
}

/// Pose ce que rend un écran. Image à nous (`triangle::page`) : ajoutée au bundle, ou enlevée si la valeur est vide.
pub fn poser_ecrits(ateliers: &mut [Atelier], ecrits: Vec<Ecrit>) -> Result<()> {
    for (i, pid, v) in ecrits {
        if crate::triangle::page(pid).is_some() {
            crate::triangle::poser(ateliers, i, pid, v)?;
            continue;
        }
        crate::entete_fiche::types_ref_manquants(ateliers, i, &v);
        ateliers[i].poser(pid, v);
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------------- réglages communs
/// Version des effets (dans le nom des classes : +1 si une règle change)
const EFFETS: i64 = 6;
/// Simple repère : remplacé à l'enregistrement (`poser_fonds`) par un calque vide qui porte CLASSE_FOND. La classe de FM
/// impose aussi colonne, 100 % de haut et de large : jamais sur un élément qui a un contenu.
const FOND_TUILE: &str = "uipicker-fond-tuile";
/// Fond des tuiles de FM : celui que l'app recolore (clé « tuiles » : couleur + opacité). Jamais de fond en dur.
pub(crate) const CLASSE_FOND: &str = "layout-tile-interaction-none";
/// Toutes NOS tuiles restent un peu transparentes (règle du joueur, 2026-12-22) : sur le jeu de base (couleur de FM
/// opaque) comme sur les thèmes (en plus de leur transparence). Posé sur un calque VIDE : le contenu garde son opacité.
pub(crate) const TUILE_OPACITE: f64 = 0.85;
pub(crate) const CARTE_LISERE: [f64; 4] = [1.0, 1.0, 1.0, 0.09];
pub(crate) const CARTE_ARRONDI: f64 = 4.0;
pub(crate) const VOILE_SURVOL: [f64; 4] = [1.0, 1.0, 1.0, 0.09];
pub(crate) const LISERE_SURVOL: [f64; 4] = [1.0, 1.0, 1.0, 0.45];
pub(crate) const VOILE_CLIC: [f64; 4] = [1.0, 1.0, 1.0, 0.22];
const PHOTO_SURVOL: f64 = 1.06;
/// s, apparition des effets
const DUREE: f64 = 0.14;
pub(crate) const TUILE_LISERE: [f64; 4] = [1.0, 1.0, 1.0, 0.08];
pub(crate) const TUILE_ARRONDI: f64 = 4.0;
pub(crate) const TUILE_ECART: f64 = 8.0;
/// niveau de FM (0 à 7) -> visage de FM (1 rouge … 5 vert)
const VISAGES: [(i32, i32); 8] = [(0, 1), (1, 1), (2, 2), (3, 2), (4, 3), (5, 4), (6, 4), (7, 5)];
const VISAGE_TAILLE: f64 = 24.0;
/// FM : « dark_green », illisible sur fond sombre
const EXCELLENT: [f64; 4] = [0.36, 0.89, 0.55, 1.0];
/// grandes cartes (page club, Dynamique, Staff)
pub(crate) const GRANDE_LISERE: [f64; 4] = [1.0, 1.0, 1.0, 0.11];
pub(crate) const GRANDE_ARRONDI: f64 = 4.0;
const GRANDE_MARGE: f64 = 12.0;
/// titres et angles des tuiles de FM (demande du joueur, 2026-12-22 : « la police et le style de FM partout »)
pub(crate) const TITRE: f64 = 14.0;
pub(crate) const STYLE_TITRE: [&str; 3] = ["layout-modules-tiles-title-color", "thematic-sm", "tile-title-color"];
/// chiffre mis en avant : 22 px gras, comme les blocs de FM
pub(crate) const CHIFFRE: [&str; 2] = ["heading-xl", "global-text-primary"];
/// écrans en une page : même page dans les 3 tailles (Grand, Moyen, Petit), plus grande que la place puis réduite.
/// FM grossit de 1,5 / 1,2 ; 1,15 / 1,10 = un peu plus gros qu'en Petit.
pub(crate) const ZOOM: [Option<f64>; 3] = [Some(1.15 / 1.5), Some(1.10 / 1.2), None];
/// Grand, Moyen : texte courant en plus. FM l'agrandit lui-même de 1,17 en Petit, 1,09 en Moyen, pas en Grand (titres
/// `thematic-*` et en-têtes `condensed-*` jamais) : sans ça, une page réduite a un texte plus petit qu'en Petit.
const TEXTE: [(&str, f64); 2] = [("uipicker-texte-grand", 1.17), ("uipicker-texte-moyen", 1.08)];
/// classes du texte courant de FM -> px
const TEXTES_FM: [(i32, &[&str]); 8] = [
    (10, &["body-xs-strong", "body-xsmall-10px-bold"]),
    (12, &[
        "body-sm", "body-sm-regular", "body-sm-strong", "body-regular-12px-regular", "body-regular-12px-bold",
        "body-small-12px-regular", "body-small-12px-bold", "heading-small-12px", "label-sm", "label-small",
        "player-status-flag-text", "club-badge-division-cell-text",
    ]),
    (13, &["body-regular-13px-regular"]),
    (14, &[
        "body-md", "body-md-regular", "body-md-strong", "body-regular-14px-regular", "body-regular-14px-bold",
        "heading-small-14px", "heading-xsmall-14px", "heading-sm", "label-md", "label-regular", "button-regular",
    ]),
    (16, &["heading-md", "heading-small-16px", "body-large-16px-regular", "body-large-16px-bold"]),
    (18, &["heading-lg", "heading-regular-18px"]),
    (22, &["heading-xl", "heading-large-22px"]),
    (30, &["heading-xxl", "heading-xlarge-30px"]),
];
/// px : tailles intégrées passées en classe par `tailles_en_classes` (plus grand = un titre)
const TAILLES: std::ops::RangeInclusive<i32> = 9..=20;

/// Modèle de FM d'où viennent les textes et le BindingRemapper (panneau de la Hiérarchie)
pub(crate) const PANNEAU: &str = "SquadHierarchySelectionBlock";
pub(crate) const INFO_JOUEUR: (&str, &str) = ("PlayerReportPreviewTooltip", "227dd12a280d2244c9ec015a4064c3a1");
const IDENTIQUE: (&str, &str) = ("NationSiteWorldRatingCell", "59d7d805df7bd224fa0fa5734f4f51aa");
/// l'aiguillage de FM sur une valeur (BindableSwitchElement) : patron
const AIGUILLAGE: &str = "ClubSiteHeaderSeasonInformationTemplate";
pub(crate) const FOND_ID: i64 = 458752;
const DUREE_ID: i64 = 0x60001;
const OPACITE: i64 = 0x7000F;
/// StylePropertyId.Scale (x, y)
pub(crate) const ECHELLE: i64 = 0x50001;
const COULEUR: i64 = 0x10000;
const RAYON: i64 = 262147;

pub(crate) type Regle = Vec<(i64, String, Vec<(i64, Value)>)>;

pub(crate) fn classe(quoi: &str) -> String {
    format!("uipicker-dyn-{quoi}-v{EFFETS}")
}

pub(crate) fn absent(quoi: impl std::fmt::Display) -> Error {
    Error(format!("{quoi} introuvable"))
}

/// `{**a, **b}` : b passe devant, à la place de a
pub(crate) fn fus(mut a: Css, b: Css) -> Css {
    for (k, v) in b {
        match a.iter_mut().find(|(x, _)| *x == k) {
            Some(e) => e.1 = v,
            None => a.push((k, v)),
        }
    }
    a
}

pub(crate) fn voile(c: [f64; 3], a: f64) -> [f64; 4] {
    [c[0], c[1], c[2], a]
}

pub(crate) fn marges(v: f64) -> Css {
    css! { "margin-left" => v, "margin-right" => v, "margin-top" => v, "margin-bottom" => v }
}

pub(crate) fn contient(v: &[u8], x: &str) -> bool {
    v.windows(x.len()).any(|w| w == x.as_bytes())
}

/// valeur au bout d'un chemin de clés
pub(crate) fn va<'a>(v: &'a Value, chemin: &[&str]) -> Option<&'a Value> {
    chemin.iter().try_fold(v, |x, k| x.get(k))
}

pub(crate) fn va_mut<'a>(v: &'a mut Value, chemin: &[&str]) -> Option<&'a mut Value> {
    chemin.iter().try_fold(v, |x, k| x.get_mut(k))
}

pub(crate) fn poser(v: &mut Value, chemin: &[&str], val: Value) {
    if let Some((k, debut)) = chemin.split_last() {
        if let Some(x) = va_mut(v, debut) {
            x.set(k, val);
        }
    }
}

pub(crate) fn txt(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

/// octets des arguments d'une liaison de FM
pub(crate) fn args_liaison(b: &Value) -> Vec<u8> {
    va(b, &["m_visualFunction", "m_inputs", "m_variable", "m_argumentBytes"]).and_then(octets).unwrap_or_default()
}

/// liaison directe sur `chemin`
pub(crate) fn lier(b: &mut Value, chemin: &str) {
    b.set("m_kind", Value::Int(1));
    poser(b, &["m_direct", "Path", "m_path"], Value::from(chemin));
    poser(b, &["m_visualFunction", "m_target", "m_guid"], Value::from(""));
    poser(b, &["m_visualFunction", "m_inputs", "m_variable", "m_argumentBytes"], Value::List(vec![]));
}

pub(crate) fn mapping(from: &str, to: &str, type_id: i64) -> Value {
    mapv(vec![
        ("m_serialisedType", Value::Int(0)),
        ("from", Value::from(from)),
        ("to", mapv(vec![("m_path", Value::from(to))])),
        ("type", mapv(vec![("id", Value::Int(type_id))])),
    ])
}

pub(crate) fn mappings(t: &Modele, r: i64) -> Vec<Value> {
    t.sd(r).and_then(|d| d.get("Mappings")).and_then(Value::as_list).map(<[Value]>::to_vec).unwrap_or_default()
}

/// r = BindingRemapper avec un renvoi `from` (None : n'importe lequel) vers `to`
pub(crate) fn renvoie(t: &Modele, r: i64, from: Option<&str>, to: Option<&str>) -> bool {
    typ(t, r) == "BindingRemapper"
        && mappings(t, r).iter().any(|m| {
            from.is_none_or(|f| txt(m, "from") == f)
                && to.is_none_or(|x| va(m, &["to", "m_path"]).and_then(Value::as_str) == Some(x))
        })
}

/// événement de FM (gabarit `ev`) devenu « copier source dans cible »
pub(crate) fn copie_ev(ev: &Value, source: &str, cible: &str) -> Value {
    let mut e = ev.clone();
    e.set("m_bytes", liste_octets(&evenement_copie(source, cible)));
    e
}

pub(crate) fn regle_de(o: &Ouvert, r: i64) -> Result<Regle> {
    let i = o.t.elem(r).and_then(|e| e.get("m_RuleIndex")).and_then(Value::as_i64).unwrap_or(-1);
    if i >= 0 { o.f.valeurs(i as usize) } else { Ok(vec![]) }
}

pub(crate) fn poser_regle(o: &mut Ouvert, r: i64, props: &Regle) -> Result<()> {
    let i = o.f.ajouter_regle(props)?;
    if let Some(e) = o.t.elem_mut(r) {
        e.set("m_RuleIndex", Value::Int(i as i64));
    }
    Ok(())
}

pub(crate) fn ajouter_classes(t: &mut Modele, r: i64, ajouts: &[&str]) {
    let mut c = t.classes(r);
    c.extend(ajouts.iter().map(|x| x.to_string()));
    t.set_classes(r, c);
}

pub(crate) fn garder_classes(t: &mut Modele, r: i64, garder: impl Fn(&str) -> bool) {
    let c = t.classes(r).into_iter().filter(|x| garder(x)).collect();
    t.set_classes(r, c);
}

pub(crate) fn fixer_classes(t: &mut Modele, r: i64, c: &[&str]) {
    poser_classes(t, r, c);
    regle_vide(t, r);
}

/// les classes seules ; la règle de l'élément reste
pub(crate) fn poser_classes(t: &mut Modele, r: i64, c: &[&str]) {
    t.set_classes(r, c.iter().map(|x| x.to_string()).collect());
}

/// SIText : texte fixe au lieu de sa liaison
pub(crate) fn fixer_texte(sd: &mut Value, texte: &str) {
    sd.set("text", Value::from(texte));
    sd.set("text_UxmlAttributeFlags", Value::Int(1));
    sd.set("DebugDisplay", Value::from(texte));
    if let Some(b) = sd.get_mut("TextBinding") {
        b.set("m_kind", Value::Int(0));
        poser(b, &["m_direct", "Path", "m_path"], Value::from(""));
    }
}

// ------------------------------------------------------------------------------------------------- fonds, effets
/// fond des tuiles de FM (suit le thème et l'opacité choisis dans l'app)
pub(crate) fn fond_tuile(o: &mut Ouvert, r: i64) -> Result<()> {
    if !o.t.classes(r).iter().any(|c| c == FOND_TUILE) {
        ajouter_classes(&mut o.t, r, &[FOND_TUILE]);
    }
    sans_fond(o, r)
}

/// un fond en dur passerait devant la classe
pub(crate) fn sans_fond(o: &mut Ouvert, r: i64) -> Result<()> {
    let props = regle_de(o, r)?;
    if props.iter().any(|p| p.0 == FOND_ID) {
        let reste: Regle = props.into_iter().filter(|p| p.0 != FOND_ID).collect();
        poser_regle(o, r, &reste)?;
    }
    Ok(())
}

/// Sélecteur d'une règle de la feuille : (spécificité, étapes) ; étape = [(texte, type : 3 classe, 4 pseudo, 6 nom)]
pub(crate) fn selecteur(o: &mut Ouvert, i: usize, specificite: i64, etapes: &[&[(&str, i64)]]) {
    let etapes = etapes
        .iter()
        .enumerate()
        .map(|(k, parts)| {
            let parts = parts.iter().map(|(v, t)| mapv(vec![("m_Value", Value::from(*v)), ("m_Type", Value::Int(*t))])).collect();
            mapv(vec![("m_Parts", Value::List(parts)), ("m_PreviousRelationship", Value::Int(if k == 0 { 0 } else { 2 }))])
        })
        .collect();
    let s = mapv(vec![
        ("m_Specificity", Value::Int(specificite)),
        ("ruleIndex", Value::Int(i as i64)),
        ("m_Selectors", Value::List(etapes)),
    ]);
    if let Some(r) = o.f.valeur.get_mut("m_Rules").and_then(Value::as_list_mut).and_then(|l| l.get_mut(i)) {
        r.set("m_ComplexSelectors", Value::List(vec![s]));
    }
}

/// classe de la case Grand (0) ou Moyen (1) : son texte courant suit `regles_texte`
pub(crate) fn classe_texte(k: usize) -> &'static str {
    TEXTE[k].0
}

fn classe_taille(px: i32) -> String {
    format!("uipicker-taille-{px}")
}

/// Tailles intégrées du texte courant sous `racine` -> une classe : un style intégré passerait devant `regles_texte`,
/// posées une seule fois dans le modèle qui contient la page (elles valent aussi pour les modèles inclus).
pub(crate) fn tailles_en_classes(o: &mut Ouvert, racine: i64) -> Result<()> {
    let id = police()?;
    for r in o.t.parcours(Some(racine)) {
        if o.t.classes(r).iter().any(|c| c.starts_with("thematic-") || c.starts_with("condensed-")) {
            continue;
        }
        let regle = regle_de(o, r)?;
        let taille = regle.iter().find(|p| p.0 == id).and_then(|p| p.2.first()).and_then(|(_, v)| v.get("value").unwrap_or(v).as_f64());
        let Some(px) = taille.filter(|v| v.fract() == 0.0).map(|v| v as i32).filter(|v| TAILLES.contains(v)) else { continue };
        let reste: Regle = regle.into_iter().filter(|p| p.0 != id).collect();
        poser_regle(o, r, &reste)?;
        ajouter_classes(&mut o.t, r, &[&classe_taille(px)]);
    }
    Ok(())
}

fn police() -> Result<i64> {
    crate::styles::propriete("font-size").map(|x| x.0).ok_or_else(|| absent("font-size"))
}

/// texte courant agrandi sous les cases `classe_texte` ; taille de base des classes de `tailles_en_classes`
pub(crate) fn regles_texte(o: &mut Ouvert, racine: i64) -> Result<()> {
    brancher_feuille(o, racine);
    let id = police()?;
    let regle = |v: f64| [(id, String::new(), vec![(3, mapv(vec![("unit", Value::Int(1)), ("value", Value::Float(v))]))])];
    for px in TAILLES {
        let i = o.f.ajouter_regle(&regle(f64::from(px)))?;
        selecteur(o, i, 100, &[&[(&classe_taille(px), 3)]]);
    }
    for (case, plus) in TEXTE {
        for (px, classes) in TEXTES_FM {
            for cl in classes {
                let i = o.f.ajouter_regle(&regle(f64::from(px) * plus))?;
                selecteur(o, i, 110, &[&[(case, 3)], &[(cl, 3)]]);
            }
        }
        for px in TAILLES {
            let i = o.f.ajouter_regle(&regle(f64::from(px) * plus))?;
            selecteur(o, i, 120, &[&[(case, 3)], &[(&classe_taille(px), 3)]]);
        }
    }
    Ok(())
}

/// la feuille intégrée du modèle sert aussi de feuille de règles à `racine`
pub(crate) fn brancher_feuille(o: &mut Ouvert, racine: i64) {
    let reference = mapv(vec![("m_FileID", Value::Int(0)), ("m_PathID", Value::Int(o.f.path_id))]);
    let pid = o.f.path_id;
    if let Some(e) = o.t.elem_mut(racine) {
        if e.get("m_Stylesheets").is_none() {
            e.set("m_Stylesheets", Value::List(vec![]));
        }
        if let Some(l) = e.get_mut("m_Stylesheets").and_then(Value::as_list_mut) {
            if !l.iter().any(|x| x.get("m_PathID").and_then(Value::as_i64) == Some(pid)) {
                l.push(reference);
            }
        }
    }
}

/// « .carte:hover .voile », « .bouton:active .eclair »… ; suffixe : classes à part (carte dans une carte)
pub(crate) fn regles_effets(o: &mut Ouvert, racine: i64, suffixe: &str) -> Result<()> {
    brancher_feuille(o, racine);
    let c = |q: &str| classe(q) + suffixe;
    let duree = || (DUREE_ID, String::new(), vec![(3, mapv(vec![("unit", Value::Int(3)), ("value", Value::Float(DUREE))]))]);
    let opacite = |v: f64| (OPACITE, String::new(), vec![(2, Value::Float(v))]);
    let grossir = (ECHELLE, String::new(), vec![(2, Value::Float(PHOTO_SURVOL)), (2, Value::Float(PHOTO_SURVOL))]);
    for (parent, pseudo, enfant, props) in [
        ("carte", "", "voile", vec![opacite(0.0), duree()]),
        ("carte", "hover", "voile", vec![opacite(1.0)]),
        ("carte", "", "eclair", vec![opacite(0.0), duree()]),
        ("bouton", "active", "eclair", vec![opacite(1.0)]),
        ("carte", "", "photo", vec![duree()]),
        ("carte", "hover", "photo", vec![grossir]),
    ] {
        let i = o.f.ajouter_regle(&props)?;
        let (p, e) = (c(parent), c(enfant));
        let mut tete = vec![(p.as_str(), 3)];
        if !pseudo.is_empty() {
            tete.push((pseudo, 4));
        }
        selecteur(o, i, if pseudo.is_empty() { 20 } else { 31 }, &[&tete, &[(e.as_str(), 3)]]);
    }
    Ok(())
}

/// « .niveau.dark_green » : la classe que FM pose au niveau 7, en vert clair (après `regles_effets`)
pub(crate) fn regle_niveau(o: &mut Ouvert) -> Result<()> {
    let i = o.f.ajouter_regle(&[(COULEUR, String::new(), vec![(4, Value::from(EXCELLENT))])])?;
    selecteur(o, i, 20, &[&[(&classe("niveau"), 3), ("dark_green", 3)]]);
    Ok(())
}

/// élément vide sur toute la surface du parent, sans prendre la souris
pub(crate) fn calque(o: &mut Ouvert, src: &Sources, parent: i64, nom: &str, css: Css, classes: &[&str]) -> Result<i64> {
    let f = vide(o, src, parent, nom)?;
    sans_clic(&mut o.t, f);
    fixer_classes(&mut o.t, f, classes);
    let css = fus(fus(plein(), css! { "border-radius" => CARTE_ARRONDI }), css);
    o.f.styler(&mut o.t, f, &css)?;
    Ok(f)
}

/// SIVisible posé sur toute la carte, sans prendre la souris
pub(crate) fn etendu(o: &mut Ouvert, v: i64) -> Result<i64> {
    sans_clic(&mut o.t, v);
    o.f.styler(&mut o.t, v, &plein())?;
    Ok(v)
}

/// SIVisible « a == b » (deux entiers de FM)
pub(crate) fn visible_identique(o: &mut Ouvert, src: &Sources, parent: i64, a: &str, b: &str, nom: &str) -> Result<i64> {
    let vis = src.identique.as_ref().ok_or_else(|| absent("comparaison de FM"))?;
    let modele = vis.0.sd(vis.1).and_then(|d| d.get("Binding")).cloned().unwrap_or(Value::None);
    let l = make_comparison_binding(&modele, OP_EGAL, &[a, b], None)?;
    let v = crate::etat_esprit::nouveau_visible(&mut o.t, vis, parent, None, nom, l)?;
    sd_set(&mut o.t, v, "name_UxmlAttributeFlags", Value::Int(1));
    regle_vide(&mut o.t, v);
    Ok(v)
}

/// survol : voile + liseré
pub(crate) fn css_survol() -> Css {
    css! { "background-color" => VOILE_SURVOL, "border-width" => 1, "border-color" => LISERE_SURVOL }
}

/// bouton invisible sur toute la carte, avec l'éclair du clic
pub(crate) fn bouton_plein(o: &mut Ouvert, src: &Sources, parent: i64, nom: &str, ev: Value) -> Result<i64> {
    let b = bouton(o, src, parent, nom, ev, true)?;
    fixer_classes(&mut o.t, b, &[&classe("bouton")]);
    let css = fus(
        fus(fus(sans_cadre(), plein()), css! { "min-width" => 0, "min-height" => 0, "border-radius" => CARTE_ARRONDI }),
        marges(0.0),
    );
    o.f.styler(&mut o.t, b, &css)?;
    calque(o, src, b, &format!("{nom}-Eclair"), css! { "background-color" => VOILE_CLIC }, &[&classe("eclair")])?;
    Ok(b)
}

/// un calque vide derrière le contenu de chaque élément marqué FOND_TUILE (même arrondi que lui)
fn poser_fonds(o: &mut Ouvert, src: &Sources, opacite: f64) -> Result<()> {
    for r in o.t.trouver(|t, r| t.classes(r).iter().any(|c| c == FOND_TUILE)) {
        garder_classes(&mut o.t, r, |c| c != FOND_TUILE);
        let f = calque(o, src, r, "", css! { "opacity" => opacite }, &[CLASSE_FOND])?;
        o.t.deplacer(f, r, Some(0))?;
        let arrondi: Regle = regle_de(o, r)?.into_iter().filter(|p| p.0 == RAYON).collect();
        if !arrondi.is_empty() {
            let mut props: Regle = regle_de(o, f)?.into_iter().filter(|p| !arrondi.iter().any(|a| a.0 == p.0)).collect();
            props.extend(arrondi);
            poser_regle(o, f, &props)?;
        }
    }
    Ok(())
}

/// modèle fini -> ce qu'il faut écrire (modèle + feuille)
pub(crate) fn ecrire(mut o: Ouvert, src: Option<&Sources>) -> Result<Vec<Ecrit>> {
    if let Some(s) = src {
        poser_fonds(&mut o, s, TUILE_OPACITE)?;
    }
    ecrits(o)
}

/// pareil, fonds des tuiles à l'opacité choisie dans l'app seule (Portail : comme les tuiles de FM à côté)
pub(crate) fn ecrire_plein(mut o: Ouvert, src: &Sources) -> Result<Vec<Ecrit>> {
    poser_fonds(&mut o, src, 1.0)?;
    ecrits(o)
}

fn ecrits(mut o: Ouvert) -> Result<Vec<Ecrit>> {
    o.t.finir();
    let mut out = Vec::new();
    if o.f.modifiee {
        out.push((o.i, o.f.path_id, o.f.valeur.clone()));
    }
    out.push((o.i, o.pid, o.t.vers_value()));
    Ok(out)
}

// ------------------------------------------------------------------------------------------------- contexte, sources
/// Ce que chaque écran reçoit : modèles, textes dans la langue du skin, suffixe de langue des marques, thème posé ?
pub struct Contexte<'a> {
    pub l: &'a Lecture<'a>,
    /// originaux des `bundles` de l'écran
    pub autres: &'a [Option<Atelier>],
    pub tx: &'a dyn Fn(&str, &str) -> String,
    pub suffixe: String,
    pub theme: bool,
    /// valeur choisie d'une option du skin
    pub option: &'a dyn Fn(&str) -> Option<String>,
    /// couleur posée par le thème (clé de couleurs_interface)
    pub couleur: &'a dyn Fn(&str) -> Option<String>,
    /// mod StatsSaisons activé dans l'app : classements de joueurs complets, percentile ; sinon toujours le rang
    pub mod_stats: bool,
}

/// dans <jeu>/BepInEx, écrit quand le mod est installé depuis l'app
pub const MOD_STATS_ACTIF: &str = "StatsSaisons.actif";

/// `aa` : <jeu>/fm_Data/StreamingAssets/aa/StandaloneWindows64
pub fn mod_stats(aa: &std::path::Path) -> bool {
    // la dll seule ne suffit pas (posée à la main, ou BepInEx coupé) : c'est l'app qui active (`serveur/src/bepinex.rs`)
    aa.ancestors().nth(4).is_some_and(|jeu| {
        let b = jeu.join("BepInEx");
        b.join(MOD_STATS_ACTIF).is_file() && b.join("plugins").join("StatsSaisons.dll").is_file() && jeu.join("winhttp.dll").is_file()
    })
}

impl Contexte<'_> {
    pub(crate) fn version(&self, prefixe: &str, v: i64) -> String {
        format!("{prefixe}-v{v}{}", self.suffixe)
    }

    pub(crate) fn sources(&self) -> Result<Sources> {
        let mut s = Sources::lire(self.l)?.ok_or_else(|| absent("morceaux de FM (bouton, textes, brassards)"))?;
        s.identique = crate::pastilles::visible_model_fn(self.l, IDENTIQUE.0, IDENTIQUE.1)?;
        if s.identique.is_none() {
            return Err(absent("comparaison de FM"));
        }
        Ok(s)
    }

    pub(crate) fn actuel(&self, modele: &str) -> Result<Ouvert> {
        self.l.ouvrir(modele, false)?.ok_or_else(|| absent(format!("{modele} (renommé par une mise à jour ?)")))
    }

    /// modèle d'origine ; `marque` ne doit plus y être
    pub(crate) fn original(&self, modele: &str, marque: &dyn Fn(&Modele) -> bool) -> Result<Ouvert> {
        let o = self.l.ouvrir(modele, true)?.ok_or_else(|| absent(modele))?;
        if marque(&o.t) {
            return Err(Error(format!("{modele} : pas de sauvegarde d'origine propre, rien enregistré")));
        }
        Ok(o)
    }

    /// les modèles de la liste qui portent la marque, remis d'origine
    pub(crate) fn remettre(&self, modeles: &[&str], marque: &dyn Fn(&Modele) -> bool) -> Result<Pose> {
        let (mut msgs, mut ecrits) = (Vec::new(), Vec::new());
        for m in modeles {
            let Some(o) = self.l.ouvrir(m, false)? else { continue };
            if marque(&o.t) {
                ecrits.extend(ecrire(self.original(m, marque)?, None)?);
                msgs.push(format!("{m} : écran de FM remis"));
            }
        }
        Ok((true, msgs, ecrits))
    }
}

pub(crate) fn a_nom(t: &Modele, nom: &str) -> bool {
    t.parcours(None).into_iter().any(|r| t.nom(r) == nom)
}

pub(crate) fn a_prefixe(t: &Modele, p: &str) -> bool {
    t.parcours(None).into_iter().any(|r| t.nom(r).starts_with(p))
}

// ------------------------------------------------------------------------------------------------- l'assembleur
/// Assemble un écran avec des morceaux de FM.
pub(crate) struct P<'a> {
    pub o: Ouvert,
    pub src: &'a Sources,
    pub c: &'a Contexte<'a>,
    cache: RefCell<HashMap<String, Rc<Ouvert>>>,
    /// éléments vides : copie du cadre de la cellule de FM (true) ou du premier élément du modèle (false)
    pub cadre_fm: bool,
    /// modèle d'où copier les BindingRemapper (None : le modèle lui-même)
    pub remap_de: Option<&'static str>,
    /// (nom, modèle de FM, guid de l'écran) : événement du bouton de FM qui ouvre déjà cet écran
    pub ecrans: &'static [(&'static str, &'static str, &'static str)],
    pub prefixe: &'static str,
}

impl<'a> P<'a> {
    pub fn new(o: Ouvert, src: &'a Sources, c: &'a Contexte<'a>, prefixe: &'static str) -> P<'a> {
        P { o, src, c, cache: RefCell::default(), cadre_fm: true, remap_de: None, ecrans: &[], prefixe }
    }

    pub fn tx(&self, fr: &str, en: &str) -> String {
        (self.c.tx)(fr, en)
    }

    pub fn style(&mut self, r: i64, css: Css) -> Result<()> {
        if css.is_empty() { Ok(()) } else { self.o.f.styler(&mut self.o.t, r, &css) }
    }

    // ---------- morceaux de FM
    pub fn imposer_source(&self, modele: &str, o: Ouvert) {
        self.cache.borrow_mut().insert(modele.to_string(), Rc::new(o));
    }

    pub fn source(&self, modele: &str) -> Result<Rc<Ouvert>> {
        if let Some(o) = self.cache.borrow().get(modele) {
            return Ok(o.clone());
        }
        let o = Rc::new(self.c.l.ouvrir(modele, true)?.ok_or_else(|| absent(modele))?);
        self.cache.borrow_mut().insert(modele.to_string(), o.clone());
        Ok(o)
    }

    pub fn trouver(&self, modele: &str, quoi: &str, pred: impl Fn(&Modele, i64) -> bool) -> Result<(Rc<Ouvert>, i64)> {
        let s = self.source(modele)?;
        let r = premier(&s.t, None, |r| pred(&s.t, r)).ok_or_else(|| absent(format!("{modele} : {quoi}")))?;
        Ok((s, r))
    }

    /// premier élément de notre modèle, sous `depuis`
    pub fn cherche(&self, depuis: Option<i64>, quoi: &str, pred: impl Fn(&Modele, i64) -> bool) -> Result<i64> {
        premier(&self.o.t, depuis, |r| pred(&self.o.t, r)).ok_or_else(|| absent(quoi))
    }

    pub fn du_nom(&self, depuis: Option<i64>, nom: &str) -> Result<i64> {
        self.cherche(depuis, &format!("#{nom}"), |t, r| t.nom(r) == nom)
    }

    /// copie l'élément `r` de `s` (avec ses styles) sous `parent`
    pub fn greffer(&mut self, s: &Ouvert, r: i64, parent: i64, css: Css) -> Result<i64> {
        self.o.t.copier_usings(&s.t, r);
        let n = self.o.t.cloner_externe(&s.t, r, parent, None)?;
        self.o.f.copier_de(&s.f, &mut self.o.t, n)?;
        self.style(n, css)?;
        Ok(n)
    }

    pub fn copier(&mut self, modele: &str, quoi: &str, parent: i64, css: Css, pred: impl Fn(&Modele, i64) -> bool) -> Result<i64> {
        let (s, r) = self.trouver(modele, quoi, pred)?;
        self.greffer(&s, r, parent, css)
    }

    pub fn nomme(&mut self, modele: &str, nom: &str, parent: i64, css: Css) -> Result<i64> {
        self.copier(modele, &format!("#{nom}"), parent, css, |t, r| t.nom(r) == nom)
    }

    // ---------- boîtes
    pub fn boite(&mut self, parent: i64, css: Css, classes: &[&str]) -> Result<i64> {
        self.boite_en(parent, css, classes, "", None)
    }

    pub fn boite_en(&mut self, parent: i64, css: Css, classes: &[&str], nom: &str, index: Option<usize>) -> Result<i64> {
        let b = if self.cadre_fm {
            let b = vide(&mut self.o, self.src, parent, nom)?;
            if index.is_some() {
                self.o.t.deplacer(b, parent, index)?;
            }
            b
        } else {
            let m = self.cherche(None, "VisualElement", |t, r| typ(t, r) == "VisualElement")?;
            let b = self.o.t.cloner_simple(m, parent, index)?;
            sd_set(&mut self.o.t, b, "name", Value::from(nom));
            b
        };
        fixer_classes(&mut self.o.t, b, classes);
        self.style(b, css)?;
        Ok(b)
    }

    pub fn colonne(&mut self, parent: i64, css: Css) -> Result<i64> {
        self.boite(parent, fus(css! { "flex-direction" => "column" }, css), &[])
    }

    pub fn rangee(&mut self, parent: i64, css: Css) -> Result<i64> {
        self.boite(parent, fus(css! { "flex-direction" => "row", "flex-shrink" => 0, "align-self" => "stretch" }, css), &[])
    }

    /// tuile : liseré, coins arrondis, fond du thème
    pub fn habiller(&mut self, r: i64, css: Css) -> Result<()> {
        fond_tuile(&mut self.o, r)?;
        let base = css! {
            "border-width" => 1, "border-color" => TUILE_LISERE, "border-radius" => TUILE_ARRONDI, "padding" => 10,
            "margin-bottom" => TUILE_ECART, "margin-top" => 0, "flex-shrink" => 0, "align-self" => "stretch",
        };
        self.style(r, fus(base, css))
    }

    pub fn tuile(&mut self, parent: i64, css: Css) -> Result<i64> {
        let b = self.boite(parent, css! { "flex-direction" => "column" }, &[])?;
        self.habiller(b, css)?;
        Ok(b)
    }

    /// grande carte (page club, Dynamique, Staff)
    pub fn carte(&mut self, parent: i64, css: Css, nom: &str) -> Result<i64> {
        let b = self.boite_en(parent, css! { "flex-direction" => "column" }, &[], nom, None)?;
        self.en_carte(b, css)?;
        Ok(b)
    }

    pub fn en_carte(&mut self, r: i64, css: Css) -> Result<()> {
        fond_tuile(&mut self.o, r)?;
        let base = css! {
            "border-width" => 1, "border-color" => GRANDE_LISERE, "border-radius" => GRANDE_ARRONDI,
            "padding" => GRANDE_MARGE, "overflow" => "hidden",
        };
        self.style(r, fus(base, css))
    }

    pub fn etirer(&mut self, r: i64) -> Result<()> {
        self.style(r, css! { "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0 })
    }

    /// zone qui défile : l'écran ne déborde jamais, quelle que soit la taille d'affichage
    pub fn defile(&mut self, parent: i64, index: Option<usize>) -> Result<i64> {
        let (s, r) = self.trouver("SquadMindsetAffinityBlock", "SIScrollView", |t, r| typ(t, r) == "SIScrollView")?;
        let n = self.o.t.cloner_externe(&s.t, r, parent, index)?;
        vider(&mut self.o.t, n);
        regle_vide(&mut self.o.t, n);
        self.etirer(n)?;
        Ok(n)
    }

    pub fn remap(&mut self, parent: i64, maps: &[(&str, &str, i64)], css: Css) -> Result<i64> {
        self.remap_en(parent, maps, css, None)
    }

    pub fn remap_en(&mut self, parent: i64, maps: &[(&str, &str, i64)], css: Css, index: Option<usize>) -> Result<i64> {
        let n = if let Some(m) = self.remap_de {
            let (s, r) = self.trouver(m, "BindingRemapper", |t, r| typ(t, r) == "BindingRemapper")?;
            let n = self.o.t.cloner_externe(&s.t, r, parent, index)?;
            vider(&mut self.o.t, n);
            sd_set(&mut self.o.t, n, "Mappings_UxmlAttributeFlags", Value::Int(1));
            n
        } else {
            let m = self.cherche(None, "BindingRemapper", |t, r| typ(t, r) == "BindingRemapper")?;
            self.o.t.cloner_simple(m, parent, index)?
        };
        fixer_classes(&mut self.o.t, n, &[]);
        sd_set(&mut self.o.t, n, "name", Value::from(""));
        sd_set(&mut self.o.t, n, "Mappings", Value::List(maps.iter().map(|(a, b, c)| mapping(a, b, *c)).collect()));
        self.style(n, css)?;
        Ok(n)
    }

    /// modèle de FM inclus tel quel sous `parent` (patron = un gabarit de `s`)
    pub fn inclure(&mut self, s: &Ouvert, r: i64, parent: i64, modele: &str, guid: &str) -> Result<i64> {
        let c = self.o.t.cloner_externe(&s.t, r, parent, None)?;
        self.gabarit(c, modele, guid);
        Ok(c)
    }

    pub fn gabarit(&mut self, c: i64, modele: &str, guid: &str) {
        let t = &mut self.o.t;
        if let Some(e) = t.elem_mut(c) {
            e.set("m_TemplateAlias", Value::from(modele));
        }
        sd_set(t, c, "templateId", Value::from(modele));
        sd_set(t, c, "name", Value::from(""));
        fixer_classes(t, c, &[]);
        let d = t.document_mut();
        if d.get("m_Usings").is_none() {
            d.set("m_Usings", Value::List(vec![]));
        }
        if let Some(us) = d.get_mut("m_Usings").and_then(Value::as_list_mut) {
            if !us.iter().any(|u| txt(u, "alias") == modele) {
                us.push(mapv(vec![
                    ("alias", Value::from(modele)),
                    ("path", Value::from(guid)),
                    ("asset", mapv(vec![("m_FileID", Value::Int(0)), ("m_PathID", Value::Int(0))])),
                ]));
            }
        }
    }

    // ---------- textes
    pub fn texte(&mut self, parent: i64, classes: &[&str], css: Css) -> Result<i64> {
        let (s, r) = self.trouver(PANNEAU, "SIText", |t, r| typ(t, r) == "SIText")?;
        let x = self.o.t.cloner_externe(&s.t, r, parent, None)?;
        fixer_classes(&mut self.o.t, x, classes);
        sd_set(&mut self.o.t, x, "name", Value::from(""));
        self.style(x, css)?;
        Ok(x)
    }

    /// texte à nous, liaison d'un SIText de FM (trouvé par son texte d'aperçu) : même donnée, même traduction
    pub fn texte_de(&mut self, modele: &str, debug: &str, parent: i64, classes: &[&str], css: Css) -> Result<i64> {
        self.texte_si(modele, debug, parent, classes, css, |sd| txt(sd, "DebugDisplay").trim() == debug)
    }

    /// pareil, trouvé par les octets de sa liaison
    pub fn texte_octets(&mut self, modele: &str, cle: &str, parent: i64, classes: &[&str], css: Css) -> Result<i64> {
        self.texte_si(modele, cle, parent, classes, css, |sd| {
            sd.get("TextBinding").is_some_and(|b| contient(&args_liaison(b), cle))
        })
    }

    pub fn texte_si(
        &mut self, modele: &str, quoi: &str, parent: i64, classes: &[&str], css: Css, pred: impl Fn(&Value) -> bool,
    ) -> Result<i64> {
        let s = self.source(modele)?;
        let liaison = s
            .t
            .toutes_refs()
            .filter_map(|r| r.get("data"))
            .find(|d| d.get("TextBinding").is_some_and(|b| b.as_map().is_some()) && pred(d))
            .and_then(|d| d.get("TextBinding"))
            .cloned()
            .ok_or_else(|| absent(format!("{modele} : texte « {quoi} »")))?;
        let x = self.texte(parent, classes, css)?;
        sd_set(&mut self.o.t, x, "TextBinding", liaison);
        sd_set(&mut self.o.t, x, "TextBinding_UxmlAttributeFlags", Value::Int(1));
        Ok(x)
    }

    pub fn texte_lie(&mut self, chemin: &str, parent: i64, classes: &[&str], css: Css) -> Result<i64> {
        let x = self.texte(parent, classes, css)?;
        if let Some(b) = self.o.t.sd_mut(x).and_then(|d| d.get_mut("TextBinding")) {
            lier(b, chemin);
        }
        Ok(x)
    }

    /// texte traduit par FM d'après son numéro, sur la liaison du texte `debug` de `modele`
    pub fn texte_id(&mut self, modele: &str, debug: &str, numero: i32, parent: i64, classes: &[&str], css: Css) -> Result<i64> {
        let x = self.texte_de(modele, debug, parent, classes, css)?;
        let vf = self.o.t.sd_mut(x).and_then(|d| va_mut(d, &["TextBinding", "m_visualFunction"])).ok_or_else(|| absent(debug))?;
        let mut args = arguments_de(vf)?;
        let mut n = 0;
        for a in args.iter_mut() {
            let (ty, j) = arg_type(a)?;
            if ty.ends_with("TranslationID]") {
                a.truncate(j);
                a.extend(numero.to_le_bytes());
                a.extend(b"\x01\x08UIPicker");
                n += 1;
            }
        }
        if n != 1 {
            return Err(absent(format!("{modele} : numéro du texte « {debug} »")));
        }
        poser_arguments(vf, &args);
        Ok(x)
    }

    pub fn texte_fixe(&mut self, texte: &str, parent: i64, classes: &[&str], css: Css) -> Result<i64> {
        let x = self.texte(parent, classes, css)?;
        if let Some(sd) = self.o.t.sd_mut(x) {
            fixer_texte(sd, texte);
        }
        Ok(x)
    }

    pub fn titre_carte(&mut self, parent: i64, texte: &str) -> Result<i64> {
        self.texte_fixe(texte, parent, &STYLE_TITRE, css! { "font-size" => TITRE, "margin-bottom" => 6, "flex-shrink" => 0 })
    }

    pub fn titre_fm(&mut self, parent: i64, modele: &str, debug: &str) -> Result<i64> {
        self.texte_de(modele, debug, parent, &STYLE_TITRE, css! { "font-size" => TITRE, "margin-bottom" => 6, "flex-shrink" => 0 })
    }

    pub fn textes(&mut self, r: i64, css: Css) -> Result<()> {
        for x in self.o.t.parcours(Some(r)) {
            if typ(&self.o.t, x) == "SIText" {
                self.style(x, css.clone())?;
            }
        }
        Ok(())
    }

    pub fn sans_traits(&mut self, racine: i64) {
        for r in self.o.t.parcours(Some(racine)) {
            if self.o.t.template_alias(r).starts_with("layout-divider") {
                self.o.t.retirer(r);
            }
        }
    }

    // ---------- clics
    /// événement « ouvrir l'écran » d'un bouton de FM
    pub fn ecran(&self, quoi: &str) -> Result<Value> {
        let (_, modele, guid) = self.ecrans.iter().find(|e| e.0 == quoi).ok_or_else(|| absent(quoi))?;
        self.vers_ecran(modele, guid)
    }

    pub fn vers_ecran(&self, modele: &str, guid: &str) -> Result<Value> {
        let s = self.source(modele)?;
        let ev = s
            .t
            .toutes_refs()
            .filter_map(|r| va(r, &["data", "Events"]))
            .find(|e| e.get("m_bytes").and_then(octets).is_some_and(|b| contient(&b, guid)))
            .cloned();
        ev.ok_or_else(|| absent(format!("{modele} : bouton vers l'écran {guid}")))
    }

    /// toute la tuile est un bouton : voile au survol, éclair au clic, aucun signe au repos
    pub fn cliquable(&mut self, tu: i64, quoi: &str, ev: Value) -> Result<()> {
        self.survol(tu)?;
        bouton_plein(&mut self.o, self.src, tu, &format!("{}-{quoi}", self.prefixe), ev)?;
        Ok(())
    }

    /// comme la carte de l'entraîneur : binding -> Team.Manager, copié dans le choix
    pub fn cliquable_entraineur(&mut self, tu: i64, quoi: &str, gabarit: Value) -> Result<()> {
        self.survol(tu)?;
        let s = self.remap(tu, &[("binding", "Team.Manager", TYPE_PERSONNE)], vec![])?;
        etendu(&mut self.o, s)?;
        bouton_plein(&mut self.o, self.src, s, &format!("{}-{quoi}", self.prefixe), copie_ev(&gabarit, "binding", SELECTION))?;
        Ok(())
    }

    /// le bouton passe derrière le contenu (qui laisse passer la souris), pour garder les photos cliquables
    pub fn cliquable_dessous(&mut self, tu: i64, quoi: &str, ev: Value) -> Result<()> {
        let contenu = self.o.t.enfants(tu);
        self.cliquable(tu, quoi, ev)?;
        for k in contenu {
            for x in self.o.t.parcours(Some(k)) {
                if self.o.t.sd(x).is_some_and(|d| d.get("pickingMode").is_some()) {
                    sans_clic(&mut self.o.t, x);
                }
            }
            self.o.t.deplacer(k, tu, None)?;
        }
        Ok(())
    }

    fn survol(&mut self, tu: i64) -> Result<()> {
        ajouter_classes(&mut self.o.t, tu, &[&classe("carte")]);
        calque(&mut self.o, self.src, tu, "", css_survol(), &[&classe("voile")])?;
        Ok(())
    }

    // ---------- morceaux communs aux écrans de la Dynamique
    pub fn si_entier(&mut self, parent: i64, chemin: &str, op: i32, val: i32) -> Result<i64> {
        visible_entier(&mut self.o, self.src, parent, chemin, op, val, "")
    }

    /// zone haute de `base` px + `ligne` px par élément (`nombre` = un entier de FM, `max` au plus) ; son contenu se pose avec
    /// `plein()` : une liste de FM n'a pas de hauteur à elle, des cales donnent la sienne à la zone
    pub fn zone_selon_nombre(&mut self, parent: i64, nombre: &str, base: f64, ligne: f64, max: i32) -> Result<i64> {
        let z = self.colonne(parent, css! { "align-self" => "stretch", "flex-shrink" => 1, "min-height" => 0 })?;
        self.boite(z, css! { "height" => base, "flex-shrink" => 0 }, &[])?;
        for k in 0..max {
            let v = self.si_entier(z, nombre, crate::hierarchie::OP_SUP, k)?;
            self.boite(v, css! { "height" => ligne, "flex-shrink" => 0 }, &[])?; // sur le SIVisible, FM ignore la hauteur
        }
        Ok(z)
    }

    pub fn si(&mut self, parent: i64, chemin: &str, inverse: bool) -> Result<i64> {
        visible_direct(&mut self.o, self.src, parent, chemin, inverse, "")
    }

    /// visage de FM selon « data.CurrentDynamicSupportLevel » : un seul des huit est affiché
    pub fn visage(&mut self, parent: i64, css: Css) -> Result<i64> {
        let base = css! { "width" => VISAGE_TAILLE, "height" => VISAGE_TAILLE, "flex-shrink" => 0 };
        let b = self.boite(parent, fus(base, css), &[])?;
        for (niveau, n) in VISAGES {
            let v = self.si_entier(b, "data.CurrentDynamicSupportLevel", OP_EGAL, niveau)?;
            let image = format!("scaling-icons-morale-happiness-{n}-size-medium-24px-filled-false");
            self.boite(v, css! { "flex-shrink" => 0 }, &[&image])?;
        }
        Ok(b)
    }

    /// flèche d'évolution : sans place si rien n'a changé (sinon le texte n'est pas au milieu)
    pub fn fleches(&mut self, parent: i64, css: Css) -> Result<()> {
        for (op, seuil) in [(crate::hierarchie::OP_SUP, 0), (OP_INF_EGAL, -1)] {
            let v = self.si_entier(parent, "data.DynamicSupportValueChange", op, seuil)?;
            self.copier(PANNEAU, "flèche", v, css.clone(), |t, r| {
                typ(t, r) == "SIImage" && t.classes(r).iter().any(|c| c == "ui-concepts-size-small")
            })?;
        }
        Ok(())
    }

    /// les barres de FM (240 px fixes) prennent la largeur de leur tuile
    pub fn barres(&mut self, racine: i64) -> Result<()> {
        for r in self.o.t.parcours(Some(racine)) {
            if typ(&self.o.t, r) != "SIProgressBar" {
                continue;
            }
            self.style(r, css! { "flex-grow" => 1, "flex-shrink" => 1, "margin-right" => 8 })?;
            let p = self.o.t.parent_de(r);
            for p in [p, p.and_then(|p| self.o.t.parent_de(p))].into_iter().flatten() {
                if self.o.t.classes(p).iter().any(|c| c == "row-direction-normal") {
                    self.style(p, css! { "align-self" => "stretch", "flex-grow" => 1 })?;
                }
            }
        }
        Ok(())
    }

    // ---------- même page dans les 3 tailles
    /// versions par taille d'affichage -> celle du Petit, toujours
    pub fn un_seul_mode(&mut self, racine: i64) -> Result<()> {
        const PETIT: i32 = 2;
        for v in self.o.t.parcours(Some(racine)) {
            if typ(&self.o.t, v) != "SIVisible" {
                continue;
            }
            let Some(b) = self.o.t.sd(v).and_then(|d| d.get("Binding")).cloned() else { continue };
            if !contient(&args_liaison(&b), MODE_AFFICHAGE) {
                continue;
            }
            let mut vf = b.get("m_visualFunction").cloned().unwrap_or(Value::None);
            let mut args = arguments_de(&vf)?;
            let (mut io, mut ik) = (None, None);
            for (i, a) in args.iter().enumerate() {
                let ty = arg_type(a)?.0;
                if io.is_none() && ty.ends_with("ComparisonOperator]") {
                    io = Some(i);
                } else if ik.is_none() && ty == "SI.VisualScripting.Int32VisualArg" {
                    ik = Some(i);
                }
            }
            let (Some(io), Some(ik)) = (io, ik) else { return Err(absent("condition de taille d'affichage")) };
            let entier = |a: &[u8]| -> Result<i32> {
                let j = arg_type(a)?.1;
                a.get(j..j + 4).map(|x| i32::from_le_bytes([x[0], x[1], x[2], x[3]])).ok_or_else(|| absent("entier"))
            };
            let (op, k) = (entier(&args[io])?, entier(&args[ik])?);
            if [PETIT < k, PETIT <= k, PETIT == k, PETIT >= k, PETIT > k, PETIT != k].get(op as usize) == Some(&true) {
                args[io] = valeur(&args[io], &3i32.to_le_bytes())?; // taille >= 0 : toujours
                args[ik] = valeur(&args[ik], &0i32.to_le_bytes())?;
                poser_arguments(&mut vf, &args);
                if let Some(b) = self.o.t.sd_mut(v).and_then(|d| d.get_mut("Binding")) {
                    b.set("m_visualFunction", vf);
                }
            } else {
                self.o.t.retirer(v);
            }
        }
        Ok(())
    }

    /// aiguillage de FM sur la taille d'affichage (enfant choisi par position : Grand, Moyen, Petit), vide
    pub fn aiguillage(&mut self, modele: Option<&str>, parent: i64, nom: &str) -> Result<i64> {
        let sw = self.copier(modele.unwrap_or(AIGUILLAGE), "aiguillage", parent, vec![], |t, r| typ(t, r) == "BindableSwitchElement")?;
        vider(&mut self.o.t, sw);
        if let Some(sd) = self.o.t.sd_mut(sw) {
            sd.set("name", Value::from(nom));
            if let Some(b) = sd.get_mut("Binding") {
                b.set("m_kind", Value::Int(1));
                poser(b, &["m_direct", "Path", "m_path"], Value::from(MODE_AFFICHAGE));
            }
            if sd.get("AlwaysInstantiate").is_some() {
                sd.set("AlwaysInstantiate", Value::Int(0));
            }
        }
        Ok(sw)
    }

    /// taille `x` / `y` ; centrée sur elle-même (origine = milieu)
    pub fn echelle(&mut self, r: i64, x: f64, y: f64) -> Result<()> {
        let mut props = regle_de(&self.o, r)?;
        props.push((ECHELLE, String::new(), vec![(2, Value::Float(x)), (2, Value::Float(y))]));
        poser_regle(&mut self.o, r, &props)
    }

    /// élément plus grand que sa place puis réduit d'autant (décalé de la moitié de ce qui dépasse)
    pub fn reduire(&mut self, r: i64, x: f64, y: f64, css: Css) -> Result<()> {
        let base = css! {
            "position" => "absolute", "width" => pct(100.0 / x), "height" => pct(100.0 / y),
            "left" => pct((100.0 - 100.0 / x) / 2.0), "top" => pct((100.0 - 100.0 / y) / 2.0),
        };
        self.style(r, fus(base, css))
    }
}
