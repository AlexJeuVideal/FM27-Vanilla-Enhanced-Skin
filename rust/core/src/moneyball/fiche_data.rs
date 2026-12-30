//! Fiche joueur, bouton « Data » (essai Python v8, validé le 2026-12-22) : un clic = tout le gros bloc devient les graphiques
//! du joueur (page Prestation de FM), un autre clic = la fiche. Une barre de catégories, une ligne de graphiques (nuages, puis
//! polygones et le reste), un seul graphique dessous, à la taille de la place.
//!
//! Posé PAR-DESSUS la fiche (fiche_stats90 ou mode Moneyball) : tout tient dans une enveloppe, retirer la défait. Les boutons
//! et l'aiguilleur de graphiques sont 3 modèles de FM cités par rien, réécrits (`LIBRES`) ; retirer les remet.
//! FMScatterChart n'efface ses points que DÉBRANCHÉ : les données d'un graphique ne changent jamais, une branche chacun.

use super::*;
use crate::ecrans::data_hub::{ACCENT, MARQUES as MARQUES_HUB};
use crate::ecrans::{absent, css, fus, selecteur, Contexte, Css, Ecran, Pose};
use crate::hierarchie::{pct, plein, regle_vide, sans_clic, vider, visible_entier, OP_EGAL};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

const VERSION_FD: i64 = 15;
/// px, boutons des catégories ; FM calcule combien par ligne
const LARGEUR_CATEGORIE: f64 = 170.0;
const HAUTEUR_PUCE: f64 = 32.0;
/// px d'accent autour du graphique choisi
const LISERE: f64 = 2.0;
/// px entre les nuages et les polygones
const ECART_POLYGONES: f64 = 18.0;
/// branches prévues (vu en jeu : 5 et 5)
const MAX_CATEGORIES: usize = 8;
const MAX_GRAPHIQUES: usize = 8;
/// n° de bouton : 0 = vide (départ neutre), puis les nuages, puis le reste. Sans lui, une liste qui commence par un polygone
/// gardait son cadre vide au premier affichage (joueurs prêtés, vu le 2026-12-25)
const PREMIER_NUAGE: usize = 1;
const PREMIER_AUTRE: usize = PREMIER_NUAGE + MAX_GRAPHIQUES;
/// px, taille de FM des grands graphiques (nuage et polygone prennent toute la place)
const GRAND: (f64, f64) = (968.0, 640.0);
/// polygone : rayon en % du petit côté de sa place, px jusqu'aux noms (FM : 35, 15)
const RAYON: f64 = 33.0;
const ECART_NOMS: f64 = 10.0;
/// px, colonne de gauche (analyste, résumé)
const COLONNE_TEXTE: f64 = 240.0;
/// px, nom de l'axe vertical, une fois tourné : sa hauteur
const LARGEUR_AXE: f64 = 330.0;
const ICONE_DATA: &str = "game-concepts-stats_small";
const HAUTEUR_BOUTON: f64 = 26.0;
/// px laissés à droite de la barre des catégories
const PLACE_BOUTON: f64 = 110.0;
/// mode Moneyball, écran Data : px du haut et du bord droit = la place du bouton sur la fiche (à droite d'Infos : colonne
/// Pour / Contre de 460 px + trait + marges), pour revenir sans bouger la souris
const PLACE_MB: (f64, f64) = (10.0, 507.0);
const NUAGE: &str = "SCATTER_GRAPH";
const POLYGONE: &str = "SPIDERCHART";
/// le nuage : 4 points dessinés (gauche, haut), pas d'icône chez FM
const POINTS: [(f64, f64); 4] = [(1.0, 10.0), (6.0, 4.0), (10.0, 11.0), (13.0, 1.0)];
/// fond, fond choisi, couleur vive ; « » = les autres genres (zones, tirs…)
type Teintes = [[f64; 3]; 3];
const GENRES_GRAPHE: [(&str, Teintes); 3] = [
    ("", [[0.17, 0.19, 0.23], [0.32, 0.36, 0.43], [0.66, 0.70, 0.77]]),
    (POLYGONE, [[0.06, 0.23, 0.22], [0.06, 0.45, 0.41], [0.13, 0.88, 0.78]]),
    (NUAGE, [[0.19, 0.16, 0.33], [0.40, 0.28, 0.72], [0.71, 0.62, 1.0]]),
];
/// Noms de FM de la catégorie (FM n'en donne pas de numéro) -> genre du Moneyball, même couleur (None : vert) ; nom inconnu
/// (autre langue du jeu) = gris
const CATEGORIES: [(&[&str], Option<&str>); 6] = [
    (&["Général"], None),
    (&["Défense"], Some("Défense")),
    (&["Créativité"], Some("Création")),
    (&["Buts inscrits"], Some("Attaque")),
    (&["Possession"], Some("Physique")),
    (&["Gardiens"], Some("Gardien")),
];
const VERT: [f64; 3] = [0.45, 0.80, 0.42];
const SOMBRE: [f64; 3] = [0.13, 0.15, 0.19];

const SOURCE: &str = "PlayerPerformanceDataBlock_16x8";
const NOM_FD: &str = "UIPickerFicheData";
const VARIABLE: &str = "uipickerfichedata";
const PREFIXE_FD: &str = "uipicker-fiche-data";
/// notre classe, et celle de l'essai Python (à reconnaître pour la refaire ou la défaire)
const MARQUES_FD: [&str; 2] = ["uipicker-fiche-data-v", "uipicker-essai-fiche-data-v"];
const LISTE: &str = "person.VisualisationDropDownData";
/// secours (page Prestation de FM, sans catégories) : FM ne donne `LISTE` qu'aux joueurs présents au club, pas aux prêtés
/// shortcut: les `MAX_GRAPHIQUES` premiers seulement, à agrandir si FM en donne plus en jeu
const LISTE_SECOURS: &str = "AnalysisVisualisations.ObservationsList";
/// (modèle libre réécrit, son GUID, paramètre, son type, texte affiché)
struct Puce {
    modele: &'static str,
    guid: &'static str,
    param: &'static str,
    ty: i64,
    texte: &'static str,
}
const CATEGORIE: Puce = Puce {
    modele: "AffiliateClubDetailsWidget",
    guid: "68d91102eaa32ee41a7ead2f54e0e128",
    param: "listData",
    ty: 1782666319,
    texte: "listData.ObservationsListCategory",
};
const GRAPHIQUE: Puce = Puce {
    modele: "PlayerSelectionButtonRow",
    guid: "9ba20e29efd5da643adbea750f9d768b",
    param: "datahubvisualisation",
    ty: 1899458632,
    texte: "datahubvisualisation.ObservationData.GraphType",
};
const VISUEL: (&str, &str) = ("AllPositionsMultiSelectTacticsPanel", "6c04d768b5365f8488d459f89acebd75");
const LIBRES: [&str; 3] = [CATEGORIE.modele, GRAPHIQUE.modele, VISUEL.0];
/// BindListItemUsingIndexToDestination
const FN_ELEMENT: &str = "21ee6b430323a494099e32901c5497cb";
const SOURCE_TEXTE_EGAL: &str = "NonPlayerAttributesBlock";
const FN_TEXTE_EGAL: &str = "240779c127ba1174a812adf0be56e006";
/// aiguille chaque genre de graphique
const TUILE: &str = "AnalyticsDynamicDataTile_4x4";
/// genre -> (grand graphique de FM, nom de son paramètre s'il diffère) ; les autres gardent leur tuile
const GRANDS_FM: [(&str, &str, Option<&str>); 5] = [
    (NUAGE, "ScatterGraphBlock_12x8", None),
    (POLYGONE, "OnThePitchSpiderGraphBlock", None),
    ("ZONE_MAP", "ZoneMapBlock", None),
    ("SHOT_MAP", "OnThePitchShotMapGraphBlock", Some("shotmap")),
    ("FIRST_CONTACT_ZONE_MAP", "FirstContactZoneMapBlock", Some("firstcontactzone")),
];
const REMPLIR: [&str; 2] = ["flex-grow-class", "align-self-stretch"];
const BARRE: &str = "uipicker-fd-barre";
const FOND: &str = "uipicker-fd-fond";
const CLASSE_NUAGE: &str = "uipicker-fd-nuage";
const OP_DIFFERENT: i32 = 5;
const OP_SUP: i32 = 4;
const FOND_ID: i64 = 458752;
const TEINTE_ID: i64 = 196610;
const TEXTE_CENTRE: i64 = 65546;
const LARGEUR_BORD: i64 = 262148;
/// StyleValueKeyword.Auto
const AUTO: i64 = 2;

pub const ECRAN: Ecran =
    Ecran { nom: "fiche_data", parent: None, appliquer, retirer: retirer_fd, bundles: &[], autres: None };

/// toutes les teintes de boutons, dans l'ordre de leur classe (`FOND`-n)
fn teintes() -> Vec<Teintes> {
    let melange = |c: [f64; 3], k: f64| std::array::from_fn(|i| SOMBRE[i] + (c[i] - SOMBRE[i]) * k);
    let vive = |g: Option<&str>| g.and_then(|g| GENRES.iter().find(|x| x.0 == g)).map_or(VERT, |x| x.1);
    let cats = CATEGORIES.iter().map(|(_, g)| [0.24, 0.52, 1.0].map(|k| melange(vive(*g), k)));
    GENRES_GRAPHE.iter().map(|g| g.1).chain(cats).collect()
}

fn op(c: [f64; 3]) -> Value {
    rgba(c, 1.0)
}

fn remplir_css() -> Css {
    css! { "flex-grow" => 1, "flex-shrink" => 1, "min-width" => 0, "min-height" => 0, "flex-direction" => "column" }
}

fn place() -> Css {
    css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "min-height" => 0 }
}

fn cotes(prefixe: &'static str, v: f64) -> Css {
    let noms: [&'static str; 4] = match prefixe {
        "padding" => ["padding-top", "padding-bottom", "padding-left", "padding-right"],
        _ => ["border-top-width", "border-bottom-width", "border-left-width", "border-right-width"],
    };
    noms.into_iter().map(|n| (n, Value::Float(v))).collect()
}

fn fin(t: &Modele, r: i64, f: &str) -> bool {
    typ(t, r).ends_with(f)
}

/// 1er enfant de la racine UXML (il porte la classe des modèles libres)
fn tete(t: &Modele) -> Option<i64> {
    t.racine().and_then(|r| t.enfants(r).first().copied())
}

fn marque(t: &Modele) -> bool {
    tete(t).is_some_and(|r| t.classes(r).iter().any(|c| MARQUES_FD.iter().any(|m| c.starts_with(m))))
}

fn exiger(r: Option<i64>, quoi: &str) -> Result<i64> {
    r.ok_or_else(|| absent(quoi))
}

/// sources de FM (état actuel : les tuiles d'ecran_data_hub quand il est posé)
struct Atl<'a> {
    c: &'a Contexte<'a>,
    fm: super::Sources,
    vis: crate::hierarchie::Sources,
    cache: RefCell<HashMap<String, Rc<Ouvert>>>,
    classe: String,
}

impl Atl<'_> {
    fn source(&self, nom: &str) -> Result<Rc<Ouvert>> {
        if let Some(o) = self.cache.borrow().get(nom) {
            return Ok(o.clone());
        }
        let o = Rc::new(self.c.l.ouvrir(nom, false)?.ok_or_else(|| absent(nom))?);
        self.cache.borrow_mut().insert(nom.into(), o.clone());
        Ok(o)
    }

    /// copie d'un seul élément de FM (`mb_fiche.copie`)
    fn coller(&self, t: &mut Modele, s: &Modele, r: i64, parent: i64, garder: bool) -> Result<i64> {
        let n = t.cloner_externe(s, r, parent, None)?;
        vider(t, n);
        finir_copie(t, n, garder);
        Ok(n)
    }

    fn coller_de(&self, t: &mut Modele, modele: &str, quoi: &str, parent: i64, pred: impl Fn(&Modele, i64) -> bool) -> Result<i64> {
        let s = self.source(modele)?;
        let r = exiger(premier(&s.t, None, pred), &format!("{modele} : {quoi}"))?;
        self.coller(t, &s.t, r, parent, false)
    }

    /// élément simple de FM, sans clic
    fn boite(&self, t: &mut Modele, parent: i64, classes: &[&str]) -> Result<i64> {
        let r = self.coller_de(t, SOURCE, "VisualElement", parent, |s, r| s.type_name(r) == "UnityEngine.UIElements.VisualElement")?;
        ajouter(t, r, classes);
        sans_clic(t, r);
        Ok(r)
    }

    fn visible(&self, o: &mut Ouvert, parent: i64, chemin: &str, op: i32, val: i32, nom: &str) -> Result<i64> {
        visible_entier(o, &self.vis, parent, chemin, op, val, nom)
    }
}

fn st(o: &mut Ouvert, r: i64, c: Css) -> Result<()> {
    regle(&mut o.f, &mut o.t, r, &c)
}

/// complète la règle de l'élément
fn plus_st(o: &mut Ouvert, r: i64, c: Css) -> Result<()> {
    o.f.styler(&mut o.t, r, &c)
}

fn drapeau(t: &mut Modele, r: i64, k: &str, v: Value) {
    sd_set(t, r, k, v);
    sd_set(t, r, &format!("{k}_UxmlAttributeFlags"), Value::Int(1));
}

/// règle « .a .b { … } » dans la feuille du modèle
fn regle_chaine(o: &mut Ouvert, chaine: &[&str], props: Vec<(i64, String, Vec<(i64, Value)>)>) -> Result<()> {
    let i = o.f.ajouter_regle(&props)?;
    let etapes: Vec<[(&str, i64); 1]> = chaine.iter().map(|c| [(*c, 3)]).collect();
    let refs: Vec<&[(&str, i64)]> = etapes.iter().map(|e| e.as_slice()).collect();
    selecteur(o, i, 1 + 10 * chaine.len() as i64, &refs);
    Ok(())
}

/// couleurs des boutons (normal, choisi) ; le style « choisi » de FM perd sa bordure, qui poussait le bouton
fn regles_barres(o: &mut Ouvert) -> Result<()> {
    regle_chaine(o, &[BARRE, ACCENT], vec![p(LARGEUR_BORD, 3, px(0.0))])?;
    for (i, [fond, choisi, _]) in teintes().into_iter().enumerate() {
        let cl = format!("{FOND}-{i}");
        regle_chaine(o, &[BARRE, &cl], vec![p(FOND_ID, 4, op(fond))])?;
        regle_chaine(o, &[BARRE, ACCENT, &cl], vec![p(FOND_ID, 4, op(choisi))])?;
    }
    Ok(())
}

fn par_nom(t: &Modele, nom: &str, dans: i64) -> Result<i64> {
    exiger(premier(t, Some(dans), |t, r| t.nom(r) == nom), &format!("#{nom}"))
}

// ---------------------------------------------------------------- variables et aiguillages
pub(crate) struct Outils {
    var: Value,
    element: Value,
}

fn outils(a: &Atl) -> Result<Outils> {
    outils_de(&|m| a.source(m))
}

pub(crate) fn outils_de(source: &dyn Fn(&str) -> Result<Rc<Ouvert>>) -> Result<Outils> {
    let data = |o: &Ouvert, cle: &str, ok: &dyn Fn(&Value) -> bool| {
        o.t.toutes_refs()
            .filter_map(|q| q.get("data")?.get(cle)?.as_list())
            .flat_map(|l| l.iter())
            .find(|v| ok(v))
            .cloned()
    };
    let var = data(&*source("DataHubCheckBoxDropdownRow")?, "ReferenceVariables", &|_| true);
    let element = data(&*source("PortalNewsTimedTile_6x4")?, "BindFunction", &|f| {
        f.get("m_target").and_then(|t| t.get("m_guid")).and_then(Value::as_str) == Some(FN_ELEMENT)
    });
    Ok(Outils { var: var.ok_or_else(|| absent("ReferenceVariable"))?, element: element.ok_or_else(|| absent("élément de liste"))? })
}

impl Outils {
    pub(crate) fn variable(&self, nom: &str, ty: i64) -> Value {
        let mut v = self.var.clone();
        v.set("m_type", mapv(&[("id", Value::Int(ty))]));
        v.set("m_initToNull", Value::Int(1));
        v.set("m_name", Value::from(nom));
        v
    }

    /// « élément n° rang de la liste -> variable »
    pub(crate) fn element_n(&self, liste: &str, dest: &str, rang: usize) -> Result<Value> {
        let mut f = self.element.clone();
        let mut args = args_fn(&f)?;
        if args.len() < 3 {
            return Err(absent("arguments de l'élément de liste"));
        }
        args[0].1 = chemin_arg(liste);
        args[1].1 = chemin_arg(dest);
        args[2].1 = (rang as i32).to_le_bytes().to_vec();
        poser_args_fn(&mut f, &args);
        Ok(f)
    }
}

/// BindingSetter de FM avec nos variables et fonctions
fn regleur(a: &Atl, o: &mut Ouvert, parent: i64, valeurs: Vec<Value>, refs: Vec<Value>, fns: Vec<Value>) -> Result<i64> {
    let r = copie(&mut o.t, &a.fm.regleur, parent, None, false, false)?;
    for (k, v) in [("ValueVariables", valeurs), ("ReferenceVariables", refs), ("BindFunction", fns)] {
        sd_set(&mut o.t, r, &format!("{k}_UxmlAttributeFlags"), Value::Int(i64::from(!v.is_empty())));
        sd_set(&mut o.t, r, k, Value::List(v));
    }
    ajouter(&mut o.t, r, &REMPLIR);
    st(o, r, remplir_css())?;
    Ok(r)
}

fn aiguillage(a: &Atl, o: &mut Ouvert, parent: i64, variable: &str) -> Result<i64> {
    let sw = copie(&mut o.t, &a.fm.aiguillage, parent, None, false, false)?;
    lier(&mut o.t, sw, variable, false);
    ajouter(&mut o.t, sw, &REMPLIR);
    st(o, sw, remplir_css())?;
    Ok(sw)
}

fn nom(quoi: impl std::fmt::Display) -> String {
    format!("{NOM_FD}{quoi}")
}

/// bouton de départ = 1er nuage, sinon 1er du reste ; en chaîne, sans jamais LIRE le n° choisi (sinon FM plante au clic)
fn depart_nuage(a: &Atl, o: &mut Ouvert, parent: i64) -> Result<i64> {
    let n = MAX_GRAPHIQUES;
    let entier = |k: String, v: usize| var(&k, &format!("Int|{v}|"));
    let mut vars = vec![entier(nom("Graphique"), 0), entier(nom("Nuage"), 1)];
    vars.extend((0..n).map(|i| entier(nom(format!("N{i}")), PREMIER_NUAGE + i)));
    vars.extend((1..=n).map(|i| entier(nom(format!("D{i}")), 0)));
    vars.extend([entier(nom("Vide"), 0), entier(nom("Autre"), PREMIER_AUTRE)]);
    let s = &a.fm.regleur;
    let modele = s
        .t
        .sd(s.r)
        .and_then(|d| d.get("BindFunction"))
        .and_then(Value::as_list)
        .and_then(|l| l.iter().find(|f| f.get("m_target").and_then(|t| t.get("m_guid")).and_then(Value::as_str) == Some(FN_REGLER_SI)))
        .cloned()
        .ok_or_else(|| absent("régleur"))?;
    // si G<g> est du genre voulu : `oui`, sinon `non` -> `dest`
    let si = |oui: String, non: String, dest: String, g: usize, operateur: i32| -> Result<Value> {
        let mut f = modele.clone();
        let mut args = args_fn(&f)?;
        let mut chemins = [oui, non, dest, nom(format!("G{g}.VisualisationCategory")), nom("Nuage")].into_iter();
        for x in args.iter_mut() {
            if contient(&x.0, b"BindingPath") {
                x.1 = chemin_arg(&chemins.next().ok_or_else(|| absent("régleur : chemin"))?);
            } else if x.0.ends_with(b"ComparisonOperator]") {
                x.1 = operateur.to_le_bytes().to_vec();
            } else if x.0 == T_BOOL {
                x.1 = vec![0];
            }
        }
        poser_args_fn(&mut f, &args);
        Ok(f)
    };
    let mut fns = vec![si(nom("Autre"), nom("Vide"), nom(format!("D{n}")), 0, OP_SUP)?];
    for i in (0..n).rev() {
        let dest = if i > 0 { nom(format!("D{i}")) } else { nom("Graphique") };
        fns.push(si(nom(format!("N{i}")), nom(format!("D{}", i + 1)), dest, i, OP_EGAL)?);
    }
    regleur(a, o, parent, vars, vec![], fns)
}

/// SIVisible de FM : nuages (genre 1) ou tout le reste (genre > 1 ; 0 = pas de graphique)
fn selon_genre(a: &Atl, o: &mut Ouvert, parent: i64, nuages: bool) -> Result<i64> {
    let v = a.coller_de(&mut o.t, TUILE, NUAGE, parent, |s, r| fin(s, r, "SIVisible") && s.nom(r) == NUAGE)?;
    let mut args = args_de(&o.t, v, "Binding")?;
    args.first_mut().ok_or_else(|| absent("genre"))?.1 = (if nuages { OP_EGAL } else { OP_SUP }).to_le_bytes().to_vec();
    poser_args(&mut o.t, v, "Binding", &args);
    Ok(v)
}

/// une ligne : nuages puis le reste ; un bouton par place, vide (donc sans largeur) quand le genre n'est pas le sien
fn ligne_graphiques(a: &Atl, o: &mut Ouvert, parent: i64) -> Result<()> {
    let serre = || css! { "flex-direction" => "column", "flex-shrink" => 1, "min-width" => 0 };
    let grp = copie(&mut o.t, &a.fm.groupe, parent, None, false, false)?;
    drapeau(&mut o.t, grp, "name", Value::from(nom("Ligne")));
    for k in ["SelectionBinding", "CurrentSelectedIdBinding"] {
        drapeau(&mut o.t, grp, k, mapv(&[("m_path", Value::from(nom("Graphique")))]));
    }
    ajouter(&mut o.t, grp, &["align-self-stretch-class", BARRE]);
    attacher(&mut o.t, grp);
    st(o, grp, css! {
        "flex-direction" => "row", "flex-shrink" => 0, "min-width" => 0, "height" => HAUTEUR_PUCE, "margin-top" => 6,
        "margin-bottom" => 8,
    })?;
    let s = a.source(TUILE)?;
    let rm_fm = exiger(premier(&s.t, None, |t, r| fin(t, r, "BindingRemapper")), "BindingRemapper")?;
    for code in 0..PREMIER_AUTRE + MAX_GRAPHIQUES {
        let b = copie(&mut o.t, &a.fm.bouton, grp, None, false, false)?;
        sd_set(&mut o.t, b, "Events", mapv(&[("m_bytes", Value::List(vec![]))]));
        sd_set(&mut o.t, b, "focusable", Value::Int(0));
        sd_set(&mut o.t, b, "focusable_UxmlAttributeFlags", Value::Int(0));
        let nu = css! {
            "height" => HAUTEUR_PUCE, "min-height" => 0, "background-color" => [0.0; 4], "margin-right" => 0,
            "margin-left" => if code == PREMIER_AUTRE { ECART_POLYGONES } else { 0.0 },
        };
        st(o, b, fus(fus(fus(serre(), nu), cotes("padding", 0.0)), cotes("border", 0.0)))?;
        if code < PREMIER_NUAGE {
            continue; // sans contenu : sans largeur
        }
        let (nuages, g) = (code < PREMIER_AUTRE, (code - PREMIER_NUAGE) % MAX_GRAPHIQUES);
        let rm = a.coller(&mut o.t, &s.t, rm_fm, b, false)?;
        let mut m = o
            .t
            .sd(rm)
            .and_then(|d| d.get("Mappings"))
            .and_then(Value::as_list)
            .and_then(<[Value]>::first)
            .cloned()
            .ok_or_else(|| absent("renvoi du graphique"))?;
        m.set("from", Value::from(GRAPHIQUE.param));
        m.set("to", mapv(&[("m_path", Value::from(nom(format!("G{g}"))))]));
        m.set("type", mapv(&[("id", Value::Int(GRAPHIQUE.ty))]));
        sd_set(&mut o.t, rm, "Mappings", Value::List(vec![m]));
        let genre = selon_genre(a, o, rm, nuages)?;
        let choisi = a.visible(o, genre, &nom("Graphique"), OP_EGAL, code as i32, "")?;
        let autre = a.visible(o, genre, &nom("Graphique"), OP_DIFFERENT, code as i32, "")?;
        for r in [rm, genre, choisi, autre] {
            st(o, r, serre())?;
        }
        // choisi = fond d'accent qui dépasse autour
        for (v, classes) in [(choisi, &[ACCENT][..]), (autre, &[])] {
            let b2 = a.boite(&mut o.t, v, classes)?;
            st(o, b2, fus(fus(serre(), css! { "margin-right" => 8 }), cotes("border", 0.0)))?;
            inclure(a, o, b2, GRAPHIQUE.modele, GRAPHIQUE.guid, serre(), &[])?;
        }
    }
    Ok(())
}

/// modèle libre inclus (patron : un gabarit de la tuile de FM)
fn inclure(a: &Atl, o: &mut Ouvert, parent: i64, modele: &str, guid: &str, c: Css, classes: &[&str]) -> Result<()> {
    let s = a.source(TUILE)?;
    let g = exiger(premier(&s.t, None, |t, r| !t.template_alias(r).is_empty()), "gabarit")?;
    let n = o.t.cloner_externe(&s.t, g, parent, None)?;
    if let Some(e) = o.t.elem_mut(n) {
        e.set("m_TemplateAlias", Value::from(modele));
    }
    sd_set(&mut o.t, n, "templateId", Value::from(modele));
    o.t.set_classes(n, classes.iter().map(|x| x.to_string()).collect());
    st(o, n, c)?;
    let d = o.t.document_mut();
    if d.get("m_Usings").is_none() {
        d.set("m_Usings", Value::List(vec![]));
    }
    if let Some(us) = d.get_mut("m_Usings").and_then(Value::as_list_mut) {
        if !us.iter().any(|u| u.get("alias").and_then(Value::as_str) == Some(modele)) {
            let vide = mapv(&[("m_FileID", Value::Int(0)), ("m_PathID", Value::Int(0))]);
            us.push(mapv(&[("alias", Value::from(modele)), ("path", Value::from(guid)), ("asset", vide)]));
        }
    }
    Ok(())
}

/// liste de FM en boutons ; le choix = son n°, écrit dans la variable de la catégorie
fn barre(o: &mut Ouvert, parent: i64, grille: i64) -> Result<()> {
    let g = o.t.cloner(grille, parent, None)?;
    let mut args = args_de(&o.t, g, "VisualFuncBinding")?;
    args.iter_mut().find(|x| contient(&x.0, b"BindingPath")).ok_or_else(|| absent("liste de la barre"))?.1 = chemin_arg(LISTE);
    poser_args(&mut o.t, g, "VisualFuncBinding", &args);
    match o.t.sd_mut(g).and_then(|d| d.get_mut("ItemTemplate")) {
        Some(m) => {
            m.set("m_AssetGUID", Value::from(CATEGORIE.guid));
        }
        None => return Err(absent("ItemTemplate")),
    }
    for (k, v) in [
        ("name", Value::from(nom("Barre"))),
        ("ItemParamName", Value::from(CATEGORIE.param)),
        ("SelectionIndexBinding", mapv(&[("m_path", Value::from(nom("Categorie")))])),
        ("DisableSelection", Value::Int(0)),
        ("DefaultSelectFirstElement", Value::Int(1)),
        ("DeselectWhenSelectionInvalid", Value::Int(1)),
        ("SelectingSameItemDeselects", Value::Int(0)),
        ("SelectedStyle", Value::from(ACCENT)),
        ("Columns", Value::Int(0)),
        ("DynamicColumnsNumber", Value::Int(1)),
        ("FixedElementSize", Value::Float(LARGEUR_CATEGORIE)),
    ] {
        if o.t.sd(g).and_then(|d| d.get(k)).is_none() {
            return Err(absent(format!("GridSelector : {k}")));
        }
        drapeau(&mut o.t, g, k, v);
    }
    st(o, g, css! { "flex-grow" => 0, "flex-shrink" => 0, "margin-right" => PLACE_BOUTON, "margin-bottom" => 4 })?;
    ajouter(&mut o.t, g, &[BARRE]);
    attacher(&mut o.t, g);
    Ok(())
}

// ---------------------------------------------------------------- écran
/// identifiants des composants d'un élément (données à part)
fn composants(t: &Modele, r: i64) -> Vec<i64> {
    let l = t.sd(r).and_then(|d| d.get("m_components")).and_then(Value::as_list).unwrap_or(&[]);
    l.iter().filter_map(crate::modele::rid_de).collect()
}

/// une ligne de boutons et le graphique choisi, pour les graphiques de `liste`
fn graphiques(a: &Atl, o: &mut Ouvert, ou: &Outils, parent: i64, liste: &str) -> Result<()> {
    // chacun dans sa variable (G0, G1...)
    let g: Vec<String> = (0..MAX_GRAPHIQUES).map(|i| nom(format!("G{i}"))).collect();
    let refs = g.iter().map(|n| ou.variable(n, GRAPHIQUE.ty)).collect();
    // G0 en dernier : dès qu'il est là, les autres aussi
    let fns = g.iter().enumerate().rev().map(|(i, n)| ou.element_n(liste, n, i)).collect::<Result<Vec<_>>>()?;
    let rc = regleur(a, o, parent, vec![], refs, fns)?;
    // rien n'est construit avant les données (aiguillage de FM « objet présent ? ») : le départ se calcule en une fois
    let pret = a.coller_de(&mut o.t, "DataHubAnalyticsPopupWidget", "IsPlayerValid", rc, |s, r| s.nom(r) == "BindableSwitchElement-IsPlayerValid")?;
    lier(&mut o.t, pret, &g[0], false);
    sd_set(&mut o.t, pret, "name", Value::from(nom("Pret")));
    ajouter(&mut o.t, pret, &REMPLIR);
    st(o, pret, remplir_css())?;
    plain(&mut o.t, pret, None, &[], "")?; // 0 = pas encore
    let rc = plain(&mut o.t, pret, None, &REMPLIR, "")?;
    st(o, rc, remplir_css())?;
    let rc = depart_nuage(a, o, rc)?;
    ligne_graphiques(a, o, rc)?;
    let par_graphique = aiguillage(a, o, rc, &nom("Graphique"))?;
    plain(&mut o.t, par_graphique, None, &[], "")?; // bouton 0
    // nuages, puis polygones et reste
    for g in (0..MAX_GRAPHIQUES).chain(0..MAX_GRAPHIQUES) {
        let refs = vec![ou.variable(GRAPHIQUE.param, GRAPHIQUE.ty)];
        let rg = regleur(a, o, par_graphique, vec![], refs, vec![ou.element_n(liste, GRAPHIQUE.param, g)?])?;
        inclure(a, o, rg, VISUEL.0, VISUEL.1, remplir_css(), &REMPLIR)?;
    }
    Ok(())
}

/// message à nous sous celui de FM (souvent vide) : jamais un écran blanc
fn message_vide(a: &Atl, o: &mut Ouvert, parent: i64) -> Result<()> {
    let modele = exiger(premier(&o.t, Some(parent), |t, r| fin(t, r, "SIText")), "texte sans donnée")?;
    let texte = (a.c.tx)("Aucun graphique pour ce joueur", "No charts for this player");
    crate::staff::text_static(&mut o.t, modele, parent, &texte, None)?;
    Ok(())
}

/// `LISTE` vide : les graphiques de `LISTE_SECOURS`, sinon le message (`vide` = la branche « rien » de FM)
fn secours(a: &Atl, o: &mut Ouvert, ou: &Outils, vide: i64) -> Result<()> {
    let messages = o.t.enfants(vide);
    let s = a.source(SOURCE)?;
    let sw = a.coller(&mut o.t, &s.t, par_nom(&s.t, "HasDataSwitch", exiger(tete(&s.t), SOURCE)?)?, vide, false)?;
    let mut args = args_de(&o.t, sw, "Binding")?;
    args.iter_mut().find(|x| contient(&x.0, b"BindingPath")).ok_or_else(|| absent("liste de secours"))?.1 = chemin_arg(LISTE_SECOURS);
    poser_args(&mut o.t, sw, "Binding", &args);
    sd_set(&mut o.t, sw, "name", Value::from(nom("Secours")));
    o.t.set_classes(vide, REMPLIR.map(String::from).to_vec());
    ajouter(&mut o.t, sw, &REMPLIR);
    st(o, vide, remplir_css())?;
    st(o, sw, remplir_css())?;
    let rien = plain(&mut o.t, sw, None, &REMPLIR, &nom("Rien"))?; // 0 = liste vide
    let plein = plain(&mut o.t, sw, None, &REMPLIR, &nom("Prestation"))?; // 1
    st(o, rien, fus(remplir_css(), css! { "align-items" => "center", "justify-content" => "center" }))?;
    // la place de la barre des catégories, où est le bouton Data
    st(o, plein, fus(remplir_css(), css! { "padding-top" => HAUTEUR_PUCE + 4.0 }))?;
    for m in messages {
        o.t.deplacer(m, rien, None)?;
    }
    message_vide(a, o, rien)?;
    graphiques(a, o, ou, plein, LISTE_SECOURS)
}

/// copie du bloc de FM, qui lit `person` (celui de la fiche) au lieu de son paramètre `player`
fn ecran_data(a: &Atl, o: &mut Ouvert, parent: i64) -> Result<()> {
    let s = a.source(SOURCE)?;
    let racine = exiger(tete(&s.t), SOURCE)?;
    let bloc = o.t.cloner_externe(&s.t, racine, parent, None)?;
    o.t.copier_usings(&s.t, racine);
    o.f.copier_de(&s.f, &mut o.t, bloc)?;
    o.t.set_classes(bloc, vec![REMPLIR[0].into(), REMPLIR[1].into(), NOM_FD.into()]);
    st(o, bloc, fus(remplir_css(), css! { "overflow" => "hidden" }))?;
    let mut relies = 0;
    for rid in composants(&o.t, bloc) {
        let Some(d) = o.t.reference_mut(rid).and_then(|q| q.get_mut("data")) else { continue };
        for x in d.get_mut("Parameters").and_then(Value::as_list_mut).into_iter().flatten() {
            if x.get("name").and_then(Value::as_str) == Some("player") {
                x.set("name", Value::from("person"));
                relies += 1;
            }
        }
        for m in d.get_mut("Mappings").and_then(Value::as_list_mut).into_iter().flatten() {
            let ch = m.get("to").and_then(|x| x.get("m_path")).and_then(Value::as_str).unwrap_or("").to_string();
            let (debut, suite) = ch.split_at(ch.find('.').unwrap_or(ch.len()));
            let voulu = if m.get("from").and_then(Value::as_str) == Some("VisualisationList") {
                LISTE.to_string()
            } else if debut.eq_ignore_ascii_case("player") {
                format!("person{suite}")
            } else {
                continue;
            };
            if let Some(x) = m.get_mut("to") {
                x.set("m_path", Value::from(voulu));
            }
            relies += 1;
        }
    }
    let grille = premier(&o.t, Some(bloc), |t, r| fin(t, r, "GridSelector"));
    let cadre = premier(&o.t, Some(bloc), |t, r| t.nom(r) == "HasDataFrame");
    let (Some(grille), Some(cadre), 5) = (grille, cadre, relies) else {
        return Err(Error(format!("{SOURCE} : autre forme ({relies} liens sur 5)")));
    };
    let ou = outils(a)?;
    regles_barres(o)?;
    let reg = regleur(a, o, cadre, vec![var(&nom("Categorie"), "Int|0|")], vec![], vec![])?;
    barre(o, reg, grille)?;
    let par_categorie = aiguillage(a, o, reg, &nom("Categorie"))?;
    let graphes = format!("{}.ObservationsList", CATEGORIE.param);
    for c in 0..MAX_CATEGORIES {
        let refs = vec![ou.variable(CATEGORIE.param, CATEGORIE.ty)];
        let rc = regleur(a, o, par_categorie, vec![], refs, vec![ou.element_n(LISTE, CATEGORIE.param, c)?])?;
        graphiques(a, o, &ou, rc, &graphes)?;
    }
    for k in o.t.enfants(cadre) {
        if k != reg {
            o.t.retirer(k);
        }
    }
    // branches « rien » de FM : joueur pas supervisé (message), liste vide (secours)
    let donnees = exiger(o.t.parent_de(cadre), "HasDataSwitch")?;
    let pas_supervise = par_nom(&o.t, "NoInfoText", bloc)?;
    let vide = par_nom(&o.t, "NoInfoText", donnees)?;
    if pas_supervise == vide {
        return Err(absent("NoInfoText"));
    }
    message_vide(a, o, pas_supervise)?;
    secours(a, o, &ou, vide)
}

// ---------------------------------------------------------------- modèles libres : graphique, boutons
fn remplir(o: &mut Ouvert, elements: &[i64]) -> Result<()> {
    for &r in elements {
        plus_st(o, r, fus(place(), css! { "height-mot-cle" => AUTO, "align-self" => "stretch" }))?;
    }
    Ok(())
}

fn toute_la_place() -> Css {
    css! { "width" => pct(100.0), "height" => pct(100.0), "align-self" => "stretch" }
}

/// nuage de points : toute la place au lieu de 968 x 640 ; hauteur rendue aux points
fn etirer_nuage(o: &mut Ouvert, bloc: i64) -> Result<()> {
    let carte = par_nom(&o.t, "Card", bloc)?;
    let contenu = par_nom(&o.t, "Content", carte)?;
    for r in [bloc, carte, contenu] {
        plus_st(o, r, fus(toute_la_place(), css! { "flex-shrink" => 1, "min-height" => 0 }))?;
    }
    plus_st(o, carte, cotes("padding", 8.0))?;
    let (corps, section) = (par_nom(&o.t, "BodyContent", carte)?, par_nom(&o.t, "GraphSection", carte)?);
    let dedans = par_nom(&o.t, "Content", section)?;
    remplir(o, &[corps, section, dedans])?;
    plus_st(o, section, css! { "padding-top" => 8, "padding-bottom" => 8 })?;
    // titre et légende : en haut de la colonne de gauche, le logo FM en moins
    let (entete, colonne) = (par_nom(&o.t, "Header", section)?, par_nom(&o.t, "SummaryContent", carte)?);
    for k in o.t.enfants(entete) {
        if fin(&o.t, k, "SIImage") {
            o.t.retirer(k);
        }
    }
    o.t.deplacer(entete, colonne, Some(0))?;
    plus_st(o, entete, css! { "margin-bottom" => 12, "flex-shrink" => 0 })?;
    for r in o.t.parcours(Some(entete)) {
        if r != entete {
            plus_st(o, r, css! { "flex-shrink" => 1, "max-width" => COLONNE_TEXTE, "white-space" => "normal" })?;
        }
    }
    let boite = par_nom(&o.t, "scatter_chart", section)?;
    plus_st(o, boite, fus(place(), css! { "height" => 0, "width" => pct(96.0), "margin-left" => 28 }))?;
    let x = par_nom(&o.t, "XAxisText", section)?;
    plus_st(o, x, css! { "width" => pct(100.0), "flex-shrink" => 0 })?;
    // axe vertical : centré sur la hauteur du graphique, tourné sur lui-même (FM : posé à 480 px du haut)
    let y = par_nom(&o.t, "YAxisText", section)?;
    let bande = plain(&mut o.t, dedans, None, &[], "")?;
    st(o, bande, css! {
        "position" => "absolute", "top" => 0, "left" => 0, "bottom" => 24, "width" => 24, "align-items" => "center",
        "justify-content" => "center",
    })?;
    o.t.deplacer(y, bande, None)?;
    let tourne = crate::ecrans::regle_de(o, y)?.into_iter().filter(|q| [ROTATE, TEXTE_CENTRE].contains(&q.0)).collect();
    poser_regle(&mut o.f, &mut o.t, y, tourne)?;
    plus_st(o, y, css! { "width" => LARGEUR_AXE, "flex-shrink" => 0 })?;
    o.t.set_classes(y, ["body-md-strong", "global-text-primary", "content-no-wrap", "content-ellipsis"].map(String::from).to_vec());
    // mots des coins : sans leurs marges de 8 px (4 fois en hauteur)
    ajouter(&mut o.t, bloc, &[CLASSE_NUAGE]);
    attacher(&mut o.t, bloc);
    let sans = ["margin-top", "margin-bottom"].map(|m| p(pid(m), 3, px(0.0))).to_vec();
    regle_chaine(o, &[CLASSE_NUAGE, "margin-global-gap-regular"], sans)
}

fn enfant(t: &Modele, r: i64, i: usize) -> Result<i64> {
    exiger(t.enfants(r).get(i).copied(), "polygone de FM : autre forme, élément")
}

/// polygone : redessiné par FM à la taille de sa place (rayon en %), dans une carte comme celle du nuage
fn etirer_polygone(o: &mut Ouvert, bloc: i64) -> Result<()> {
    let carte = par_nom(&o.t, "card-states-spider-graph", bloc)?;
    let cadre = par_nom(&o.t, "frames-attributes-full-frame-min-res", carte)?;
    plus_st(o, bloc, toute_la_place())?;
    ajouter(&mut o.t, carte, &["border-radius-global-border", "border-color-global-border-color", "border-width-global-border-regular"]);
    let f1 = enfant(&o.t, cadre, 0)?;
    let corps = par_nom(&o.t, "BodyContent", cadre)?;
    remplir(o, &[carte, cadre, f1, corps])?;
    plus_st(o, carte, cotes("padding", 8.0))?;
    let (colonne, champ) = (enfant(&o.t, corps, 0)?, enfant(&o.t, corps, 1)?);
    retirer_classes(&mut o.t, colonne, &["width-30-percent"]);
    plus_st(o, colonne, css! { "width" => COLONNE_TEXTE, "flex-shrink" => 0 })?;
    remplir(o, &[champ])?;
    plus_st(o, champ, css! { "padding-top" => 0, "padding-bottom" => 0 })?;
    let (entete, sw) = (enfant(&o.t, champ, 0)?, enfant(&o.t, champ, 1)?);
    let donnees = par_nom(&o.t, "HasData", sw)?;
    let (rangee, legende) = (enfant(&o.t, donnees, 0)?, enfant(&o.t, donnees, 1)?);
    let comparaison = enfant(&o.t, rangee, 0)?;
    let vis = enfant(&o.t, comparaison, 0)?;
    let toile = enfant(&o.t, vis, 0)?;
    remplir(o, &[sw, donnees, rangee, comparaison])?;
    // un SIVisible n'étire pas son contenu : en absolu
    for r in [vis, toile] {
        plus_st(o, r, css! { "position" => "absolute", "top" => 0, "left" => 0, "right" => 0, "bottom" => 0 })?;
    }
    retirer_classes(&mut o.t, toile, &["margin-bottom-global-gap-large"]);
    sd_set(&mut o.t, toile, "SpiderChartRadiusPercentage", Value::Float(RAYON));
    sd_set(&mut o.t, toile, "LabelDistanceFromChart", Value::Float(ECART_NOMS));
    // titre et légende dans les coins libres, dessinés après le polygone
    o.t.deplacer(entete, champ, None)?;
    plus_st(o, entete, css! { "position" => "absolute", "top" => 10, "left" => 14, "right" => 14, "margin-bottom" => 0 })?;
    plus_st(o, legende, css! {
        "position" => "absolute", "left" => 14, "bottom" => 10, "flex-direction" => "column", "align-items" => "flex-start",
    })?;
    o.t.set_classes(legende, vec![]);
    Ok(())
}

/// BindingRoot -> BindingExpect : un modèle inclus ne lit les données du parent qu'avec cette racine
fn racine_incluse(t: &mut Modele, zone: i64) -> Result<()> {
    for rid in composants(t, zone) {
        let Some(q) = t.reference_mut(rid) else { continue };
        let cl = q.get("type").and_then(|x| x.get("class")).and_then(Value::as_str).unwrap_or("").to_string();
        if !cl.starts_with("BindingRootComponent") {
            continue;
        }
        if let Some(ty) = q.get_mut("type") {
            ty.set("class", Value::from(cl.replace("BindingRoot", "BindingExpect")));
        }
        let d = q.get("data").cloned().unwrap_or(Value::None);
        // showPinned : jamais fourni ici
        let params = d.get("Parameters").and_then(Value::as_list).unwrap_or(&[]);
        let params = params.iter().filter(|x| x.get("name").and_then(Value::as_str) != Some("showPinned")).cloned().collect();
        q.set(
            "data",
            mapv(&[
                ("uxmlAssetId", d.get("uxmlAssetId").cloned().unwrap_or(Value::Int(0))),
                ("Parameters_UxmlAttributeFlags", Value::Int(1)),
                ("Parameters", Value::List(params)),
            ]),
        );
        return Ok(());
    }
    Err(absent(format!("{TUILE} : racine BindingRoot")))
}

/// l'aiguilleur de genres de la tuile de FM (mêmes paramètres), avec les GRANDS graphiques dedans
fn visuel(a: &Atl) -> Result<Ouvert> {
    let mut o = a.c.original(VISUEL.0, &marque)?;
    let (tuile, cadre) = (a.source(TUILE)?, a.source(SOURCE)?);
    let s = &tuile.t;
    let haut = exiger(o.t.racine(), VISUEL.0)?;
    vider(&mut o.t, haut);
    let zone = o.t.cloner_externe(s, exiger(tete(s), TUILE)?, haut, None)?;
    for k in o.t.enfants(zone) {
        if fin(&o.t, k, "SIVisible") {
            o.t.retirer(k);
        }
    }
    o.f.copier_de(&tuile.f, &mut o.t, zone)?;
    o.t.set_classes(zone, vec![REMPLIR[0].into(), REMPLIR[1].into(), a.classe.clone()]);
    st(&mut o, zone, remplir_css())?;
    racine_incluse(&mut o.t, zone)?;
    let defile = exiger(premier(&cadre.t, None, |t, r| fin(t, r, "SIScrollView")), "SIScrollView")?;
    let mut faits = 0;
    for v in s.parcours(None).into_iter().filter(|&r| fin(s, r, "SIVisible") && !s.nom(r).is_empty()) {
        let genre = s.nom(v);
        let n = o.t.cloner_externe(s, v, zone, None)?;
        o.t.copier_usings(s, v);
        o.f.copier_de(&tuile.f, &mut o.t, n)?;
        plus_st(&mut o, n, css! { "align-self" => "stretch", "min-height" => 0, "flex-shrink" => 1 })?;
        let rm = exiger(premier(&o.t, Some(n), |t, r| fin(t, r, "BindingRemapper")), "BindingRemapper")?;
        plus_st(&mut o, rm, place())?;
        let vignette = o.t.enfants(rm).into_iter().find(|&k| !o.t.template_alias(k).is_empty());
        let vignette = exiger(vignette, &format!("{TUILE} : {genre}"))?;
        let etire = [NUAGE, POLYGONE].contains(&genre.as_str());
        let boite = if etire {
            rm
        } else {
            // taille fixe de FM : défile si l'écran est plus petit
            let sc = a.coller(&mut o.t, &cadre.t, defile, rm, true)?;
            st(&mut o, sc, place())?;
            let b = plain(&mut o.t, sc, None, &[], "")?;
            st(&mut o, b, css! { "width" => GRAND.0, "height" => GRAND.1, "flex-shrink" => 0, "align-self" => "center" })?;
            b
        };
        let Some(&(_, modele, param)) = GRANDS_FM.iter().find(|g| g.0 == genre) else {
            o.t.deplacer(vignette, boite, None)?;
            continue;
        };
        o.t.retirer(vignette);
        if let Some(param) = param {
            // le grand graphique nomme sa donnée autrement que la tuile
            let maps = o.t.sd_mut(rm).and_then(|d| d.get_mut("Mappings")).and_then(Value::as_list_mut);
            let maps = maps.ok_or_else(|| absent("renvois de la tuile"))?;
            let vers = |m: &&Value| {
                m.get("to").and_then(|x| x.get("m_path")).and_then(Value::as_str).is_some_and(|x| x.ends_with(".ObservationData"))
            };
            let mut m = maps.iter().find(vers).cloned().ok_or_else(|| absent("renvoi ObservationData"))?;
            m.set("from", Value::from(param));
            maps.push(m);
        }
        let g = a.source(modele)?;
        let racine = exiger(tete(&g.t), modele)?;
        let b = o.t.cloner_externe(&g.t, racine, boite, None)?;
        o.t.copier_usings(&g.t, racine);
        o.f.copier_de(&g.f, &mut o.t, b)?;
        let cl = o.t.classes(b).into_iter().filter(|c| !MARQUES_HUB.iter().any(|m| c.starts_with(m))).collect();
        o.t.set_classes(b, cl);
        match genre.as_str() {
            NUAGE => {
                etirer_nuage(&mut o, b)?;
                // tête du joueur posée par le centre des données (`dh_joueur_fiche`)
                if let Some(l) = premier(&o.t, Some(b), |t, r| t.nom(r) == crate::ecrans::data_hub::NOM_LEGENDE) {
                    let texte = (a.c.tx)(
                        "Turquoise : ce joueur. Cerclé : ton club. En gris ou sans cercle : les autres.",
                        "Turquoise: this player. Circled: your club. Grey or without a circle: the others.",
                    );
                    crate::ecrans::fixer_texte(o.t.sd_mut(l).ok_or_else(|| absent("légende"))?, &texte);
                }
            }
            POLYGONE => etirer_polygone(&mut o, b)?,
            _ => (),
        }
        faits += 1;
    }
    if faits != GRANDS_FM.len() {
        return Err(Error(format!("{TUILE} : {faits} genres de graphiques sur {}", GRANDS_FM.len())));
    }
    Ok(o)
}

/// SIVisible « texte == valeur » de FM
fn nom_egal(a: &Atl, t: &mut Modele, parent: i64, chemin: &str, valeur: &str) -> Result<i64> {
    let v = a.coller_de(t, SOURCE_TEXTE_EGAL, "texte égal", parent, |s, r| {
        fin(s, r, "SIVisible") && fn_de(s, r, "Binding") == FN_TEXTE_EGAL
    })?;
    let mut args = args_de(t, v, "Binding")?;
    for x in args.iter_mut() {
        if x.0 == b"SI.VisualScripting.StringVisualArg" {
            x.1 = chemin_arg(valeur);
        } else if x.0 == T_BOOL {
            x.1 = vec![0];
        } else if contient(&x.0, b"BindingPath") {
            x.1 = chemin_arg(chemin);
        }
    }
    poser_args(t, v, "Binding", &args);
    Ok(v)
}

/// fond du bouton n° `i` de `teintes` (l'accent du bouton choisi dépasse autour) ; `genre` : icône du graphique
fn fond_puce(a: &Atl, o: &mut Ouvert, calque: i64, i: usize, genre: Option<&str>) -> Result<()> {
    let cl = format!("{FOND}-{i}");
    let f = a.boite(&mut o.t, calque, &[&cl])?;
    let bord = if genre.is_some() { LISERE } else { 0.0 };
    let bords = css! {
        "top" => bord, "left" => bord, "right" => bord, "bottom" => if genre.is_some() { bord } else { 3.0 }, "overflow" => "hidden",
    };
    st(o, f, fus(fus(plein(), bords), rond(6.0)))?;
    let vive = op(teintes()[i][2]);
    let trait_ = a.boite(&mut o.t, f, &[])?;
    st(o, trait_, css! { "position" => "absolute", "top" => 0, "bottom" => 0, "left" => 0, "width" => 4, "background-color" => vive.clone() })?;
    let Some(genre) = genre else { return Ok(()) };
    let image = match genre {
        NUAGE => None,
        POLYGONE => Some("game-concepts-spider-graph_small"),
        _ => Some("game-concepts-analyst-bar-chat_small"),
    };
    let icone = a.boite(&mut o.t, f, image.as_slice())?;
    let haut = (HAUTEUR_PUCE - 2.0 * LISERE - 16.0) / 2.0;
    st(o, icone, css! { "position" => "absolute", "left" => 13, "top" => haut, "width" => 16, "height" => 16 })?;
    if image.is_some() {
        let mut props = crate::ecrans::regle_de(o, icone)?;
        props.push(p(TEINTE_ID, 4, vive));
        return poser_regle(&mut o.f, &mut o.t, icone, props);
    }
    for (x, y) in POINTS {
        let pt = a.boite(&mut o.t, icone, &[])?;
        let point = css! { "position" => "absolute", "left" => x, "top" => y, "width" => 4, "height" => 4, "background-color" => vive.clone() };
        st(o, pt, fus(point, rond(2.0)))?;
    }
    Ok(())
}

/// un modèle libre devient un bouton : texte de FM ; le clic et le choix sont à la liste ou au ButtonGroup autour
fn puce(a: &Atl, pu: &Puce) -> Result<Ouvert> {
    let graphique = pu.param == GRAPHIQUE.param;
    let mut o = a.c.original(pu.modele, &marque)?;
    let mut racine = exiger(tete(&o.t), pu.modele)?;
    if graphique {
        // modèle INCLUS : racine BindingExpect, sinon il ne reçoit rien
        let e = a.c.original(VISUEL.0, &marque)?;
        let haut = exiger(o.t.racine(), pu.modele)?;
        vider(&mut o.t, haut);
        let r = exiger(premier(&e.t, None, |t, r| fin(t, r, "BindingExpect")), "BindingExpect")?;
        racine = a.coller(&mut o.t, &e.t, r, haut, false)?;
    }
    vider(&mut o.t, racine);
    let d = o.t.sd_mut(racine).ok_or_else(|| absent(pu.modele))?;
    let mut par = d.get("Parameters").and_then(Value::as_list).and_then(<[Value]>::first).cloned().ok_or_else(|| absent("paramètre"))?;
    par.set("name", Value::from(pu.param));
    par.set("type", mapv(&[("id", Value::Int(pu.ty))]));
    d.set("Parameters", Value::List(vec![par]));
    if d.get("ValueProperties").is_some() {
        d.set("ValueProperties", Value::List(vec![]));
    }
    o.t.set_classes(racine, vec![a.classe.clone()]);
    regle_vide(&mut o.t, racine);
    let n = if graphique {
        a.boite(&mut o.t, racine, &[])?
    } else {
        a.coller_de(&mut o.t, "ColourSwatch", "NavigatableVisualElement", racine, |s, r| fin(s, r, "NavigatableVisualElement"))?
    };
    st(&mut o, n, css! {
        "height" => HAUTEUR_PUCE, "flex-direction" => "row", "align-items" => "center",
        "justify-content" => if graphique { "flex-start" } else { "center" },
        "padding-left" => if graphique { 38 } else { 8 }, "padding-right" => 8,
    })?;
    if graphique {
        for (i, (genre, _)) in GENRES_GRAPHE.iter().enumerate() {
            let mut calque = n;
            if !genre.is_empty() {
                calque = a.coller_de(&mut o.t, TUILE, genre, n, |s, r| fin(s, r, "SIVisible") && s.nom(r) == *genre)?;
                st(&mut o, calque, plein())?;
                sans_clic(&mut o.t, calque);
            }
            fond_puce(a, &mut o, calque, i, Some(genre))?;
        }
    } else {
        fond_puce(a, &mut o, n, 0, None)?;
        for (i, (noms, _)) in CATEGORIES.iter().enumerate() {
            for valeur in *noms {
                let calque = nom_egal(a, &mut o.t, n, pu.texte, valeur)?;
                st(&mut o, calque, plein())?;
                sans_clic(&mut o.t, calque);
                fond_puce(a, &mut o, calque, GENRES_GRAPHE.len() + i, None)?;
            }
        }
    }
    let x = a.coller_de(&mut o.t, "ExpectedResultRow", "SIText", n, |s, r| {
        fin(s, r, "SIText") && fn_de(s, r, "TextBinding").starts_with("e26cdc17")
    })?;
    ajouter(&mut o.t, x, &["body-sm-strong", "global-text-primary", "content-no-wrap", "content-ellipsis"]);
    let mut args = args_de(&o.t, x, "TextBinding")?;
    args.iter_mut().find(|y| contient(&y.0, b"BindingPath")).ok_or_else(|| absent("texte du bouton"))?.1 = chemin_arg(pu.texte);
    poser_args(&mut o.t, x, "TextBinding", &args);
    st(&mut o, x, css! { "flex-shrink" => 1, "min-width" => 0 })?;
    sans_clic(&mut o.t, x); // le clic arrive au bouton
    Ok(o)
}

// ---------------------------------------------------------------- fiche : enveloppe, boutons
fn bouton(o: &mut Ouvert, modele: i64, parent: i64, c: Css) -> Result<()> {
    let b = o.t.cloner(modele, parent, None)?;
    vider(&mut o.t, b);
    sd_set(&mut o.t, b, "name", Value::from(nom("Bouton")));
    sd_set(&mut o.t, b, "SelectionBinding", mapv(&[("m_path", Value::from(VARIABLE))]));
    let base = css! {
        "flex-direction" => "row", "align-items" => "center", "justify-content" => "center", "flex-shrink" => 0,
        "height" => HAUTEUR_BOUTON, "padding-left" => 8, "padding-right" => 8, "padding-top" => 0, "padding-bottom" => 0,
        "overflow" => "hidden", // FM étend le clic d'une SICheckBox à 150 % (« expanded-checkbox-overflow ») : il volait l'icône Stats
    };
    st(o, b, fus(base, c))?;
    let ic = plain(&mut o.t, b, None, &[ICONE_DATA, "sitext-hover-cursor"], "")?;
    st(o, ic, css! { "width" => 16, "height" => 16, "flex-shrink" => 0, "margin-right" => 6 })?;
    let texte = premier(&o.t, None, |t, r| t.nom(r) == "InfoTitleText").or_else(|| premier(&o.t, None, |t, r| fin(t, r, "SIText")));
    let x = crate::staff::text_static(&mut o.t, exiger(texte, "SIText")?, b, "Data", None)?;
    sd_set(&mut o.t, x, "name", Value::from(""));
    o.t.set_classes(x, ["body-sm-strong", "global-text-primary", "sitext-hover-cursor"].map(String::from).to_vec());
    regle_vide(&mut o.t, x);
    Ok(())
}

/// le dernier enfant passe en 1er : FM étend le clic d'une SICheckBox à gauche, l'élément construit après garde la souris
fn premier_enfant(o: &mut Ouvert, zone: i64) -> Result<()> {
    match o.t.enfants(zone).last() {
        Some(&b) => o.t.deplacer(b, zone, Some(0)),
        None => Ok(()),
    }
}

fn defaire(c: &Contexte, o: &mut Ouvert) -> Result<bool> {
    let t = &mut o.t;
    let Some(env) = premier(t, None, |t, r| t.nom(r) == NOM_FD) else { return Ok(false) };
    let fiche = exiger(premier(t, Some(env), |t, r| t.nom(r) == nom("Fiche")), "notre enveloppe")?;
    let p_ = exiger(t.parent_de(env), "bloc de la fiche")?;
    let mut i = index_de(t, p_, env).unwrap_or(0);
    // Large, Autres : v1 à v3 de l'essai ; Cale : v9
    for n in ["Large", "Autres", "Coin", "Moyen", "Cale", "Bouton"] {
        for r in t.parcours(Some(fiche)) {
            if existe(t, r) && t.nom(r) == nom(n) {
                retirer(t, r);
            }
        }
    }
    for k in t.enfants(fiche) {
        t.deplacer(k, p_, Some(i))?;
        i += 1;
    }
    retirer(t, env);
    // nos règles à sélecteur : sans effet (la feuille garde ses numéros)
    let a_nous = |s: &Value| {
        let etapes = s.get("m_Selectors").and_then(Value::as_list).unwrap_or(&[]);
        etapes.iter().filter_map(|e| e.get("m_Parts")?.as_list()).flatten().any(|x| x.get("m_Value").and_then(Value::as_str) == Some(BARRE))
    };
    let mut change = false;
    for r in o.f.valeur.get_mut("m_Rules").and_then(Value::as_list_mut).into_iter().flatten() {
        if r.get("m_ComplexSelectors").and_then(Value::as_list).is_some_and(|l| l.iter().any(a_nous)) {
            r.set("m_ComplexSelectors", Value::List(vec![]));
            change = true;
        }
    }
    o.f.modifiee |= change;
    // sinon nos règles restent à chaque repose (+0,4 Mo par aller-retour du centre des données)
    let fm = c.l.original(o.i, o.f.path_id);
    if let Some(depart) = fm.as_ref().and_then(|x| x.get("m_Rules")).and_then(Value::as_list).map(<[Value]>::len) {
        super::elaguer(&mut o.f, &o.t, depart);
    }
    Ok(true)
}

fn en_moneyball(t: &Modele) -> bool {
    premier(t, None, |t, r| t.nom(r) == NOM).is_some()
}

fn construire(a: &Atl, o: &mut Ouvert) -> Result<()> {
    let contenu = [stats90::NOM_S90, NOM_VUE_INFOS]
        .into_iter()
        .find_map(|n| premier(&o.t, None, |t, r| t.nom(r) == n))
        .or_else(|| premier(&o.t, None, |t, r| fin(t, r, "ExpandableContentElement")));
    let contenu = exiger(contenu, "bloc de la fiche")?;
    let entete = exiger(stats90::entete_infos(&o.t), "en-tête d'Infos")?;
    let case = premier(&o.t, None, |t, r| {
        let ch = t.sd(r).and_then(|d| d.get("SelectionBinding")).and_then(|b| b.get("m_path")).and_then(Value::as_str);
        fin(t, r, "SICheckBox") && ch.is_some_and(|c| c.eq_ignore_ascii_case(stats90::CHOIX_FM))
    });
    let case = exiger(case, "bouton liste / polygone de FM")?;
    let p_ = exiger(o.t.parent_de(contenu), "bloc de la fiche")?;
    let i = index_de(&o.t, p_, contenu);
    let session = var(VARIABLE, &format!("Bool|0|(Session,Implicit,{{{VARIABLE}}},{{{VARIABLE}}})"));
    let env = regleur(a, o, p_, vec![session], vec![], vec![])?;
    o.t.deplacer(env, p_, i)?;
    sd_set(&mut o.t, env, "name", Value::from(NOM_FD));
    ajouter(&mut o.t, env, &[&a.classe]);
    let sw = aiguillage(a, o, env, VARIABLE)?;
    let fiche = plain(&mut o.t, sw, None, &REMPLIR, &nom("Fiche"))?; // 0 = la fiche
    let data = plain(&mut o.t, sw, None, &REMPLIR, &nom("Ecran"))?; // 1 = les graphiques
    for r in [fiche, data] {
        st(o, r, remplir_css())?;
    }
    o.t.deplacer(contenu, fiche, None)?;
    ecran_data(a, o, data)?;
    let coin = || css! { "position" => "absolute", "top" => 0, "right" => 0 };
    let zone = premier(&o.t, None, |t, r| t.nom(r) == stats90::NOM_CHOIX).unwrap_or(entete);
    // coin haut droit, au-dessus du polygone : Grand, Petit, et Moyen quand le polygone y est (sinon les icônes y sont déjà) ;
    // boutons en DERNIER enfant : l'élément construit après prend la souris
    let option = |n: &str| (a.c.option)(n).unwrap_or_default();
    if en_moneyball(&o.t) {
        // le coin peut être l'en-tête d'Infos lui-même (pas de colonne à droite) : après les icônes, partout
        bouton(o, case, zone, css! { "margin-left" => 4, "height" => 24 })?;
        premier_enfant(o, zone)?;
        return bouton(o, case, data, css! { "position" => "absolute", "top" => PLACE_MB.0, "right" => PLACE_MB.1, "height" => 24 });
    } else if option("fiche_medium_colonne") == "polygone" && option("entete_vue") == "tuile" {
        bouton(o, case, fiche, coin())?;
    } else {
        let haut = a.visible(o, fiche, MODE, OP_DIFFERENT, 1, &nom("Coin"))?;
        let moyen = a.visible(o, zone, MODE, OP_EGAL, 1, &nom("Moyen"))?;
        st(o, haut, coin())?;
        bouton(o, case, haut, vec![])?;
        bouton(o, case, moyen, css! { "margin-left" => 4 })?;
        premier_enfant(o, zone)?;
    }
    bouton(o, case, data, coin())
}

/// posé en entier, pour l'état actuel de la fiche (mode Moneyball mis ou coupé depuis : à refaire)
fn complet(t: &Modele, classe: &str) -> bool {
    let compte = |n: &str| t.parcours(None).into_iter().filter(|&r| t.nom(r) == nom(n)).count();
    let apres_icones = t.parcours(None).into_iter().any(|r| {
        t.nom(r) == nom("Bouton") && t.parent_de(r).is_some_and(|p_| t.nom(p_) == stats90::NOM_CHOIX)
    });
    a_nom_classe(t, NOM_FD, classe) && compte("Bouton") >= 2 && apres_icones == en_moneyball(t)
}

fn appliquer(c: &Contexte) -> Result<Pose> {
    let Some(mut o) = c.l.ouvrir(MODELE, false)? else { return Err(absent(MODELE)) };
    let hub = c.l.ouvrir(GRANDS_FM[0].1, false)?.is_some_and(|x| crate::ecrans::data_hub::marque(&x.t));
    // -h : graphiques pris au centre des données moderne ; mis ou retiré depuis = à refaire
    let classe = c.version(PREFIXE_FD, VERSION_FD) + if hub { "-h" } else { "" };
    let mut libres = true;
    for m in LIBRES {
        libres &= c.l.ouvrir(m, false)?.is_some_and(|x| tete(&x.t).is_some_and(|r| a_classe(&x.t, r, &classe)));
    }
    if libres && complet(&o.t, &classe) {
        return Ok((true, vec![format!("{MODELE} : bouton Data déjà posé")], vec![]));
    }
    defaire(c, &mut o)?;
    let a = Atl {
        fm: sources(c.l)?.map_err(Error)?,
        vis: c.sources()?,
        cache: RefCell::default(),
        classe,
        c,
    };
    construire(&a, &mut o)?;
    let mut ecrits = Vec::new();
    for x in [o, visuel(&a)?, puce(&a, &CATEGORIE)?, puce(&a, &GRAPHIQUE)?] {
        ecrits.extend(crate::ecrans::ecrire(x, None)?);
    }
    Ok((true, vec![format!("{MODELE} : bouton et écran Data posés")], ecrits))
}

fn retirer_fd(c: &Contexte, _classique: bool) -> Result<Pose> {
    let (_, mut msgs, mut ecrits) = c.remettre(&LIBRES, &marque)?;
    if let Some(mut o) = c.l.ouvrir(MODELE, false)? {
        if defaire(c, &mut o)? {
            ecrits.extend(crate::ecrans::ecrire(o, None)?);
            msgs.push(format!("{MODELE} : bouton et écran Data retirés"));
        }
    }
    Ok((true, msgs, ecrits))
}
