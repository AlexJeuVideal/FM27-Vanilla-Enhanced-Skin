//! Mode Moneyball (`outils/moneyball/moneyball.py` et ses étapes `mb_*.py`) : pizza des stats /90 et liste des
//! stats à la place des attributs, partout où le joueur voit des attributs.
//!
//! Étapes, dans l'ordre du Python : fiche (PlayerAttributesLargeBlock), infobulle (PlayerAttributesTooltipBlock),
//! rôle (attributs-clés masqués), partout (rapports, entraînement, carrousel…), comparaison, bandeau du recruteur.
//! Chaque étape relit le modèle ACTUEL (comme `feliciter_coches.ouvrir`) et ses écritures sont posées avant la
//! suivante. La grille de l'infobulle (ui-tileslayouts) : [`grille`].

use std::collections::HashSet;

use crate::cellule;
use crate::entete_tuile as et;
use crate::modele::Modele;
use crate::notes::Atelier;
use crate::selection::Ecrit;
use crate::staff::{Lecture, Ouvert};
use crate::styles::{propriete, Feuille};
use crate::typetree::{Error, Result};
use crate::uiargs::{build_args, parse_args, read_varint, write_varint};
use crate::value::Value;

/// fiche Stats /90 hors mode Moneyball (`fiche_stats90.py`) : briques de ce module
pub mod comparaison;
pub mod grille_fiche;
pub mod fiche_data;
pub mod polygone_club;
pub mod stats90;
mod stats_plus;

pub const NOM_FONCTION: &str = "moneyball";
pub const MARQUEUR: &str = "moneyball";
/// fonctions coupées tant que le mode est actif (`catalogue.BLOQUES_MONEYBALL`)
/// kinito_entete_large (2026-12-12) : sa bande Large a un polygone et cache la fiche où est la pizza
pub const COUPEES: [&str; 4] = ["temperament_infos", "colonne_temperament", "fiche_stats90", "kinito_entete_large"];
/// fonctions coupées en posant le mode (dans `backups\`) : reposées en le retirant
pub const FICHIER_COUPEES: &str = "moneyball_coupees.json";
/// fonctions de la fiche qui lisent `options::FICHE_BASE` : refaites en entrant / sortant du mode
pub const REFAITES: [&str; 2] = ["entete_fiche", "fiche_joueur_plus"];

// ---------------------------------------------------------------- mb_fiche
pub const MODELE: &str = "PlayerAttributesLargeBlock";
const VERSION: f64 = 47.0; // 46 (2026-12-26) : couleurs des pages Data ; 45 (2026-12-25) : 57 stats dans la vue Stats ; 44 (2026-12-24) : pizza lissée ; 43 (2026-12-23) : Pizza / Stats toujours sur une ligne ; 42 (2026-12-22) : pizza moderne, bouton Pizza / Stats dans l'en-tête d'Infos ; 37 (2026-12-13) : vue liste forcée (polygonselected) ; 36 : jauge de la tactique alignée
const ALIGN_CONTENT: i64 = 131072;
const FLEX_WRAP: i64 = 131086;
const VISIBILITE: i64 = 65551;
pub(crate) const NOM: &str = "UIPickerMoneyball";
const CLASSE: &str = "uipicker-essai-moneyball-fiche-v52";
/// enveloppe de la variable « Pizza / Stats » autour du panneau et d'Infos
/// déclare le choix Pizza / Stats autour du panneau ET d'Infos (fiche, infobulle)
const NOM_VUE_INFOS: &str = "UIPickerMbVueInfos";
const REPERE: &str = "--uipicker-moneyball";
/// repère des règles de l'essai Python (essai_pizza_moneyball)
const REPERE_ESSAI: &str = "--uipicker-pizza-moderne";
const VAR_POSTE: &str = "uipickermbposte";
pub(crate) const VAR_ARC: &str = "uipickermbarc";
const CLASSE_CACHE: &str = "uipicker-mb-cache";
const FIN: &str = ".PropertyValue";
const STATS_ENTIERES: [&str; 13] =
    ["arr", "min", "bloin", "err", "fc", "fs", "hj", "cj", "cr", "cst", "capt", "repo", "deto"];
const MODE: &str = "settings.AdaptiveScalingLevelIndex";
const SCALE: i64 = 327681;
const ROTATE: i64 = 327680;
const MODES_FICHE: [(f64, bool); 3] = [(0.68, true), (0.8, true), (1.0, false)];
const ECHELLE_ARC: i64 = 10000;
const PIEDS: &str = "UIPickerPiedsEcartes";
pub(crate) const DEPARTS: [(i64, i64); 15] = [
    (1, 1), (2, 2), (4, 3), (8, 3), (16, 2), (32, 4), (64, 4), (128, 5), (256, 7), (512, 7), (1024, 6),
    (2048, 9), (4096, 9), (8192, 8), (16384, 10),
];
const OPACITE: i64 = 458767;
const DISPLAY: i64 = 131081;
const FLEX_BASIS: i64 = 131082;
const COULEUR_TEXTE: i64 = 65536;

const SRC_JAUGE: &str = "NonPlayerNationKnowledgeStatusCell";
const SRC_ECHELLE: &str = "PassMapsPlayerIcon";
const SRC_NOMBRE: &str = "PlayerSeasonStatsMoreDetailsBlock_8x12";
const SRC_POURCENT: &str = "OnThePitchComparisonOverviewTab";
const SRC_BOUTONS: &str = "TeamReportFormationAnalysisBlock_16x10";
const SRC_REGLEUR: &str = "ControllerIconRow";
const SRC_ENTIER_CHEMIN: &str = "SeasonStats.GamesPlayed";
const FN_REGLER_SI: &str = "c4a44b7871191264db60b54fb75c714a";
pub(crate) const FN_ECHELLE: &str = "94056b2f118d57847ae873765a561038";
const FN_JAUGE: &str = "0a1b3b6864475614e929acbce62c0c53";

const ECART_DEG: f64 = 1.2;
pub(crate) const BORNES: [f64; 5] = [0.25, 0.50, 0.75, 0.95, 1.0];
pub(crate) const COULEURS: [[f64; 3]; 5] =
    [[0.85, 0.27, 0.17], [0.88, 0.41, 0.17], [0.91, 0.78, 0.26], [0.34, 0.65, 0.15], [0.04, 0.42, 0.18]];
const COLONNE_POLYGONE: &str = "AttributeSpiderChartExpanded";
const POUR_CONTRE: &str = "UIPickerPourContre";
const CLASSE_MASQUE: &str = "uipicker-mb-masque";
const CLASSE_PC: &str = "uipicker-mb-pourcontre";
const CLASSE_ECRASE: &str = "uipicker-mb-ecrase";
const CLASSE_COL_LARGE: &str = "uipicker-mb-col-large";
const LARGEUR_COL_FM_PLUS: f64 = 400.0;
const LARGEUR_COL_MOYEN: f64 = 460.0;

/// couleurs de poste de FM, celles des pages Data, éclaircies pour rester lisibles en texte
const GENRES: [(&str, [f64; 3]); 5] = [
    ("Attaque", [0.88, 0.40, 0.66]),
    ("Création", [0.69, 0.50, 0.93]),
    ("Défense", [0.15, 0.68, 0.60]),
    ("Physique", [0.36, 0.62, 0.90]),
    ("Gardien", [0.62, 0.62, 0.78]),
];

fn genre(cle: &str) -> usize {
    match cle {
        "xg" | "tc" | "tcp" | "xgt" | "buts" | "tirs" => 0,
        "xa" | "prog" | "pas" | "pasp" | "cenp" | "dri" | "perte" | "pd" | "pcl" | "occ" => 1,
        "rec" | "tac" | "tacp" | "int" | "tet" | "tetp" | "press" | "pressr" | "tacd" | "degag" | "tcon" | "blocs" => 2,
        "spr" | "dist" => 3,
        _ => 4,
    }
}

/// (clé, chemin sous le joueur, libellé, pourcentage ?) dans l'ordre du Python
const STATS: [(&str, &str, &str, bool); 34] = [
    ("xg", "NonPenaltyExpectedGoalsPer90", "xG hors pén./90", false),
    ("xa", "ExpectedAssistsPer90", "xA/90", false),
    ("tc", "ShotsOnTargetPer90", "Tirs cadrés/90", false),
    ("tcp", "ShotsOnTargetPercentage", "% tirs cadrés", true),
    ("dri", "DribblesMadePer90", "Dribbles réussis/90", false),
    ("prog", "ProgressivePassesPer90", "Passes progressives/90", false),
    ("pas", "PassCompletedPer90", "Passes réussies/90", false),
    ("pasp", "PassCompletionPercentage", "% passes réussies", true),
    ("cenp", "CrossCompletionPercentage", "% centres réussis", true),
    ("rec", "PossessionWonPer90", "Ballons récupérés/90", false),
    ("tac", "TacklesCompletedPer90", "Tacles réussis/90", false),
    ("tacp", "TackleCompletionPercentage", "% tacles réussis", true),
    ("int", "InterceptionsPer90", "Interceptions/90", false),
    ("tet", "KeyHeadersPer90", "Têtes clés/90", false),
    ("spr", "SprintsPer90", "Sprints/90", false),
    ("xgev", "ExpectedGoalsPreventedPer90", "xG évités/90", false),
    ("arr", "TotalSavesPer90", "Arrêts/90", false),
    ("arrp", "TotalSavePercentage", "% arrêts", true),
    ("xgt", "ExpectedGoalsPer90", "xG/90", false),
    ("perte", "PossessionLostPer90", "Possession perdue/90", false),
    ("dist", "DistanceRanPer90", "Distance/90", false),
    ("tetp", "HeaderCompletionPercentage", "% têtes gagnées", true),
    ("enc", "ConcededPer90", "Buts encaissés/90", false),
    ("buts", "GoalsPer90", "Buts/90", false),
    ("tirs", "ShotsPer90", "Tirs/90", false),
    ("pd", "AssistsPer90", "Passes décisives/90", false),
    ("pcl", "KeyPassesPer90", "Passes clés/90", false),
    ("occ", "ChancesCreatedPer90", "Occasions créées/90", false),
    ("press", "PressuresAttemptedPer90", "Pressings tentés/90", false),
    ("pressr", "PressuresCompletedPer90", "Pressings réussis/90", false),
    ("tacd", "KeyTacklesPer90", "Tacles décisifs/90", false),
    ("degag", "ClearancesPer90", "Dégagements/90", false),
    ("tcon", "ShotsBlockedDefendingPer90", "Tirs contrés/90", false),
    ("blocs", "BlocksPer90", "Contres/90", false),
];

fn stat(cle: &str) -> (&'static str, &'static str, bool) {
    if let Some(x) = stats_plus::trouver(cle) {
        return (x.1, x.2, x.1.ends_with("Percentage"));
    }
    let s = STATS.iter().find(|s| s.0 == cle).expect("stat connue");
    (s.1, s.2, s.3)
}

const MAX_HORS_POSTES: [(&str, f64); 16] = [
    ("xgt", 0.7), ("perte", 20.0), ("dist", 13.0), ("tetp", 80.0), ("enc", 2.5), ("buts", 0.8), ("tirs", 4.0),
    ("pd", 0.4), ("pcl", 2.5), ("occ", 1.5), ("press", 12.0), ("pressr", 4.0), ("tacd", 0.5), ("degag", 5.0),
    ("tcon", 0.8), ("blocs", 2.0),
];

type Poste = (&'static str, &'static [(&'static str, f64)]);
const POSTES: [Poste; 11] = [
    ("Tous", &[("xg", 0.6), ("xa", 0.35), ("tc", 1.6), ("dri", 3.0), ("prog", 8.0), ("pas", 60.0), ("pasp", 92.0),
               ("rec", 10.0), ("tac", 3.0), ("int", 3.0), ("tet", 4.0), ("spr", 25.0)]),
    ("GB", &[("xgev", 0.3), ("arr", 4.5), ("arrp", 80.0), ("pas", 35.0), ("pasp", 90.0), ("prog", 4.0)]),
    ("D (C)", &[("pas", 70.0), ("pasp", 93.0), ("prog", 7.0), ("rec", 11.0), ("tac", 3.0), ("tacp", 85.0),
                ("int", 3.5), ("tet", 5.0), ("dri", 1.2), ("xg", 0.12)]),
    ("D (D/G)", &[("xa", 0.25), ("cenp", 40.0), ("dri", 2.5), ("prog", 7.0), ("pas", 55.0), ("pasp", 88.0),
                  ("rec", 10.0), ("tac", 3.5), ("int", 2.5), ("spr", 28.0)]),
    ("DL (D/G)", &[("xg", 0.2), ("xa", 0.3), ("cenp", 40.0), ("dri", 3.0), ("prog", 7.0), ("pasp", 86.0),
                   ("rec", 10.0), ("tac", 3.0), ("spr", 30.0), ("tc", 0.8)]),
    ("MD", &[("xa", 0.2), ("prog", 10.0), ("pas", 80.0), ("pasp", 93.0), ("rec", 12.0), ("tac", 3.5),
             ("tacp", 85.0), ("int", 3.5), ("tet", 3.0), ("dri", 2.0)]),
    ("M (C)", &[("xg", 0.3), ("xa", 0.3), ("tc", 1.0), ("dri", 2.5), ("prog", 9.0), ("pas", 70.0), ("pasp", 91.0),
                ("rec", 10.0), ("tac", 3.0), ("int", 2.5), ("spr", 28.0)]),
    ("M (D/G)", &[("xg", 0.35), ("xa", 0.35), ("tc", 1.2), ("dri", 3.5), ("cenp", 40.0), ("prog", 7.0),
                  ("pasp", 85.0), ("rec", 9.0), ("tac", 2.5), ("spr", 30.0)]),
    ("MO (C)", &[("xg", 0.45), ("xa", 0.45), ("tc", 1.8), ("tcp", 55.0), ("dri", 3.5), ("prog", 8.0),
                 ("pas", 50.0), ("pasp", 86.0), ("rec", 7.0), ("spr", 28.0)]),
    ("MO (D/G)", &[("xg", 0.55), ("xa", 0.4), ("tc", 1.8), ("tcp", 55.0), ("dri", 4.5), ("cenp", 40.0),
                   ("prog", 6.0), ("pasp", 82.0), ("rec", 6.0), ("spr", 32.0)]),
    ("BT", &[("xg", 0.75), ("tc", 2.2), ("tcp", 60.0), ("xa", 0.25), ("dri", 2.5), ("tet", 5.0), ("pas", 30.0),
             ("pasp", 80.0), ("rec", 6.0), ("spr", 28.0)]),
];

/// Textes affichés (fr, en), comme `mb_fiche.TRAD` : les tables gardent le français, `texte_fixe` traduit en posant
/// (aussi en MAJUSCULES et sans « /90 »). Le serveur règle la langue par [`regler_langue`] avant de poser.
pub const TEXTES: [(&str, &str); 54] = [
    ("Attaque", "Attack"),
    ("Création", "Creation"),
    ("Défense", "Defence"),
    ("Physique", "Physical"),
    ("Gardien", "Goalkeeper"),
    ("Possession", "Possession"),
    ("xG hors pén./90", "Non-penalty xG/90"),
    ("Tirs cadrés/90", "Shots on target/90"),
    ("% tirs cadrés", "% shots on target"),
    ("Dribbles réussis/90", "Dribbles completed/90"),
    ("Passes progressives/90", "Progressive passes/90"),
    ("Passes réussies/90", "Passes completed/90"),
    ("% passes réussies", "% passes completed"),
    ("% centres réussis", "% crosses completed"),
    ("Ballons récupérés/90", "Possession won/90"),
    ("Tacles réussis/90", "Tackles completed/90"),
    ("% tacles réussis", "% tackles completed"),
    ("Interceptions/90", "Interceptions/90"),
    ("Têtes clés/90", "Key headers/90"),
    ("Sprints/90", "Sprints/90"),
    ("xG évités/90", "xG prevented/90"),
    ("Arrêts/90", "Saves/90"),
    ("% arrêts", "% saves"),
    ("Possession perdue/90", "Possession lost/90"),
    ("Distance/90", "Distance/90"),
    ("% têtes gagnées", "% headers won"),
    ("Buts encaissés/90", "Goals conceded/90"),
    ("Buts/90", "Goals/90"),
    ("Tirs/90", "Shots/90"),
    ("Passes décisives/90", "Assists/90"),
    ("Passes clés/90", "Key passes/90"),
    ("Occasions créées/90", "Chances created/90"),
    ("Pressings tentés/90", "Pressures attempted/90"),
    ("Pressings réussis/90", "Pressures completed/90"),
    ("Tacles décisifs/90", "Key tackles/90"),
    ("Dégagements/90", "Clearances/90"),
    ("Tirs contrés/90", "Shots blocked/90"),
    ("Contres/90", "Blocks/90"),
    ("Tous", "All"),
    ("GB", "GK"),
    ("D (C)", "D (C)"),
    ("D (D/G)", "D (R/L)"),
    ("DL (D/G)", "WB (R/L)"),
    ("MD", "DM"),
    ("M (C)", "M (C)"),
    ("M (D/G)", "M (R/L)"),
    ("MO (C)", "AM (C)"),
    ("MO (D/G)", "AM (R/L)"),
    ("BT", "ST"),
    ("Efficacité tactique", "Tactical effectiveness"),
    ("Entraînement individuel", "Individual training"),
    (TEXTE_VIDE, "Moneyball mode: no attributes. The player's per-90 stats are on their profile."),
    ("Pizza", "Pizza"),
    ("Stats /90", "Stats /90"),
];

/// (suffixe de langue, [(fr, traduit)]) réglés par le serveur ; vide = français
static LANGUE: std::sync::RwLock<(String, Vec<(String, String)>)> = std::sync::RwLock::new((String::new(), Vec::new()));

/// Langue du skin pour les textes posés : `suffixe` = `langue.SUFFIXE` (vide en français), `traduire(fr, en)`.
pub fn regler_langue(suffixe: &str, traduire: impl Fn(&str, &str) -> String) {
    let mut v: Vec<(String, String)> =
        TEXTES.iter().copied().chain(stats_plus::textes()).map(|(fr, en)| (fr.to_string(), traduire(fr, en))).collect();
    v.extend(stats90::poste::NOMS.iter().map(|(cle, fr, en)| (stats90::poste::cle_courte(cle), traduire(fr, en))));
    if let Ok(mut l) = LANGUE.write() {
        *l = (suffixe.to_string(), v);
    }
}

fn traduit(texte: &str) -> String {
    let Ok(l) = LANGUE.read() else { return texte.to_string() };
    if let Some((_, tr)) = l.1.iter().find(|(fr, _)| fr == texte) {
        return tr.clone();
    }
    for (fr, tr) in &l.1 {
        if fr.to_uppercase() == texte {
            return tr.to_uppercase();
        }
        if fr.contains("/90") && fr.replace("/90", "") == texte {
            return tr.replace("/90", "");
        }
    }
    texte.to_string()
}

/// [`sx`] + dessin de la pizza (autre style choisi : la pose est refaite)
fn sxp(classe: &str, moderne: bool) -> String {
    format!("{}{}", sx(classe), if moderne { "" } else { "-classique" })
}

/// classe de version + suffixe de langue (autre langue : la pose est refaite, textes traduits)
fn sx(classe: &str) -> String {
    let s = LANGUE.read().map(|l| l.0.clone()).unwrap_or_default();
    format!("{classe}{s}")
}

// liste Stats /90
const VAR_VUE: &str = "uipickermbvue";
const NOM_BOUTON_VUE: &str = "UIPickerMbBoutonVue";
/// liste Stats /90 d'une pizza : aucune, avec son bouton dessous, ou bouton dans l'en-tête d'Infos ([`bouton_infos`])
#[derive(Clone, Copy, PartialEq)]
enum Liste {
    Non,
    Bouton,
    Infos,
    /// comme Infos, avec toutes les stats ([`stats_plus`]) : la fiche joueur
    Fiche,
}
type Groupe = (&'static str, &'static [&'static str]);
const COLONNES_LISTE: [&[Groupe]; 3] = [
    &[("Attaque", &["buts", "xg", "xgt", "tirs", "tc", "tcp", "pd", "xa", "dri"]), ("Gardien", &["xgev", "arr", "arrp", "enc"])],
    &[("Défense", &["press", "pressr", "rec", "tac", "tacp", "tacd", "int", "degag", "tcon", "blocs", "tet", "tetp"])],
    &[("Possession", &["pas", "pasp", "prog", "pcl", "occ", "cenp", "perte", "spr", "dist"])],
];
const LARGEUR_VALEUR_LISTE: f64 = 46.0;
const PASTILLE: f64 = 8.0;
const ECART_PASTILLE: f64 = 3.0;
const NB_PASTILLES: usize = 5;
const LARGEUR_PASTILLES: f64 = NB_PASTILLES as f64 * (PASTILLE + ECART_PASTILLE);
const HAUT_LIGNE_LISTE: f64 = 24.0;

fn max_liste(cle: &str) -> f64 {
    let mut m: Option<f64> = None;
    for (_, s) in POSTES.iter() {
        for (k, mx) in s.iter() {
            if *k == cle {
                m = Some(m.map_or(*mx, |a: f64| if *mx > a { *mx } else { a }));
            }
        }
    }
    m.or_else(|| stats_plus::trouver(cle).map(|x| x.4))
        .unwrap_or_else(|| MAX_HORS_POSTES.iter().find(|x| x.0 == cle).map_or(1.0, |x| x.1))
}

// efficacité / entraînement (Moyen)
const ALIAS_JAUGE_EFFICACITE: &str = "TacticalEffectivenessGaugeCell24px";
const MODELE_ENTRAINEMENT: &str = "PlayerIndividualTrainingOptionsBlock_4x4";
const TYPE_ENTRAINEMENT: i64 = 1886139493;
const HAUTEUR_PROGRESSION: f64 = 190.0;
const HAUTEUR_LIGNE_EFFICACITE: f64 = 38.0;

// ---------------------------------------------------------------- valeurs
fn fl(x: f64) -> Value {
    Value::Float(x)
}

fn mot(s: &str) -> Value {
    Value::from(s)
}

fn dim(unit: i64, v: f64) -> Value {
    let mut d = Value::map();
    d.set("unit", Value::Int(unit));
    d.set("value", Value::Float(v));
    d
}

fn pc(v: f64) -> Value {
    dim(2, v)
}

fn px(v: f64) -> Value {
    dim(1, v)
}

fn rgba(c: [f64; 3], a: f64) -> Value {
    let mut d = Value::map();
    d.set("r", fl(c[0]));
    d.set("g", fl(c[1]));
    d.set("b", fl(c[2]));
    d.set("a", fl(a));
    d
}

fn mapv(paires: &[(&str, Value)]) -> Value {
    let mut d = Value::map();
    for (k, v) in paires {
        d.set(k, v.clone());
    }
    d
}

type Css = Vec<(&'static str, Value)>;

fn bordure(largeur: f64, couleur: Value) -> Css {
    let mut out = Css::new();
    for (w, c) in [
        ("border-top-width", "border-top-color"),
        ("border-bottom-width", "border-bottom-color"),
        ("border-left-width", "border-left-color"),
        ("border-right-width", "border-right-color"),
    ] {
        out.push((w, fl(largeur)));
        out.push((c, couleur.clone()));
    }
    out
}

fn rond(r: f64) -> Css {
    vec![
        ("border-top-left-radius", fl(r)),
        ("border-top-right-radius", fl(r)),
        ("border-bottom-left-radius", fl(r)),
        ("border-bottom-right-radius", fl(r)),
    ]
}

fn plus(mut a: Css, b: Css) -> Css {
    a.extend(b);
    a
}

// ---------------------------------------------------------------- arbre
/// nom complet du type (`elements.typ`)
fn typ(t: &Modele, r: i64) -> &str {
    t.type_name(r)
}

fn sd_set(t: &mut Modele, r: i64, k: &str, v: Value) {
    if let Some(sd) = t.sd_mut(r) {
        sd.set(k, v);
    }
}

fn existe(t: &Modele, r: i64) -> bool {
    t.elem(r).is_some()
}

fn a_classe(t: &Modele, r: i64, c: &str) -> bool {
    t.classes(r).iter().any(|x| x == c)
}

/// `classes + [c]` (sans tester la présence, comme le Python)
fn ajouter(t: &mut Modele, r: i64, cs: &[&str]) {
    let mut cl = t.classes(r);
    cl.extend(cs.iter().map(|c| c.to_string()));
    t.set_classes(r, cl);
}

fn ajouter_si_absent(t: &mut Modele, r: i64, c: &str) {
    if !a_classe(t, r, c) {
        ajouter(t, r, &[c]);
    }
}

fn index_de(t: &Modele, parent: i64, r: i64) -> Option<usize> {
    t.enfants(parent).iter().position(|&k| k == r)
}

fn premier(t: &Modele, depuis: Option<i64>, pred: impl Fn(&Modele, i64) -> bool) -> Option<i64> {
    t.parcours(depuis).into_iter().find(|&r| pred(t, r))
}

fn nommes(t: &Modele, nom: &str) -> Vec<i64> {
    t.parcours(None).into_iter().filter(|&r| t.nom(r) == nom).collect()
}

fn plain(t: &mut Modele, parent: i64, index: Option<usize>, classes: &[&str], nom: &str) -> Result<i64> {
    let i = index.unwrap_or_else(|| t.enfants(parent).len());
    let cl: Vec<String> = classes.iter().map(|c| c.to_string()).collect();
    crate::selection::plain(t, parent, i, &cl, nom)
}

fn retirer(t: &mut Modele, r: i64) {
    if existe(t, r) {
        t.retirer(r);
    }
}

fn attacher(t: &mut Modele, r: i64) {
    et::attacher_feuille(t, r);
}

/// modèle d'un autre VTA (`elements.src_tree`) et son élément
pub(crate) struct Src {
    t: Modele,
    r: i64,
}

fn finir_copie(t: &mut Modele, n: i64, garder: bool) {
    t.retirer_styles(n);
    sd_set(t, n, "name", Value::from(""));
    if !garder {
        t.set_classes(n, vec![]);
    }
}

/// `mb_fiche.copie` depuis un autre modèle
fn copie(t: &mut Modele, s: &Src, parent: i64, index: Option<usize>, avec: bool, garder: bool) -> Result<i64> {
    let n = t.cloner_externe(&s.t, s.r, parent, index)?;
    if avec {
        t.copier_usings(&s.t, s.r);
    } else {
        for c in t.enfants(n) {
            retirer(t, c);
        }
    }
    finir_copie(t, n, garder);
    Ok(n)
}

/// `mb_fiche.copie` depuis le modèle lui-même (avec ses enfants)
fn copie_ici(t: &mut Modele, r: i64, parent: i64, index: Option<usize>, garder: bool) -> Result<i64> {
    let n = t.cloner(r, parent, index)?;
    finir_copie(t, n, garder);
    Ok(n)
}

// ---------------------------------------------------------------- styles
fn regle_ex(f: &mut Feuille, t: &mut Modele, r: i64, css: &[(&str, Value)], rotate: Option<f64>, echelle: Option<f64>) -> Result<()> {
    let mut props: Vec<(i64, String, Vec<(i64, Value)>)> = Vec::new();
    for (k, v) in css {
        let (id, ty) = propriete(k).ok_or_else(|| Error(format!("propriété de style inconnue : {k}")))?;
        props.push((id, String::new(), vec![(ty, v.clone())]));
    }
    if let Some(a) = rotate {
        props.push((ROTATE, String::new(), vec![(3, dim(5, a))]));
    }
    if let Some(e) = echelle {
        props.push((SCALE, String::new(), vec![(2, fl(e)), (2, fl(e))]));
    }
    let idx = f.ajouter_regle(&props)?;
    if let Some(e) = t.elem_mut(r) {
        e.set("m_RuleIndex", Value::Int(idx as i64));
    }
    Ok(())
}

fn regle(f: &mut Feuille, t: &mut Modele, r: i64, css: &[(&str, Value)]) -> Result<()> {
    regle_ex(f, t, r, css, None, None)
}

fn poser_regle(f: &mut Feuille, t: &mut Modele, r: i64, props: Vec<(i64, String, Vec<(i64, Value)>)>) -> Result<()> {
    let idx = f.ajouter_regle(&props)?;
    if let Some(e) = t.elem_mut(r) {
        e.set("m_RuleIndex", Value::Int(idx as i64));
    }
    Ok(())
}

fn p(id: i64, ty: i64, v: Value) -> (i64, String, Vec<(i64, Value)>) {
    (id, String::new(), vec![(ty, v)])
}

fn pid(css: &str) -> i64 {
    propriete(css).map_or(0, |x| x.0)
}

pub(crate) fn selecteurs(f: &mut Feuille, idx: usize, valeur: &str, type_part: i64, specificite: i64) -> Result<()> {
    selecteurs_parts(f, idx, &[(valeur, type_part)], specificite)
}

fn selecteurs_parts(f: &mut Feuille, idx: usize, parts: &[(&str, i64)], specificite: i64) -> Result<()> {
    let parts = parts.iter().map(|(v, ty)| mapv(&[("m_Value", Value::from(*v)), ("m_Type", Value::Int(*ty))])).collect();
    let sel = mapv(&[
        ("m_Specificity", Value::Int(specificite)),
        ("ruleIndex", Value::Int(idx as i64)),
        (
            "m_Selectors",
            Value::List(vec![mapv(&[
                ("m_Parts", Value::List(parts)),
                ("m_PreviousRelationship", Value::Int(0)),
            ])]),
        ),
    ]);
    let rg = f
        .valeur
        .get_mut("m_Rules")
        .and_then(Value::as_list_mut)
        .and_then(|l| l.get_mut(idx))
        .ok_or_else(|| Error("règle absente".into()))?;
    rg.set("m_ComplexSelectors", Value::List(vec![sel]));
    f.modifiee = true;
    Ok(())
}

/// `mb_fiche.regle_classe` (« .classe { … } », repère de version 35)
fn regle_classe(f: &mut Feuille, classe: &str, mut props: Vec<(i64, String, Vec<(i64, Value)>)>) -> Result<()> {
    props.push((-1, REPERE.to_string(), vec![(2, fl(VERSION))]));
    let idx = f.ajouter_regle(&props)?;
    selecteurs(f, idx, classe, 3, 11)
}

fn display_none() -> Vec<(i64, String, Vec<(i64, Value)>)> {
    vec![p(DISPLAY, 1, Value::Int(6))]
}

fn neutraliser(f: &mut Feuille) {
    let mut change = false;
    if let Some(regles) = f.valeur.get_mut("m_Rules").and_then(Value::as_list_mut) {
        for rg in regles.iter_mut() {
            let a_repere = rg
                .get("m_Properties")
                .and_then(Value::as_list)
                .is_some_and(|l| l.iter().any(|p| [Some(REPERE), Some(REPERE_ESSAI)].contains(&p.get("m_CustomName").and_then(Value::as_str))));
            let sels = rg.get("m_ComplexSelectors").and_then(Value::as_list).is_some_and(|l| !l.is_empty());
            if a_repere && sels {
                rg.set("m_ComplexSelectors", Value::List(vec![]));
                change = true;
            }
        }
    }
    if change {
        f.modifiee = true;
    }
}

fn bandes(f: &mut Feuille, g: &Geo, moderne: bool) -> Result<()> {
    if moderne {
        return stats90::pizza::regles_classes(f, g, regle_classe);
    }
    let diametre = g.d;
    let zero = mapv(&[("r", fl(0.0)), ("g", fl(0.0)), ("b", fl(0.0)), ("a", fl(0.0))]);
    for (i, c) in COULEURS.iter().enumerate() {
        let prec = if i > 0 { BORNES[i - 1] } else { 0.0 };
        regle_classe(
            f,
            &format!("uipicker-mb-bande-{i}"),
            vec![
                (-1, "--track-width".into(), vec![(2, fl(diametre * (BORNES[i] - prec) / 2.0))]),
                (-1, "--track-colour".into(), vec![(4, zero.clone())]),
                (-1, "--current-colour".into(), vec![(4, rgba(*c, 1.0))]),
                (-1, "--line-width".into(), vec![(2, fl(0.0))]),
                (-1, "--line-colour".into(), vec![(4, zero.clone())]),
            ],
        )?;
    }
    Ok(())
}

// ---------------------------------------------------------------- arguments
fn decoder(raw: &[u8]) -> Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let mut out = Vec::new();
    for a in parse_args(raw)? {
        let mut i = 0;
        let n = read_varint(&a, &mut i)? as usize;
        let typ = a.get(i..i + n).ok_or_else(|| Error("type d'argument tronqué".into()))?.to_vec();
        out.push((typ, a[i + n..].to_vec()));
    }
    Ok(out)
}

fn encoder(args: &[(Vec<u8>, Vec<u8>)]) -> Value {
    let chunks: Vec<Vec<u8>> = args
        .iter()
        .map(|(ty, v)| {
            let mut c = write_varint(ty.len() as u64);
            c.extend_from_slice(ty);
            c.extend_from_slice(v);
            c
        })
        .collect();
    Value::List(build_args(&chunks).into_iter().map(|b| Value::Int(b as i64)).collect())
}

/// fonction d'une liaison : TextBinding / Binding -> m_visualFunction ; BindFunction / …InitFunc -> elle-même
fn vf_mut<'a>(sd: &'a mut Value, cle: &str) -> Option<&'a mut Value> {
    let b = sd.get_mut(cle)?;
    if b.get("m_visualFunction").is_some() {
        b.get_mut("m_visualFunction")
    } else {
        Some(b)
    }
}

fn vf<'a>(sd: &'a Value, cle: &str) -> Option<&'a Value> {
    let b = sd.get(cle)?;
    b.get("m_visualFunction").or(Some(b))
}

fn args_fn(f: &Value) -> Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let raw = f
        .get("m_inputs")
        .and_then(|i| i.get("m_variable"))
        .and_then(|v| v.get("m_argumentBytes"))
        .and_then(crate::modele::octets)
        .ok_or_else(|| Error("fonction sans m_argumentBytes".into()))?;
    decoder(&raw)
}

fn poser_args_fn(f: &mut Value, args: &[(Vec<u8>, Vec<u8>)]) {
    if let Some(v) = f.get_mut("m_inputs").and_then(|i| i.get_mut("m_variable")) {
        v.set("m_argumentBytes", encoder(args));
    }
}

pub(crate) fn args_de(t: &Modele, r: i64, cle: &str) -> Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let f = t.sd(r).and_then(|sd| vf(sd, cle)).ok_or_else(|| Error(format!("{cle} absent")))?;
    args_fn(f)
}

pub(crate) fn poser_args(t: &mut Modele, r: i64, cle: &str, args: &[(Vec<u8>, Vec<u8>)]) {
    if let Some(f) = t.sd_mut(r).and_then(|sd| vf_mut(sd, cle)) {
        poser_args_fn(f, args);
    }
}

fn chemin_arg(p: &str) -> Vec<u8> {
    let mut out = vec![1u8];
    out.extend_from_slice(&write_varint(p.len() as u64));
    out.extend_from_slice(p.as_bytes());
    out
}

pub(crate) const T_CHEMIN: &[u8] = b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]";
pub(crate) const T_SINGLE: &[u8] = b"SI.VisualScripting.SingleVisualArg";
pub(crate) const T_BOOL: &[u8] = b"SI.VisualScripting.BooleanVisualArg";
const T_INT: &[u8] = b"SI.VisualScripting.Int32VisualArg";

fn remplacer_tout(h: &[u8], a: &[u8], n: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(h.len());
    let mut i = 0;
    while i < h.len() {
        if !a.is_empty() && h[i..].starts_with(a) {
            out.extend_from_slice(n);
            i += a.len();
        } else {
            out.push(h[i]);
            i += 1;
        }
    }
    out
}

fn contient(h: &[u8], a: &[u8]) -> bool {
    !a.is_empty() && h.windows(a.len()).any(|w| w == a)
}

/// chemin du TranslationArg d'un SIText f97abdf5 (`mb_fiche.remplacer_chemin_texte`)
fn remplacer_chemin_texte(t: &mut Modele, r: i64, ancien: &str, nouveau: &str) -> Result<bool> {
    let mut args = args_de(t, r, "TextBinding")?;
    let mut old = write_varint(ancien.len() as u64);
    old.extend_from_slice(ancien.as_bytes());
    let mut new = write_varint(nouveau.len() as u64);
    new.extend_from_slice(nouveau.as_bytes());
    for i in 0..args.len() {
        if contient(&args[i].1, &old) {
            args[i].1 = remplacer_tout(&args[i].1, &old, &new);
            poser_args(t, r, "TextBinding", &args);
            return Ok(true);
        }
    }
    Ok(false)
}

// ---------------------------------------------------------------- sources
pub(crate) struct Sources {
    jauge: Src,
    echelle: Src,
    nombre: Src,
    pourcent: Src,
    groupe: Src,
    bouton: Src,
    aiguillage: Src,
    variables: Src,
    regleur: Src,
    /// SIVisible « entier OP valeur »
    visible: (Modele, i64),
}

fn fn_de(s: &Modele, r: i64, cle: &str) -> String {
    let Some(sd) = s.sd(r) else { return String::new() };
    if !matches!(sd.get(cle), Some(Value::Map(_))) {
        return String::new();
    }
    vf(sd, cle)
        .and_then(|f| f.get("m_target"))
        .and_then(|t| t.get("m_guid"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn texte_avec(s: &Modele, r: i64, morceau: &str) -> bool {
    let Some(b) = s.sd(r).and_then(|sd| sd.get("TextBinding")) else { return false };
    if !matches!(b, Value::Map(_)) || b.get("m_kind").and_then(Value::as_i64) != Some(2) {
        return false;
    }
    b.get("m_visualFunction")
        .and_then(|f| f.get("m_inputs"))
        .and_then(|i| i.get("m_variable"))
        .and_then(|v| v.get("m_argumentBytes"))
        .and_then(crate::modele::octets)
        .is_some_and(|o| contient(&o, morceau.as_bytes()))
}

const SRC_AIGUILLAGE_SECOURS: &str = "AttributesTableTemplate"; // #IsGoalkeeper (person.IsGoalkeeper)
const SRC_VARIABLES_SECOURS: &str = "PlayerRecommendationsMainBlock"; // élément BindingVariables (fiche_joueur_plus)

fn ouvrir_src(l: &Lecture, nom: &str) -> Result<Option<Modele>> {
    Ok(cellule::source(l.ateliers, nom)?.map(|(m, _)| m))
}

fn trouver_src(l: &Lecture, nom: &str, pred: impl Fn(&Modele, i64) -> bool) -> Result<Option<Src>> {
    let Some(s) = ouvrir_src(l, nom)? else { return Ok(None) };
    Ok(premier(&s, None, &pred).map(|r| Src { t: s, r }))
}

pub(crate) fn sources(l: &Lecture) -> Result<std::result::Result<Sources, String>> {
    let jauge = trouver_src(l, SRC_JAUGE, |s, r| typ(s, r).ends_with("SIRadialGauge") && fn_de(s, r, "BindFunction") == FN_JAUGE)?;
    let echelle =
        trouver_src(l, SRC_ECHELLE, |s, r| typ(s, r).ends_with("SIStyleSetter") && fn_de(s, r, "BindFunction") == FN_ECHELLE)?;
    let nombre = trouver_src(l, SRC_NOMBRE, |s, r| typ(s, r).ends_with("SIText") && texte_avec(s, r, "PossessionWonPer90"))?;
    let pourcent =
        trouver_src(l, SRC_POURCENT, |s, r| typ(s, r).ends_with("SIText") && texte_avec(s, r, "PassCompletionPercentage"))?;
    let entier = trouver_src(l, SRC_NOMBRE, |s, r| typ(s, r).ends_with("SIText") && texte_avec(s, r, SRC_ENTIER_CHEMIN))?;
    let groupe = trouver_src(l, SRC_BOUTONS, |s, r| typ(s, r).ends_with("ButtonGroup"))?;
    let bouton = trouver_src(l, SRC_BOUTONS, |s, r| {
        typ(s, r).ends_with("SIButton") && s.enfants(r).iter().any(|&k| typ(s, k).ends_with("SIText"))
    })?;
    // FM 27.2 : la fiche d'origine n'a plus #IsGoalkeeper ni d'élément BindingVariables (seulement le Component) ;
    // la fiche du jeu ne les avait que par une ancienne pizza -> installation neuve = plus de pizza du tout (le
    // testeur : « Moneyball ne change rien »). Secours : modèles de FM qui les ont encore.
    let est_aig = |s: &Modele, r: i64| typ(s, r).ends_with("BindableSwitchElement") && s.nom(r) == "IsGoalkeeper";
    let est_var = |s: &Modele, r: i64| typ(s, r) == "SI.Bindable.BindingVariables";
    let mut aiguillage = None;
    for m in [MODELE, SRC_AIGUILLAGE_SECOURS] {
        aiguillage = trouver_src(l, m, est_aig)?;
        if aiguillage.is_some() {
            break;
        }
    }
    let mut variables = None;
    for m in [MODELE, SRC_VARIABLES_SECOURS] {
        variables = trouver_src(l, m, est_var)?;
        if variables.is_some() {
            break;
        }
    }
    let regleur = trouver_src(l, SRC_REGLEUR, |s, r| {
        typ(s, r).ends_with("BindingSetter")
            && s.sd(r).and_then(|d| d.get("BindFunction")).and_then(Value::as_list).is_some_and(|l| {
                l.iter().any(|f| f.get("m_target").and_then(|t| t.get("m_guid")).and_then(Value::as_str) == Some(FN_REGLER_SI))
            })
    })?;
    let visible = crate::pastilles::visible_model(l)?;
    let noms =
        ["jauge", "echelle", "nombre", "pourcent", "entier", "groupe", "bouton", "aiguillage", "variables", "regleur", "visible"];
    let presents = [
        jauge.is_some(), echelle.is_some(), nombre.is_some(), pourcent.is_some(), entier.is_some(), groupe.is_some(),
        bouton.is_some(), aiguillage.is_some(), variables.is_some(), regleur.is_some(), visible.is_some(),
    ];
    let manque: Vec<&str> = noms.iter().zip(presents).filter(|(_, ok)| !ok).map(|(n, _)| *n).collect();
    if !manque.is_empty() {
        return Ok(Err(format!("modèles de FM introuvables : {}", manque.join(", "))));
    }
    Ok(Ok(Sources {
        jauge: jauge.unwrap(),
        echelle: echelle.unwrap(),
        nombre: nombre.unwrap(),
        pourcent: pourcent.unwrap(),
        groupe: groupe.unwrap(),
        bouton: bouton.unwrap(),
        aiguillage: aiguillage.unwrap(),
        variables: variables.unwrap(),
        regleur: regleur.unwrap(),
        visible: visible.unwrap(),
    }))
}

// ---------------------------------------------------------------- géométrie / contexte
#[derive(Clone, Copy)]
struct Geo {
    d: f64,
    rx: f64,
    ry: f64,
    ll: f64,
    hl: f64,
    lg: f64,
    hg: f64,
    tv: Option<f64>,
    tl: Option<f64>,
    /// hauteur d'une ligne de la liste Stats /90
    ligne: f64,
}

fn geo(d: f64, rx: f64, ry: f64, ll: f64, hl: f64) -> Geo {
    Geo {
        d,
        rx,
        ry,
        ll,
        hl,
        lg: (2.0 * (rx + ll / 2.0)).trunc() + 8.0,
        hg: (2.0 * (ry + hl / 2.0)).trunc() + 8.0,
        tv: None,
        tl: None,
        ligne: HAUT_LIGNE_LISTE,
    }
}

const GEO_FICHE: (f64, f64, f64, f64, f64) = (320.0, 320.0, 250.0, 160.0, 44.0);

struct Ctx<'a> {
    g: Geo,
    sujet: String,
    src: &'a Sources,
    /// dessin moderne de la pizza (option `pizza_style`)
    moderne: bool,
    /// postes et boutons seulement : l'appelant dessine
    nue: bool,
}

fn texte_fixe(t: &mut Modele, src: &Src, parent: i64, texte: &str, classes: &[&str]) -> Result<i64> {
    let texte = traduit(texte);
    let texte = texte.as_str();
    let r = copie(t, src, parent, None, false, false)?;
    if let Some(sd) = t.sd_mut(r) {
        if let Some(tb) = sd.get_mut("TextBinding") {
            tb.set("m_kind", Value::Int(0));
            if let Some(pth) = tb.get_mut("m_direct").and_then(|d| d.get_mut("Path")) {
                pth.set("m_path", Value::from(""));
            }
        }
        sd.set("TextBinding_UxmlAttributeFlags", Value::Int(1));
        sd.set("text", Value::from(texte));
        sd.set("text_UxmlAttributeFlags", Value::Int(1));
        sd.set("DebugDisplay", Value::from(texte));
    }
    t.set_classes(r, classes.iter().map(|c| c.to_string()).collect());
    Ok(r)
}

fn texte_chemin(t: &mut Modele, src: &Src, parent: i64, chemin: &str, classes: &[&str]) -> Result<i64> {
    let r = copie(t, src, parent, None, false, false)?;
    if let Some(sd) = t.sd_mut(r) {
        if let Some(tb) = sd.get_mut("TextBinding") {
            tb.set("m_kind", Value::Int(1));
            if let Some(pth) = tb.get_mut("m_direct").and_then(|d| d.get_mut("Path")) {
                pth.set("m_path", Value::from(chemin));
            }
        }
        sd.set("TextBinding_UxmlAttributeFlags", Value::Int(1));
    }
    t.set_classes(r, classes.iter().map(|c| c.to_string()).collect());
    Ok(r)
}

/// liaison directe d'un aiguillage recopié
fn lier(t: &mut Modele, r: i64, chemin: &str, toujours: bool) {
    if let Some(sd) = t.sd_mut(r) {
        if let Some(b) = sd.get_mut("Binding") {
            b.set("m_kind", Value::Int(1));
            if let Some(pth) = b.get_mut("m_direct").and_then(|d| d.get_mut("Path")) {
                pth.set("m_path", Value::from(chemin));
            }
        }
        if toujours && sd.get("AlwaysInstantiate").is_some() {
            sd.set("AlwaysInstantiate", Value::Int(0));
        }
    }
}

fn var(nom: &str, donnee: &str) -> Value {
    mapv(&[("m_name", Value::from(nom)), ("m_scopeValue", mapv(&[("m_serializedData", Value::from(donnee))]))])
}

fn var_vue() -> Value {
    var(VAR_VUE, &format!("Int|0|(Session,Implicit,{{{VAR_VUE}}},{{{VAR_VUE}}})"))
}

// ---------------------------------------------------------------- construction (mb_fiche)
fn cible(t: &Modele) -> Option<i64> {
    let sw = premier(t, None, |t, r| {
        typ(t, r).ends_with("BindableSwitchElement") && t.liaison(r, "Binding").unwrap_or_default().to_lowercase() == "polygonselected"
    })?;
    t.enfants(sw).first().copied()
}

const CLASSE_LISTE_FORCEE: &str = "uipicker-mb-liste-forcee";

fn chemin_direct_mut(t: &mut Modele, r: i64) -> Option<&mut Value> {
    let b = t.sd_mut(r)?.get_mut("Binding")?;
    if b.get("m_kind").and_then(Value::as_i64) != Some(1) {
        return None;
    }
    b.get_mut("m_direct")?.get_mut("Path")?.get_mut("m_path")
}

/// `mb_fiche.forcer_liste` (le joueur : « certains ont toujours le polygone ») : le choix liste / polygone de FM
/// (polygonselected) est gardé chez chacun ; ceux qui avaient le polygone ne voyaient pas la vue liste (où est la
/// pizza) : chaque liaison directe sur polygonselected -> const.False (vue liste toujours), repérée pour le retrait
fn forcer_liste(t: &mut Modele) -> usize {
    let mut n = 0;
    for r in t.parcours(None) {
        let Some(p) = chemin_direct_mut(t, r) else { continue };
        if p.as_str().unwrap_or("").to_lowercase() != "polygonselected" {
            continue;
        }
        *p = Value::from("const.False");
        if !a_classe(t, r, CLASSE_LISTE_FORCEE) {
            ajouter(t, r, &[CLASSE_LISTE_FORCEE]);
        }
        n += 1;
    }
    n
}

/// `mb_fiche.rendre_choix` : retrait, les liaisons forcées reprennent polygonselected
fn rendre_choix(t: &mut Modele) -> usize {
    let mut n = 0;
    for r in t.parcours(None) {
        if !a_classe(t, r, CLASSE_LISTE_FORCEE) {
            continue;
        }
        if let Some(p) = chemin_direct_mut(t, r) {
            *p = Value::from("polygonselected");
        }
        retirer_classes(t, r, &[CLASSE_LISTE_FORCEE]);
        n += 1;
    }
    n
}

fn retirer_ecran(t: &mut Modele, f: Option<&mut Feuille>) -> Result<bool> {
    let rendu = rendre_choix(t) > 0;
    let rendu = defaire_bouton_infos(t)? || rendu;
    if let Some(f) = f {
        for r in t.parcours(None) {
            let cl = t.classes(r);
            if cl.iter().any(|c| c == CLASSE_COL_LARGE) {
                f.styler(t, r, &[("max-width", fl(LARGEUR_COL_FM_PLUS))])?;
                t.set_classes(r, cl.into_iter().filter(|c| c != CLASSE_COL_LARGE).collect());
            }
        }
    }
    let tous = t.parcours(None);
    let old: Vec<i64> = tous.iter().copied().filter(|&r| t.nom(r) == NOM || a_classe(t, r, CLASSE_PC)).collect();
    let marques = [CLASSE_CACHE, CLASSE_MASQUE, CLASSE_ECRASE];
    let caches: Vec<i64> =
        tous.iter().copied().filter(|&r| t.classes(r).iter().any(|c| marques.contains(&c.as_str()))).collect();
    for &r in &caches {
        let cl = t.classes(r).into_iter().filter(|c| !marques.contains(&c.as_str())).collect();
        t.set_classes(r, cl);
    }
    for &r in &old {
        retirer(t, r);
    }
    Ok(rendu || !old.is_empty() || !caches.is_empty())
}

fn retirer_classes(t: &mut Modele, r: i64, cs: &[&str]) {
    let cl = t.classes(r).into_iter().filter(|c| !cs.contains(&c.as_str())).collect();
    t.set_classes(r, cl);
}

fn ranger_entrainement(t: &mut Modele, f: &mut Feuille, carte: i64) -> Result<()> {
    for r in t.parcours(Some(carte)).into_iter().filter(|&r| t.nom(r) == "Position").collect::<Vec<_>>() {
        poser_regle(f, t, r, display_none())?;
    }
    for dd in t.parcours(Some(carte)).into_iter().filter(|&r| t.nom(r) == "Dropdowns").collect::<Vec<_>>() {
        let mut a = dd;
        while a != carte {
            let Some(pa) = t.parent_de(a) else { break };
            a = pa;
            if a != carte {
                f.styler(t, a, &[("flex-grow", fl(1.0))])?;
            }
        }
        poser_regle(
            f,
            t,
            dd,
            vec![
                p(pid("flex-direction"), 7, mot("row")),
                p(FLEX_WRAP, 7, mot("wrap")),
                p(ALIGN_CONTENT, 7, mot("stretch")),
                p(pid("flex-grow"), 2, fl(1.0)),
                p(pid("width"), 3, pc(100.0)),
                p(pid("padding-left"), 3, px(0.0)),
                p(pid("padding-right"), 3, px(0.0)),
            ],
        )?;
        for k in t.enfants(dd) {
            let ligne = t.nom(k) == "positions";
            poser_regle(
                f,
                t,
                k,
                vec![
                    p(pid("width"), 3, pc(if ligne { 100.0 } else { 50.0 })),
                    p(pid("padding-right"), 3, px(if ligne { 0.0 } else { 8.0 })),
                    p(pid("justify-content"), 7, mot("center")),
                    p(pid("align-items"), 7, mot("stretch")),
                    p(pid("flex-shrink"), 2, fl(0.0)),
                ],
            )?;
            if ligne {
                for kk in t.enfants(k) {
                    f.styler(t, kk, &[("flex-grow", fl(1.0))])?;
                    retirer_classes(t, kk, &["align-items-start", "width-50-percent"]);
                }
            } else {
                retirer_classes(t, k, &["align-items-start"]);
            }
        }
    }
    Ok(())
}

fn masquer_pc(t: &mut Modele, r: i64) {
    let tp = typ(t, r).to_string();
    if tp.ends_with("SIVisible") || tp.ends_with("BindingVariables") || tp.ends_with("BindingRemapper") {
        ajouter_si_absent(t, r, CLASSE_ECRASE);
        for k in t.enfants(r) {
            masquer_pc(t, k);
        }
        return;
    }
    ajouter_si_absent(t, r, CLASSE_MASQUE);
}

/// `pour_contre_a_droite` : None si la colonne du skin manque ; sinon (efficacité, entraînement)
fn pour_contre_a_droite(l: &Lecture, c: &Ctx, t: &mut Modele, f: &mut Feuille) -> Result<Option<(bool, bool)>> {
    let col = premier(t, None, |t, r| t.nom(r) == COLONNE_POLYGONE);
    let pc_src = premier(t, None, |t, r| t.nom(r) == POUR_CONTRE);
    let (Some(col), Some(pc_src)) = (col, pc_src) else { return Ok(None) };
    let mut blocs = t.enfants(col);
    if let Some(ligne) = premier(t, None, |t, r| t.nom(r) == "UIPickerLignePolygone") {
        blocs.extend(t.enfants(ligne).into_iter().filter(|&r| a_classe(t, r, "uipicker-si-polygone")));
        attacher(t, ligne);
    }
    regle_classe(f, CLASSE_MASQUE, display_none())?;
    regle_classe(
        f,
        CLASSE_ECRASE,
        vec![
            p(pid("flex-grow"), 2, fl(0.0)),
            p(pid("flex-shrink"), 2, fl(1.0)),
            p(pid("height"), 3, px(0.0)),
            p(pid("min-height"), 3, px(0.0)),
            p(FLEX_BASIS, 2, fl(0.0)),
        ],
    )?;
    for r in blocs {
        masquer_pc(t, r);
    }
    for r in t.parcours(None) {
        if typ(t, r).ends_with("FMSpiderChart") {
            masquer_pc(t, r);
        }
    }
    attacher(t, col);
    let sw = copie(t, &c.src.aiguillage, col, None, false, false)?;
    lier(t, sw, MODE, true);
    t.set_classes(sw, vec![CLASSE_PC.into()]);
    regle(f, t, sw, &[("flex-grow", fl(1.0)), ("flex-direction", mot("column"))])?;
    let mut etat = (false, false);
    for mode in 0..3 {
        let enfant = plain(t, sw, None, &[], "")?;
        regle(f, t, enfant, &[("flex-grow", fl(1.0)), ("flex-direction", mot("column"))])?;
        if mode == 1 {
            regle(f, t, enfant, &[("flex-grow", fl(1.0)), ("flex-direction", mot("column")), ("min-width", fl(LARGEUR_COL_MOYEN))])?;
            f.styler(t, col, &[("max-width", fl(LARGEUR_COL_MOYEN))])?;
            ajouter_si_absent(t, col, CLASSE_COL_LARGE);
            etat = efficacite_progression(l, c, t, f, enfant)?;
            continue;
        }
        let pcr = copie_ici(t, pc_src, enfant, None, true)?;
        for r in t.parcours(Some(pcr)) {
            retirer_classes(t, r, &[CLASSE_MASQUE, CLASSE_ECRASE]);
        }
        for r in t.parcours(Some(pcr)) {
            let nom = t.nom(r);
            if ["pros", "cons", "pros-list", "const-list", "cons-list"].contains(&nom.as_str()) {
                let cl = t.classes(r);
                let mut n = cl.clone();
                for x in ["flex-grow-class", "flex-basis-0"] {
                    if !cl.iter().any(|c| c == x) {
                        n.push(x.to_string());
                    }
                }
                t.set_classes(r, n);
                let ri = t.elem(r).and_then(|e| e.get("m_RuleIndex")).and_then(Value::as_i64).unwrap_or(-1);
                if (nom == "pros" || nom == "cons") && ri == -1 {
                    regle(f, t, r, &[("min-height", fl(0.0)), ("overflow", mot("hidden"))])?;
                }
            }
        }
    }
    Ok(Some(etat))
}

fn efficacite_progression(l: &Lecture, c: &Ctx, t: &mut Modele, f: &mut Feuille, parent: i64) -> Result<(bool, bool)> {
    let Some(rm_model) = premier(t, None, |t, r| typ(t, r).ends_with("BindingRemapper")) else { return Ok((false, false)) };
    let titre_cl = ["body-xs-strong", "global-text-secondary", "margin-bottom-global-gap-small"];
    let base = |plus_css: Css| -> Css {
        let mut v: Css = vec![
            ("flex-shrink", fl(0.0)),
            ("align-self", mot("stretch")),
            ("overflow", mot("hidden")),
            ("padding-left", fl(8.0)),
            ("padding-right", fl(8.0)),
            ("padding-top", fl(6.0)),
            ("padding-bottom", fl(6.0)),
        ];
        for (k, x) in plus_css {
            match v.iter_mut().find(|(kk, _)| *kk == k) {
                Some(place) => place.1 = x,
                None => v.push((k, x)),
            }
        }
        v
    };
    let cpe = et::boite(t, f, parent, &base(vec![("margin-bottom", fl(6.0))]), &["column-direction-normal"], "")?;
    texte_fixe(t, &c.src.nombre, cpe, "Efficacité tactique", &titre_cl)?;
    let fixe: Css = vec![("flex-shrink", fl(0.0)), ("align-self", mot("stretch")), ("overflow", mot("hidden"))];
    let rang = et::boite(t, f, cpe, &fixe, &["column-direction-normal", "align-items-stretch"], "")?;
    let ge = et::boite(t, f, rang, &fixe, &["column-direction-normal"], "")?;
    let de = et::boite(
        t,
        f,
        rang,
        &plus(fixe.clone(), vec![("justify-content", mot("center")), ("margin-top", fl(6.0))]),
        &["column-direction-normal"],
        "",
    )?;
    let mut m1 = et::tuile_fm(
        l,
        t,
        f,
        ge,
        rm_model,
        et::MODELE_EFFICACITE,
        &[("team", ("person.Team", et::EQUIPE)), ("player", ("person", et::JOUEUR))],
        true,
    )?;
    if m1.is_none() {
        let jauge = premier(t, Some(ge), |t, r| t.template_alias(r) == ALIAS_JAUGE_EFFICACITE);
        let rangee = premier(t, Some(ge), |t, r| {
            let cl = t.classes(r);
            cl.iter().any(|c| c == "row-direction-normal") && cl.iter().any(|c| c == "margin-bottom-global-gap-regular")
        });
        match (jauge, rangee) {
            (Some(j), Some(rg)) => {
                let bloc = t.parent_de(j).ok_or_else(|| Error("jauge sans parent".into()))?;
                t.deplacer(bloc, rg, None)?;
                f.styler(t, rg, &[("align-items", mot("center")), ("margin-bottom", fl(2.0))])?;
                f.styler(
                    t,
                    bloc,
                    &[
                        ("margin-left", fl(12.0)),
                        ("margin-right", fl(crate::fiche_joueur_plus::DECALAGE_JAUGE_EFF)),
                        ("flex-shrink", fl(0.0)),
                    ],
                )?;
            }
            _ => m1 = Some("efficacité : jauge ou rangée du titre introuvable".into()),
        }
        for r in t.parcours(Some(ge)) {
            if t.nom(r) == "player-section" {
                f.styler(t, r, &[("flex-grow", fl(0.0))])?;
            }
        }
    }
    let ctx = et::remapper(t, rm_model, de, &[("player", ("person", et::JOUEUR))], &["align-self-stretch"])?;
    let eff = "person.Team.TacticalEffectivenessForPlayer";
    let n = et::TYPE_NOTE_EFFICACITE;
    let overall = format!("{eff}.OverallEffectiveness");
    let tu = format!("{eff}.TacticalUnderstanding.OverallEffectiveness");
    let pa = format!("{eff}.PlayerAbility.OverallEffectiveness");
    let pb = format!("{eff}.PlayerBuyIn.OverallEffectiveness");
    let nm = format!("{eff}.NextMatchInformation.OverallEffectiveness");
    let m2 = et::tuile_fm(
        l,
        t,
        f,
        ctx,
        rm_model,
        et::MODELE_EFFICACITE_TABLEAU,
        &[
            ("effectiveness", (eff, et::TYPE_EFFICACITE)),
            ("tactic", ("person.Team.Tactic", et::TYPE_TACTIQUE)),
            ("showheader", ("const.false", 0)),
            ("player", ("person", et::JOUEUR)),
            ("overall", (overall.as_str(), n)),
            ("tacticalunderstanding", (tu.as_str(), n)),
            ("playerability", (pa.as_str(), n)),
            ("playerbuyin", (pb.as_str(), n)),
            ("nextmatchinformation", (nm.as_str(), n)),
        ],
        true,
    )?;
    if m2.is_none() {
        let h = HAUTEUR_LIGNE_EFFICACITE;
        for r in t.parcours(Some(de)) {
            if et::EFFICACITE_LIGNES.contains(&t.nom(r).as_str()) {
                f.styler(t, r, &[("height", fl(h)), ("min-height", fl(h)), ("max-height", fl(h))])?;
            }
        }
        let a_retirer: Vec<i64> = t
            .parcours(Some(de))
            .into_iter()
            .filter(|&r| t.nom(r) == "header" || t.template_alias(r) == "layout-divider-solid-horizontal")
            .collect();
        for r in a_retirer {
            retirer(t, r);
        }
    }
    let efficacite = m1.is_none() && m2.is_none();
    let cpp = et::boite(
        t,
        f,
        parent,
        &base(vec![("flex-grow", fl(1.0)), ("flex-shrink", fl(1.0)), ("min-height", fl(HAUTEUR_PROGRESSION))]),
        &["column-direction-normal"],
        "",
    )?;
    texte_fixe(t, &c.src.nombre, cpp, "Entraînement individuel", &titre_cl)?;
    let m3 = et::tuile_fm(
        l,
        t,
        f,
        cpp,
        rm_model,
        MODELE_ENTRAINEMENT,
        &[
            ("person", ("person", et::JOUEUR)),
            ("player", ("person", et::JOUEUR)),
            ("team", ("person.Team", et::EQUIPE)),
            ("training", ("person.PlayerTraining", TYPE_ENTRAINEMENT)),
        ],
        true,
    )?;
    if m3.is_none() {
        ranger_entrainement(t, f, cpp)?;
    }
    Ok((efficacite, m3.is_none()))
}

fn regler_echelle(t: &mut Modele, r: i64, chemin: &str, max_px: f64) -> Result<()> {
    let mut args = args_de(t, r, "BindFunction")?;
    for a in args.iter_mut() {
        if a.0.starts_with(T_CHEMIN) {
            a.1 = chemin_arg(chemin);
        }
    }
    let singles: Vec<usize> = (0..args.len()).filter(|&i| args[i].0 == T_SINGLE).collect();
    if singles.len() < 2 {
        return Err(Error("échelle : arguments inattendus".into()));
    }
    args[singles[0]].1 = 0f32.to_le_bytes().to_vec();
    args[singles[1]].1 = (max_px as f32).to_le_bytes().to_vec();
    for a in args.iter_mut() {
        if a.0 == T_BOOL {
            a.1 = vec![0];
        }
    }
    poser_args(t, r, "BindFunction", &args);
    Ok(())
}

/// jauge ronde de FM remplie par VAR_ARC (de 0 à ECHELLE_ARC)
fn jauge_pleine(t: &mut Modele, src: &Src, parent: i64) -> Result<i64> {
    let j = copie(t, src, parent, None, false, false)?;
    let mut a = args_de(t, j, "BindFunction")?;
    for x in a.iter_mut() {
        if x.0.starts_with(T_CHEMIN) {
            x.1 = chemin_arg(VAR_ARC);
        } else if x.0 == T_BOOL {
            x.1 = vec![0];
        } else if x.0 == T_SINGLE {
            x.1 = (ECHELLE_ARC as f32).to_le_bytes().to_vec();
        }
    }
    poser_args(t, j, "BindFunction", &a);
    if matches!(t.sd(j).and_then(|sd| sd.get("RadialGaugeInitFunc")), Some(Value::Map(_))) {
        let mut ini = args_de(t, j, "RadialGaugeInitFunc")?;
        let ints: Vec<usize> = (0..ini.len()).filter(|&i| ini[i].0 == T_INT).collect();
        if ints.len() == 3 {
            ini[ints[0]].1 = 0i32.to_le_bytes().to_vec();
            ini[ints[1]].1 = (ECHELLE_ARC as i32).to_le_bytes().to_vec();
            ini[ints[2]].1 = 0i32.to_le_bytes().to_vec();
            poser_args(t, j, "RadialGaugeInitFunc", &ini);
        }
    }
    Ok(j)
}

fn secteur(c: &Ctx, t: &mut Modele, f: &mut Feuille, graphe: i64, k: usize, n: usize, chemin: &str, maximum: f64) -> Result<()> {
    let g = c.g;
    let calque = plain(t, graphe, None, &[], "")?;
    regle(
        f,
        t,
        calque,
        &[
            ("position", mot("absolute")),
            ("left", fl(0.0)),
            ("top", fl(0.0)),
            ("width", fl(g.lg)),
            ("height", fl(g.hg)),
            ("justify-content", mot("center")),
            ("align-items", mot("center")),
        ],
    )?;
    let clip = copie(t, &c.src.echelle, calque, None, false, false)?;
    regler_echelle(t, clip, &format!("{}{chemin}{FIN}", c.sujet), g.d / maximum)?;
    regle(
        f,
        t,
        clip,
        &plus(
            vec![
                ("width", fl(0.0)),
                ("height", fl(0.0)),
                ("min-width", fl(0.0)),
                ("min-height", fl(0.0)),
                ("flex-shrink", fl(0.0)),
                ("overflow", mot("hidden")),
            ],
            rond(9999.0),
        ),
    )?;
    let angle = k as f64 * 360.0 / n as f64 + ECART_DEG / 2.0;
    for (i, b) in BORNES.iter().enumerate() {
        let d = g.d * b;
        let j = jauge_pleine(t, &c.src.jauge, clip)?;
        t.set_classes(j, vec![format!("uipicker-mb-bande-{i}")]);
        regle_ex(
            f,
            t,
            j,
            &[
                ("position", mot("absolute")),
                ("left", pc(50.0)),
                ("top", pc(50.0)),
                ("margin-left", fl(-d / 2.0)),
                ("margin-top", fl(-d / 2.0)),
                ("width", fl(d)),
                ("height", fl(d)),
            ],
            Some(angle),
            None,
        )?;
    }
    Ok(())
}

/// texte de la valeur d'une stat ; (élément, chemin remplacé ?)
fn valeur_stat(c: &Ctx, t: &mut Modele, parent: i64, cle: &str) -> Result<(i64, bool)> {
    let (chemin, _, pourcent) = stat(cle);
    let complet = format!("{}{chemin}{FIN}", c.sujet);
    if STATS_ENTIERES.contains(&cle) {
        return Ok((texte_chemin(t, &c.src.nombre, parent, &complet, &[])?, true));
    }
    if pourcent {
        let v = copie(t, &c.src.pourcent, parent, None, false, false)?;
        let ok = remplacer_chemin_texte(t, v, "allcomps.PassCompletionPercentage", &complet)?;
        return Ok((v, ok));
    }
    let v = copie(t, &c.src.nombre, parent, None, false, false)?;
    let ok = remplacer_chemin_texte(t, v, "SeasonStats.PossessionWonPer90", &complet)?;
    Ok((v, ok))
}

fn legende(c: &Ctx, t: &mut Modele, f: &mut Feuille, graphe: i64, k: usize, n: usize, cle: &str) -> Result<bool> {
    let g = c.g;
    let (_, libelle, _) = stat(cle);
    let a = ((k as f64 + 0.5) * 360.0 / n as f64).to_radians();
    let cx = g.lg / 2.0 + g.rx * a.sin();
    let cy = g.hg / 2.0 - g.ry * a.cos();
    let boite = plain(t, graphe, None, &[], "")?;
    regle(
        f,
        t,
        boite,
        &[
            ("position", mot("absolute")),
            ("left", fl(cx - g.ll / 2.0)),
            ("top", fl(cy - g.hl / 2.0)),
            ("width", fl(g.ll)),
            ("height", fl(g.hl)),
            ("align-items", mot("center")),
            ("justify-content", mot("center")),
        ],
    )?;
    let coul = GENRES[genre(cle)].1;
    let pastille = plain(t, boite, None, &[], "")?;
    regle(
        f,
        t,
        pastille,
        &plus(
            plus(
                vec![
                    ("align-items", mot("center")),
                    ("padding-left", fl(10.0)),
                    ("padding-right", fl(10.0)),
                    ("padding-top", fl(3.0)),
                    ("padding-bottom", fl(4.0)),
                    ("flex-shrink", fl(0.0)),
                    ("background-color", rgba(coul, 0.13)),
                ],
                bordure(1.0, rgba(coul, 0.75)),
            ),
            rond(12.0),
        ),
    )?;
    let (v, ok) = valeur_stat(c, t, pastille, cle)?;
    t.set_classes(v, vec!["body-md-strong".into(), "global-text-primary".into()]);
    let lib = texte_fixe(t, &c.src.nombre, pastille, libelle, &["body-xs-regular", "global-text-secondary"])?;
    if let Some(tv) = g.tv {
        regle(f, t, v, &[("font-size", fl(tv))])?;
    }
    if let Some(tl) = g.tl {
        regle(f, t, lib, &[("font-size", fl(tl))])?;
    }
    Ok(ok)
}

fn sans_souris(t: &mut Modele, racine: i64) {
    let mut boutons: HashSet<i64> = HashSet::new();
    for r in t.parcours(Some(racine)) {
        if typ(t, r).ends_with("ButtonGroup") {
            boutons.extend(t.parcours(Some(r)));
        }
    }
    for r in t.parcours(Some(racine)) {
        if a_classe(t, r, stats90::CLASSE_SURVOL) {
            continue; // texte coupé : texte entier au survol
        }
        if !boutons.contains(&r) {
            if let Some(sd) = t.sd_mut(r) {
                sd.set("pickingMode", Value::Int(1));
                sd.set("pickingMode_UxmlAttributeFlags", Value::Int(1));
            }
        } else if typ(t, r).ends_with("SIButton") {
            sd_set(t, r, "focusable", Value::Int(0));
            sd_set(t, r, "focusable_UxmlAttributeFlags", Value::Int(0));
        }
    }
}

fn pizza_modes(c: &Ctx, t: &mut Modele, f: &mut Feuille, racine: i64, modes: &[(f64, bool)], pieds: Option<i64>, liste: Liste) -> Result<usize> {
    let debut = f.nombre_regles()?;
    let sw = copie(t, &c.src.aiguillage, racine, None, false, false)?;
    lier(t, sw, MODE, true);
    regle(f, t, sw, &[("flex-grow", fl(1.0)), ("flex-direction", mot("column"))])?;
    let mut erreurs = 0;
    for (mode, &(echelle, droite)) in modes.iter().enumerate() {
        let enfant = plain(t, sw, None, &[], "")?;
        regle(f, t, enfant, &[("flex-grow", fl(1.0)), ("flex-direction", mot("column"))])?;
        erreurs += pizza_postes(c, t, f, enfant, pieds, mode, echelle, droite, liste)?;
    }
    if c.moderne {
        stats90::pizza::une_fois(t, f, debut);
    }
    Ok(erreurs)
}

#[allow(clippy::too_many_arguments)]
fn pizza_postes(
    c: &Ctx,
    t: &mut Modele,
    f: &mut Feuille,
    racine: i64,
    pieds: Option<i64>,
    mode: usize,
    echelle: f64,
    droite: bool,
    liste: Liste,
) -> Result<usize> {
    let g = c.g;
    let vars_ = copie(t, &c.src.regleur, racine, None, false, false)?;
    let mut vv = vec![var(VAR_POSTE, "Int|0|"), var("uipickermbzero", "Int|0|")];
    for i in 0..DEPARTS.len() - 1 {
        vv.push(var(&format!("uipickermbd{i}"), "Int|0|"));
    }
    for (masque, bouton) in DEPARTS {
        vv.push(var(&format!("uipickermbm{masque}"), &format!("Int|{masque}|")));
        vv.push(var(&format!("uipickermbb{bouton}"), &format!("Int|{bouton}|")));
    }
    sd_set(t, vars_, "ValueVariables", Value::List(vv));
    sd_set(t, vars_, "ValueVariables_UxmlAttributeFlags", Value::Int(1));
    let modele_fn = t
        .sd(vars_)
        .and_then(|sd| sd.get("BindFunction"))
        .and_then(Value::as_list)
        .and_then(|l| {
            l.iter()
                .find(|f| f.get("m_target").and_then(|t| t.get("m_guid")).and_then(Value::as_str) == Some(FN_REGLER_SI))
                .cloned()
        })
        .ok_or_else(|| Error("régleur sans sa fonction".into()))?;
    let mut fns = Vec::new();
    for (i, (masque, bouton)) in DEPARTS.iter().enumerate() {
        let sinon = if i == 0 { "uipickermbzero".to_string() } else { format!("uipickermbd{}", i - 1) };
        let dest = if i == DEPARTS.len() - 1 { VAR_POSTE.to_string() } else { format!("uipickermbd{i}") };
        let mut fnv = modele_fn.clone();
        let mut args = args_fn(&fnv)?;
        let chemins = [
            format!("uipickermbb{bouton}"),
            sinon,
            dest,
            format!("{}BestSinglePositionMask", c.sujet),
            format!("uipickermbm{masque}"),
        ];
        let mut it = chemins.iter();
        for a in args.iter_mut() {
            if a.0.starts_with(T_CHEMIN) {
                let ch = it.next().ok_or_else(|| Error("régleur : trop de chemins".into()))?;
                a.1 = chemin_arg(ch);
            } else if a.0.ends_with(b"ComparisonOperator]") {
                a.1 = 2i32.to_le_bytes().to_vec();
            } else if a.0 == T_BOOL {
                a.1 = vec![0];
            }
        }
        poser_args_fn(&mut fnv, &args);
        fns.push(fnv);
    }
    sd_set(t, vars_, "BindFunction", Value::List(fns));
    sd_set(t, vars_, "BindFunction_UxmlAttributeFlags", Value::Int(1));
    regle(f, t, vars_, &[("flex-grow", fl(1.0)), ("flex-direction", mot(if droite { "row" } else { "column" }))])?;
    let plot = plain(t, vars_, None, &[], "")?;
    regle(f, t, plot, &[("flex-grow", fl(1.0)), ("align-items", mot("center")), ("justify-content", mot("center"))])?;
    let aig = if echelle == 1.0 {
        let aig = copie(t, &c.src.aiguillage, plot, None, false, false)?;
        regle(f, t, aig, &[("width", fl(g.lg)), ("height", fl(g.hg)), ("flex-shrink", fl(0.0))])?;
        aig
    } else {
        let (lw, lh) = (g.lg * echelle, g.hg * echelle);
        let zoom = plain(t, plot, None, &[], "")?;
        regle(f, t, zoom, &[("width", fl(lw)), ("height", fl(lh)), ("flex-shrink", fl(0.0))])?;
        let aig = copie(t, &c.src.aiguillage, zoom, None, false, false)?;
        regle_ex(
            f,
            t,
            aig,
            &[
                ("position", mot("absolute")),
                ("left", fl((lw - g.lg) / 2.0)),
                ("top", fl((lh - g.hg) / 2.0)),
                ("width", fl(g.lg)),
                ("height", fl(g.hg)),
            ],
            None,
            Some(echelle),
        )?;
        aig
    };
    lier(t, aig, VAR_POSTE, false);
    let genres = plain(t, if droite { plot } else { vars_ }, None, &[], "")?;
    regle(
        f,
        t,
        genres,
        &[
            ("flex-direction", mot("row")),
            ("justify-content", mot("center")),
            ("margin-top", fl(4.0)),
            ("margin-bottom", fl(6.0)),
            ("flex-shrink", fl(0.0)),
        ],
    )?;
    for (nom_genre, coul) in GENRES.into_iter().filter(|_| !c.nue) {
        let item = plain(t, genres, None, &[], "")?;
        regle(
            f,
            t,
            item,
            &[("flex-direction", mot("row")), ("align-items", mot("center")), ("margin-left", fl(6.0)), ("margin-right", fl(6.0))],
        )?;
        let point = plain(t, item, None, &[], "")?;
        regle(
            f,
            t,
            point,
            &plus(
                vec![("width", fl(9.0)), ("height", fl(9.0)), ("margin-right", fl(4.0)), ("background-color", rgba(coul, 1.0))],
                rond(5.0),
            ),
        )?;
        texte_fixe(t, &c.src.nombre, item, nom_genre, &["body-xs-regular", "global-text-secondary"])?;
    }
    let mut erreurs = 0;
    let blanc = [1.0, 1.0, 1.0];
    for (_, stats) in POSTES.iter() {
        let n = stats.len();
        let pv = copie(t, &c.src.variables, aig, None, false, false)?;
        let arc = (ECHELLE_ARC as f64 * (360.0 / n as f64 - ECART_DEG) / 360.0).round() as i64;
        sd_set(t, pv, "ValueVariables", Value::List(vec![var(VAR_ARC, &format!("Int|{arc}|"))]));
        sd_set(t, pv, "ValueVariables_UxmlAttributeFlags", Value::Int(1));
        if t.sd(pv).and_then(|sd| sd.get("ReferenceVariables")).is_some() {
            sd_set(t, pv, "ReferenceVariables", Value::List(vec![]));
        }
        regle(f, t, pv, &[("width", fl(g.lg)), ("height", fl(g.hg))])?;
        if c.nue {
            continue;
        }
        if c.moderne {
            let dessin = stats90::pizza::Dessin::pour(&g, stats, echelle, mode);
            erreurs += stats90::pizza::dessiner(c, t, f, pv, stats, &dessin)?;
            continue;
        }
        for b in BORNES {
            let d = g.d * b;
            let cr = plain(t, pv, None, &[], "")?;
            regle(
                f,
                t,
                cr,
                &plus(
                    plus(
                        vec![
                            ("position", mot("absolute")),
                            ("left", fl(g.lg / 2.0 - d / 2.0)),
                            ("top", fl(g.hg / 2.0 - d / 2.0)),
                            ("width", fl(d)),
                            ("height", fl(d)),
                        ],
                        bordure(1.0, rgba(blanc, 0.16)),
                    ),
                    rond(9999.0),
                ),
            )?;
        }
        for (k, (cle, maximum)) in stats.iter().enumerate() {
            let (chemin, _, _) = stat(cle);
            secteur(c, t, f, pv, k, n, chemin, *maximum)?;
            if !legende(c, t, f, pv, k, n, cle)? {
                erreurs += 1;
            }
        }
        for k in 0..n {
            let axe = plain(t, pv, None, &[], "")?;
            regle_ex(
                f,
                t,
                axe,
                &[
                    ("position", mot("absolute")),
                    ("left", fl(g.lg / 2.0 - 1.0)),
                    ("top", fl(g.hg / 2.0 - g.d / 2.0)),
                    ("width", fl(2.0)),
                    ("height", fl(g.d)),
                ],
                Some(k as f64 * 360.0 / n as f64),
                None,
            )?;
            let trait_ = plain(t, axe, None, &[], "")?;
            regle(f, t, trait_, &[("width", fl(2.0)), ("height", fl(g.d / 2.0)), ("background-color", rgba(blanc, 0.35))])?;
        }
    }
    let col = if droite {
        let col = plain(t, vars_, None, &[], "")?;
        regle(
            f,
            t,
            col,
            &[
                ("flex-direction", mot("column")),
                ("justify-content", mot("center")),
                ("align-items", mot("center")),
                ("flex-shrink", fl(0.0)),
                ("padding-left", fl(6.0)),
                ("padding-right", fl(6.0)),
            ],
        )?;
        col
    } else {
        let col = plain(t, vars_, Some(0), &[], "")?;
        regle(
            f,
            t,
            col,
            &[
                ("flex-direction", mot("row")),
                ("justify-content", mot("center")),
                ("flex-shrink", fl(0.0)),
                ("padding-top", fl(6.0)),
                ("margin-bottom", fl(4.0)),
            ],
        )?;
        col
    };
    let grp = copie(t, &c.src.groupe, col, None, false, false)?;
    for cle in ["SelectionBinding", "CurrentSelectedIdBinding"] {
        sd_set(t, grp, cle, mapv(&[("m_path", Value::from(VAR_POSTE))]));
        sd_set(t, grp, &format!("{cle}_UxmlAttributeFlags"), Value::Int(1));
    }
    regle(f, t, grp, &[("flex-direction", mot(if droite { "column" } else { "row" })), ("flex-shrink", fl(0.0))])?;
    for (libelle_poste, _) in POSTES.iter() {
        let b = bouton_vide(c, t, grp)?;
        texte_fixe(t, &c.src.nombre, b, libelle_poste, &["body-sm", "global-text-primary", stats90::CURSEUR])?;
        if droite {
            regle(
                f,
                t,
                b,
                &[
                    ("margin-bottom", fl(3.0)),
                    ("padding-left", fl(8.0)),
                    ("padding-right", fl(8.0)),
                    ("justify-content", mot("center")),
                    ("align-items", mot("center")),
                ],
            )?;
        } else {
            regle(f, t, b, &[("margin-right", fl(4.0)), ("padding-left", fl(8.0)), ("padding-right", fl(8.0))])?;
        }
    }
    if liste != Liste::Non {
        erreurs += vue_liste(c, t, f, vars_, plot, if droite { None } else { Some(genres) }, Some(col), liste, pieds)?;
    } else if let Some(pd) = pieds {
        pieds_en_bas(t, f, pd, vars_)?;
    }
    Ok(erreurs)
}

// ---------------------------------------------------------------- pour les pizzas au percentile (ecrans/rang/pizza.rs)
/// diamètre de la pizza de la fiche
pub(crate) const PIZZA_DIAMETRE: f64 = 440.0;

/// fraction du rayon d'une valeur (0 à 1)
pub(crate) fn creux_pizza(b: f64) -> f64 {
    stats90::pizza::creuser(b)
}

/// les bandes de couleur de la pizza moderne, au diamètre PIZZA_DIAMETRE
pub(crate) fn regles_pizza(f: &mut Feuille) -> Result<()> {
    stats90::pizza::regles_bandes(f, PIZZA_DIAMETRE, stats90::pizza::PREFIXE, regle_classe)
}

pub(crate) fn regle_tournee(o: &mut crate::staff::Ouvert, r: i64, css: &[(&str, Value)], angle: f64, echelle: f64) -> Result<()> {
    regle_ex(&mut o.f, &mut o.t, r, css, Some(angle), Some(echelle))
}

/// postes de la pizza, dans la langue du skin
pub(crate) fn noms_postes() -> Vec<String> {
    POSTES.iter().map(|x| traduit(x.0)).collect()
}

/// les pieds, en bas à droite de la pizza
fn pieds_en_bas(t: &mut Modele, f: &mut Feuille, pieds: i64, parent: i64) -> Result<()> {
    let pp = copie_ici(t, pieds, parent, None, true)?;
    regle(f, t, pp, &[("position", mot("absolute")), ("right", fl(8.0)), ("bottom", fl(4.0)), ("width", fl(300.0))])
}

/// bouton de FM recopié (ses enfants retirés, sans événement)
fn bouton_vide(c: &Ctx, t: &mut Modele, grp: i64) -> Result<i64> {
    let b = copie(t, &c.src.bouton, grp, None, true, true)?;
    sd_set(t, b, "Events", mapv(&[("m_bytes", Value::List(vec![]))]));
    sd_set(t, b, "name", Value::from(""));
    for k in t.enfants(b) {
        retirer(t, k);
    }
    Ok(b)
}

fn pastilles(c: &Ctx, t: &mut Modele, f: &mut Feuille, parent: i64, cle: &str, coul: [f64; 3]) -> Result<()> {
    let pts = plain(t, parent, None, &[], "")?;
    regle(
        f,
        t,
        pts,
        &[
            ("width", fl(LARGEUR_PASTILLES)),
            ("height", fl(PASTILLE + 4.0)),
            ("flex-direction", mot("row")),
            ("align-items", mot("center")),
            ("flex-shrink", fl(0.0)),
            ("margin-left", fl(8.0)),
            ("margin-right", fl(8.0)),
        ],
    )?;
    let fond = stats90::rangee(f, t, pts, coul, 0.16)?;
    regle(
        f,
        t,
        fond,
        &[
            ("position", mot("absolute")),
            ("left", fl(0.0)),
            ("top", fl(2.0)),
            ("width", fl(LARGEUR_PASTILLES)),
            ("height", fl(PASTILLE)),
            ("flex-direction", mot("row")),
        ],
    )?;
    stats90::pastilles_allumees(c, t, f, pts, cle, max_liste(cle), coul)
}

#[allow(clippy::too_many_arguments)]
fn vue_liste(
    c: &Ctx,
    t: &mut Modele,
    f: &mut Feuille,
    vars_: i64,
    plot: i64,
    genres: Option<i64>,
    selecteur: Option<i64>,
    liste: Liste,
    pieds: Option<i64>,
) -> Result<usize> {
    let l = t.sd_mut(vars_).filter(|_| liste == Liste::Bouton);
    if let Some(l) = l.and_then(|sd| sd.get_mut("ValueVariables")).and_then(Value::as_list_mut) {
        l.push(var_vue());
    }
    let zone = plain(t, vars_, index_de(t, vars_, plot), &[], "")?;
    regle(f, t, zone, &[("flex-grow", fl(1.0)), ("flex-direction", mot("column")), ("min-width", fl(0.0))])?;
    let sw = copie(t, &c.src.aiguillage, zone, None, false, false)?;
    lier(t, sw, VAR_VUE, true);
    regle(f, t, sw, &[("flex-grow", fl(1.0)), ("flex-direction", mot("column"))])?;
    let droite = match selecteur {
        Some(s) if t.parent_de(s) == Some(vars_) => index_de(t, vars_, s) > index_de(t, vars_, zone),
        _ => false,
    };
    let c0 = plain(t, sw, None, &[], "")?;
    regle(f, t, c0, &[("flex-grow", fl(1.0)), ("flex-direction", mot(if droite { "row" } else { "column" })), ("min-width", fl(0.0))])?;
    if droite {
        let cpz = plain(t, c0, None, &[], "")?;
        regle(f, t, cpz, &[("flex-grow", fl(1.0)), ("flex-direction", mot("column")), ("min-width", fl(0.0))])?;
        t.deplacer(plot, cpz, None)?;
        if let Some(s) = selecteur {
            t.deplacer(s, c0, None)?;
        }
    } else {
        if let Some(s) = selecteur {
            t.deplacer(s, c0, None)?;
        }
        t.deplacer(plot, c0, None)?;
        if let Some(gn) = genres {
            t.deplacer(gn, c0, None)?;
        }
    }
    if let Some(pd) = pieds {
        pieds_en_bas(t, f, pd, c0)?;
    }
    let c1 = plain(t, sw, None, &[], "")?;
    if liste == Liste::Fiche {
        regle(f, t, c1, &[("flex-grow", fl(1.0)), ("flex-direction", mot("column")), ("min-width", fl(0.0))])?;
        return stats_plus::vue(c, t, f, c1, false, pieds);
    }
    regle(
        f,
        t,
        c1,
        &[
            ("flex-grow", fl(1.0)),
            ("flex-direction", mot("row")),
            ("justify-content", mot("space-around")),
            ("align-items", mot("flex-start")),
            ("padding-top", fl(10.0)),
            ("padding-left", fl(8.0)),
            ("padding-right", fl(8.0)),
        ],
    )?;
    let mut erreurs = 0;
    for groupes in COLONNES_LISTE {
        let colonne = plain(t, c1, None, &[], "")?;
        regle(
            f,
            t,
            colonne,
            &[
                ("flex-direction", mot("column")),
                ("flex-grow", fl(1.0)),
                ("flex-shrink", fl(1.0)),
                ("min-width", fl(0.0)),
                ("margin-left", fl(8.0)),
                ("margin-right", fl(8.0)),
            ],
        )?;
        for (n_g, (titre, cles)) in groupes.iter().enumerate() {
            erreurs += groupe_liste(c, t, f, colonne, titre, cles, n_g > 0)?;
        }
    }
    if liste == Liste::Bouton {
        bouton_vue(c, t, f, zone)?;
    }
    Ok(erreurs)
}

fn groupe_liste(c: &Ctx, t: &mut Modele, f: &mut Feuille, colonne: i64, titre: &str, cles: &[&str], decale: bool) -> Result<usize> {
    let mut erreurs = 0;
    let coul_titre = GENRES[if titre != "Possession" { genre(cles[0]) } else { 1 }].1;
    let tt_ = texte_fixe(t, &c.src.nombre, colonne, &titre.to_uppercase(), &["body-sm-strong"])?;
    for cle in cles {
        let coul = GENRES[genre(cle)].1;
        let ligne = plain(t, colonne, None, &[], "")?;
        regle(
            f,
            t,
            ligne,
            &[
                ("flex-direction", mot("row")),
                ("align-items", mot("center")),
                ("height", fl(c.g.ligne)),
                ("flex-shrink", fl(0.0)),
                ("border-bottom-width", fl(1.0)),
                ("border-bottom-color", rgba([1.0, 1.0, 1.0], 0.06)),
            ],
        )?;
        let texte = stat(cle).1.replace("/90", "");
        let lib = texte_fixe(t, &c.src.nombre, ligne, &texte, &["body-sm", "global-text-primary", "content-ellipsis"])?;
        regle(f, t, lib, &[("flex-grow", fl(1.0)), ("flex-shrink", fl(1.0)), ("min-width", fl(0.0))])?;
        stats90::survol_entier(t, lib);
        pastilles(c, t, f, ligne, cle, coul)?;
        let boite_v = plain(t, ligne, None, &[], "")?;
        regle(f, t, boite_v, &[("width", fl(LARGEUR_VALEUR_LISTE)), ("flex-shrink", fl(0.0)), ("align-items", mot("flex-end"))])?;
        let (v, ok) = valeur_stat(c, t, boite_v, cle)?;
        t.set_classes(v, vec!["body-sm-strong".into(), "global-text-primary".into()]);
        if !ok {
            erreurs += 1;
        }
    }
    let mut props = vec![p(pid("margin-bottom"), 3, px(6.0)), p(COULEUR_TEXTE, 4, rgba(coul_titre, 1.0))];
    if decale {
        props.push(p(pid("margin-top"), 3, px(16.0)));
    }
    poser_regle(f, t, tt_, props)?;
    Ok(erreurs)
}

fn bouton_vue(c: &Ctx, t: &mut Modele, f: &mut Feuille, zone: i64) -> Result<()> {
    let bas = plain(t, zone, None, &[], NOM_BOUTON_VUE)?;
    regle(
        f,
        t,
        bas,
        &[
            ("flex-direction", mot("row")),
            ("justify-content", mot("center")),
            ("flex-shrink", fl(0.0)),
            ("margin-top", fl(4.0)),
            ("margin-bottom", fl(4.0)),
        ],
    )?;
    let grp = copie(t, &c.src.groupe, bas, None, false, false)?;
    for k in ["SelectionBinding", "CurrentSelectedIdBinding"] {
        sd_set(t, grp, k, mapv(&[("m_path", Value::from(VAR_VUE))]));
        sd_set(t, grp, &format!("{k}_UxmlAttributeFlags"), Value::Int(1));
    }
    regle(f, t, grp, &[("flex-direction", mot("row")), ("flex-shrink", fl(0.0))])?;
    for icone in &stats90::CHOIX[1..] {
        let b = bouton_vide(c, t, grp)?;
        let ic = plain(t, b, None, &[icone, stats90::CURSEUR], "")?;
        regle(f, t, ic, &[("width", fl(16.0)), ("height", fl(16.0)), ("flex-shrink", fl(0.0))])?;
        regle(
            f,
            t,
            b,
            &[
                ("margin-right", fl(4.0)),
                ("padding-left", fl(12.0)),
                ("padding-right", fl(12.0)),
                ("justify-content", mot("center")),
                ("align-items", mot("center")),
            ],
        )?;
    }
    Ok(())
}

const BOUTON: &str = "uipicker-mb-bouton";
/// FM : « active » quand le bouton est choisi
const INACTIF: &str = "buttons-segmented-button-row-inactive-regular-placement-leading";

fn vars_de(t: &mut Modele, r: i64) -> Option<&mut Vec<Value>> {
    t.sd_mut(r)?.get_mut("ValueVariables")?.as_list_mut()
}

/// boutons de postes et de vue : une bande arrondie, le choisi rempli de l'accent, les autres en gris sans traits
fn moderniser_boutons(t: &mut Modele, f: &mut Feuille) -> Result<()> {
    boutons_modernes(t, f, None, BOUTON, (REPERE, VERSION))
}

/// pareil sous `racine`, avec la classe et le repère de règles de celui qui les pose
fn boutons_modernes(t: &mut Modele, f: &mut Feuille, racine: Option<i64>, classe: &str, (repere, version): (&str, f64)) -> Result<()> {
    let blanc = |a: f64| rgba([1.0; 3], a);
    for (survol, alpha) in [(false, 0.0), (true, 0.12)] {
        let idx = f.ajouter_regle(&[
            p(pid("background-color"), 4, blanc(alpha)),
            (-1, repere.to_string(), vec![(2, fl(version))]),
        ])?;
        let mut parts = vec![(classe, 3), (INACTIF, 3)];
        if survol {
            parts.push(("hover", 4));
        }
        selecteurs_parts(f, idx, &parts, if survol { 31 } else { 21 })?;
    }
    for grp in t.parcours(racine) {
        let sel = t.sd(grp).and_then(|sd| sd.get("SelectionBinding")).and_then(|b| b.get("m_path")).and_then(Value::as_str);
        if !typ(t, grp).ends_with("ButtonGroup")
            || !sel.is_some_and(|s| [VAR_POSTE, VAR_VUE].contains(&s))
            || t.parent_de(grp).is_some_and(|pa| t.nom(pa) == stats90::NOM_CHOIX)
        {
            continue;
        }
        let regle_grp = t.elem(grp).and_then(|e| e.get("m_RuleIndex")).and_then(Value::as_i64).unwrap_or(-1);
        let dir = pid("flex-direction");
        let colonne = usize::try_from(regle_grp).is_ok_and(|i| {
            f.valeurs(i).is_ok_and(|l| l.iter().any(|x| x.0 == dir && x.2.iter().any(|v| v.1.as_str() == Some("column"))))
        });
        let mut css: Css = vec![("background-color", blanc(0.06))];
        css.extend(["padding-top", "padding-bottom", "padding-left", "padding-right"].map(|k| (k, fl(3.0))));
        f.styler(t, grp, &plus(css, rond(10.0)))?;
        let boutons = t.enfants(grp);
        for &b in &boutons {
            let mut css = rond(7.0);
            css.extend(["border-top-width", "border-bottom-width", "border-left-width", "border-right-width"].map(|k| (k, fl(0.0))));
            css.push((if colonne { "margin-bottom" } else { "margin-right" }, fl(if Some(&b) == boutons.last() { 0.0 } else { 2.0 })));
            f.styler(t, b, &css)?;
            ajouter(t, b, &[classe]);
            // gris ; FM le passe en blanc dans le bouton choisi
            for x in t.parcours(Some(b)) {
                let cl = t.classes(x);
                if cl.iter().any(|c| c == "global-text-primary") {
                    let gris = |c: String| if c == "global-text-primary" { "global-text-secondary".into() } else { c };
                    t.set_classes(x, cl.into_iter().map(gris).collect());
                }
            }
        }
    }
    Ok(())
}

/// bouton Pizza / Stats à droite du titre « Infos », comme la fiche normale : le choix est déclaré une seule fois, dans une
/// enveloppe autour de `dedans` (le panneau et Infos)
fn bouton_infos(c: &Ctx, t: &mut Modele, f: &mut Feuille, dedans: i64, entete: i64, classes: &[&str]) -> Result<()> {
    let pa = t.parent_de(dedans).ok_or_else(|| Error("bloc sans parent".into()))?;
    let env = copie(t, &c.src.regleur, pa, index_de(t, pa, dedans), false, false)?;
    sd_set(t, env, "name", Value::from(NOM_VUE_INFOS));
    sd_set(t, env, "ValueVariables", Value::List(vec![var_vue()]));
    sd_set(t, env, "ValueVariables_UxmlAttributeFlags", Value::Int(1));
    sd_set(t, env, "BindFunction", Value::List(vec![]));
    sd_set(t, env, "BindFunction_UxmlAttributeFlags", Value::Int(1));
    if t.sd(env).and_then(|sd| sd.get("ReferenceVariables")).is_some() {
        sd_set(t, env, "ReferenceVariables", Value::List(vec![]));
    }
    t.set_classes(env, classes.iter().map(|c| c.to_string()).collect());
    regle(
        f,
        t,
        env,
        &[
            ("flex-grow", fl(1.0)),
            ("flex-shrink", fl(1.0)),
            ("min-width", fl(0.0)),
            ("min-height", fl(0.0)),
            ("flex-direction", mot("column")),
        ],
    )?;
    t.deplacer(dedans, env, None)?;
    stats90::selecteur(c, t, f, entete, VAR_VUE, &stats90::CHOIX[1..])?;
    if let Some(r) = premier(t, Some(entete), |t, r| t.nom(r) == stats90::NOM_CHOIX) {
        sans_souris(t, r);
        // les 2 icônes restent sur une ligne (Moyen : elles s'empilaient)
        f.styler(t, r, &[("flex-shrink", fl(0.0)), ("align-items", mot("center"))])?;
        for grp in t.enfants(r) {
            f.styler(t, grp, &[("flex-wrap", mot("nowrap")), ("flex-shrink", fl(0.0))])?;
        }
    }
    Ok(())
}

/// défait [`bouton_infos`] (sans enveloppe : le sélecteur est celui de fiche_stats90, laissé)
fn defaire_bouton_infos(t: &mut Modele) -> Result<bool> {
    let envs = nommes(t, NOM_VUE_INFOS);
    if envs.is_empty() {
        return Ok(false);
    }
    for r in nommes(t, stats90::NOM_CHOIX) {
        retirer(t, r);
    }
    stats90::rendre_entete(t);
    for r in nommes(t, stats90::NOM_CACHE_FM).into_iter().chain(envs) {
        stats90::deballer(t, r)?;
    }
    Ok(true)
}

fn construire_fiche(l: &Lecture, t: &mut Modele, f: &mut Feuille, moderne: bool) -> Result<Vec<String>> {
    neutraliser(f);
    retirer_ecran(t, Some(f))?;
    let Some(vue) = cible(t) else {
        return Ok(vec!["vue des attributs (aiguillage polygonselected) introuvable".into()]);
    };
    let (Some(exp), Some(entete)) =
        (premier(t, None, |t, r| typ(t, r).ends_with("ExpandableContentElement")), stats90::entete_infos(t))
    else {
        return Ok(vec!["bloc ou en-tête d'Infos introuvable".into()]);
    };
    if ![vue, entete].iter().all(|r| t.parcours(Some(exp)).contains(r)) {
        return Ok(vec!["bloc commun à Infos et aux attributs introuvable".into()]);
    }
    let forces = forcer_liste(t);
    let src = match sources(l)? {
        Ok(s) => s,
        Err(m) => return Ok(vec![m]),
    };
    let (d, rx, ry, ll, hl) = GEO_FICHE;
    let c = Ctx { g: geo(d, rx, ry, ll, hl), sujet: "person.".into(), src: &src, moderne, nue: false };
    bandes(f, &c.g, c.moderne)?;
    let pieds = premier(t, Some(vue), |t, r| t.nom(r) == PIEDS);
    let racine = plain(t, vue, None, &[sxp(CLASSE, moderne).as_str()], NOM)?;
    attacher(t, racine);
    regle(
        f,
        t,
        racine,
        &[
            ("position", mot("absolute")),
            ("left", fl(0.0)),
            ("top", fl(0.0)),
            ("right", fl(0.0)),
            ("bottom", fl(0.0)),
            ("flex-direction", mot("column")),
        ],
    )?;
    regle_classe(f, CLASSE_CACHE, vec![p(OPACITE, 2, fl(0.0)), p(VISIBILITE, 7, mot("hidden"))])?;
    for r in t.enfants(vue) {
        if r != racine && !a_classe(t, r, CLASSE_CACHE) {
            ajouter(t, r, &[CLASSE_CACHE]);
        }
    }
    attacher(t, vue);
    let pc_ok = pour_contre_a_droite(l, &c, t, f)?;
    let erreurs = pizza_modes(&c, t, f, racine, &MODES_FICHE, pieds, Liste::Fiche)?;
    sans_souris(t, racine);
    sd_set(t, racine, "pickingMode", Value::Int(0));
    sd_set(t, racine, "pickingMode_UxmlAttributeFlags", Value::Int(1));
    stats90::cacher_bouton_fm(f, t, entete)?;
    bouton_infos(&c, t, f, exp, entete, &["flex-grow-class", "align-self-stretch"])?;
    moderniser_boutons(t, f)?;
    let secteurs: usize = POSTES.iter().map(|(_, s)| s.len()).sum();
    let mut msg = vec![format!(
        "pizza Moneyball v{VERSION} posée ({} postes, {secteurs} secteurs) par-dessus les attributs",
        POSTES.len()
    )];
    if let Some((eff, ent)) = pc_ok {
        msg.push(format!(
            "Moyen : efficacité tactique {}, entraînement individuel {} (Grand / Petit : Pour / Contre)",
            if eff { "OK" } else { "INTROUVABLE" },
            if ent { "OK" } else { "INTROUVABLE" }
        ));
        msg.push("Pour / Contre à la place du polygone + Projets".into());
    } else {
        // pas « introuvable » : ce mot bloque l'écriture de la fiche (sans fiche_joueur_plus, plus de pizza du tout)
        msg.push("Pour / Contre : colonne du skin absente (fiche_joueur_plus pas appliquée ?), pizza posée sans".into());
    }
    if erreurs > 0 {
        msg.push(format!("{erreurs} valeur(s) sans chemin remplacé (texte du modèle de FM changé ?)"));
    }
    msg.push(format!("vue liste forcée ({forces} liaison(s) polygonselected -> const.False)"));
    Ok(msg)
}

fn ecrire(o: &mut Ouvert, ecrits: &mut Vec<Ecrit>) {
    o.t.finir();
    if o.f.modifiee {
        ecrits.push((o.i, o.f.path_id, o.f.valeur.clone()));
    }
    ecrits.push((o.i, o.pid, o.t.vers_value()));
}

fn prefixe(nom: &str, msgs: Vec<String>) -> Vec<String> {
    msgs.into_iter().map(|x| format!("{nom} : {x}")).collect()
}

fn a_nom_classe(t: &Modele, nom: &str, classe: &str) -> bool {
    t.parcours(None).into_iter().any(|r| t.nom(r) == nom && a_classe(t, r, classe))
}

type Etape = (Vec<String>, Vec<Ecrit>);

/// Rien n'est revenu depuis notre pose : fiche_joueur_plus refaite après nous (réinstallation) recrée les attributs et le
/// polygone sans nos classes, sous la pizza.
fn fiche_intacte(t: &Modele) -> bool {
    let caches = nommes(t, NOM)
        .into_iter()
        .filter_map(|r| t.parent_de(r))
        .all(|vue| t.enfants(vue).into_iter().all(|k| t.nom(k) == NOM || a_classe(t, k, CLASSE_CACHE)));
    let polygone = nommes(t, "UIPickerLignePolygone")
        .into_iter()
        .flat_map(|r| t.enfants(r))
        .all(|k| !a_classe(t, k, "uipicker-si-polygone") || a_classe(t, k, CLASSE_ECRASE));
    caches && polygone && stats90::choix_en_place(t)
}

fn fiche_appliquer(l: &Lecture, moderne: bool) -> Result<Etape> {
    let Some(mut o) = l.ouvrir(MODELE, false)? else { return Ok((vec![format!("{MODELE} introuvable")], vec![])) };
    if a_nom_classe(&o.t, NOM, &sxp(CLASSE, moderne)) && fiche_intacte(&o.t) {
        return Ok((vec![], vec![]));
    }
    let m = construire_fiche(l, &mut o.t, &mut o.f, moderne)?;
    let mut ecrits = Vec::new();
    if !m.iter().any(|x| x.contains("introuvable")) {
        ecrire(&mut o, &mut ecrits);
    }
    Ok((prefixe(MODELE, m), ecrits))
}

fn fiche_retirer(l: &Lecture) -> Result<Etape> {
    let Some(mut o) = l.ouvrir(MODELE, false)? else { return Ok((vec![], vec![])) };
    if !retirer_ecran(&mut o.t, Some(&mut o.f))? {
        return Ok((vec![], vec![]));
    }
    neutraliser(&mut o.f);
    let mut ecrits = Vec::new();
    ecrire(&mut o, &mut ecrits);
    Ok((vec![format!("{MODELE} : pizza Moneyball retirée")], ecrits))
}

// ---------------------------------------------------------------- mb_bulle
const BULLE: &str = "PlayerAttributesTooltipBlock";
const BULLE_VERSION: i64 = 20; // 20 (2026-12-22) : pizza moderne, liste Stats /90, bouton dans l'en-tête d'Infos
const NOM_BULLE: &str = "UIPickerMoneyballBulle";
const CLASSE_INFOS: &str = "uipicker-mb-infos-aere";
const NOM_TRAIT: &str = "UIPickerMoneyballTraitPiedsBulle";
const NOM_PIEDS: &str = "UIPickerMoneyballPiedsBulle";
const CLASSE_BULLE: &str = "uipicker-essai-moneyball-bulle-v27";
const CLASSE_HAUTE: &str = "uipicker-mb-bulle-haute";
pub const TUILES_BUNDLE: &str = "ui-tileslayouts_assets_all.bundle";
const COMPOSITION: &str = "PlayerReportTooltipGridComposition";
const BLOC_GRILLE: &str = "PlayerAttributesBlock";
const RANGEES_EN_PLUS: i64 = 2;

fn retirer_ecran_bulle(t: &mut Modele) -> Result<bool> {
    let mut fait = defaire_bouton_infos(t)?;
    let a_retirer: Vec<i64> =
        t.parcours(None).into_iter().filter(|&r| [NOM_BULLE, NOM_PIEDS, NOM_TRAIT].contains(&t.nom(r).as_str())).collect();
    for r in a_retirer {
        retirer(t, r);
        fait = true;
    }
    for r in t.parcours(None) {
        let cl = t.classes(r);
        let marques = [CLASSE_MASQUE, CLASSE_HAUTE, CLASSE_INFOS];
        if cl.iter().any(|c| marques.contains(&c.as_str())) {
            t.set_classes(r, cl.into_iter().filter(|c| !marques.contains(&c.as_str())).collect());
            fait = true;
        }
        if let Some(props) = t.elem_mut(r).and_then(|e| e.get_mut("m_Properties")).and_then(Value::as_list_mut) {
            for pr in props.iter_mut() {
                if pr.get("name").and_then(Value::as_str) != Some("value-vars") {
                    continue;
                }
                let Some(v) = pr.get("value").and_then(Value::as_str).map(str::to_string) else { continue };
                if let Some(i) = v.find(",{uipickermbarc}") {
                    if let Some(k) = v[i..].find("{Int|").map(|x| x + i) {
                        if let Some(j) = v[k..].find('}').map(|x| x + k + 1) {
                            pr.set("value", Value::from(format!("{}{}", &v[..i], &v[j..])));
                            fait = true;
                        }
                    }
                }
            }
        }
    }
    Ok(fait)
}

fn masquer(t: &mut Modele, r: i64) {
    ajouter_si_absent(t, r, CLASSE_MASQUE);
}

fn pieds_dans_infos(t: &mut Modele) -> Result<bool> {
    let droite = premier(t, None, |t, r| t.nom(r) == "RightBlock");
    let gk = premier(t, None, |t, r| t.nom(r) == "UIPickerGardienSeulement");
    let (Some(droite), Some(gk)) = (droite, gk) else { return Ok(false) };
    if t.enfants(gk).is_empty() || !t.enfants(droite).contains(&gk) {
        return Ok(false);
    }
    let bloc = t.enfants(gk)[0];
    let carac = t
        .enfants(droite)
        .into_iter()
        .find(|&r| t.parcours(Some(r)).into_iter().any(|k| t.nom(k) == "TraitsIcon"));
    let index = carac.and_then(|c| index_de(t, droite, c));
    let pp = copie_ici(t, bloc, droite, index, true)?;
    sd_set(t, pp, "name", Value::from(NOM_PIEDS));
    let mut cl: Vec<String> = t.classes(pp).into_iter().filter(|c| c != CLASSE_MASQUE).collect();
    cl.push("align-self-stretch".into());
    t.set_classes(pp, cl);
    let div = premier(t, Some(droite), |t, r| t.template_alias(r).contains("divider"));
    if let (Some(_), Some(div)) = (carac, div) {
        let i = index_de(t, droite, pp).map(|i| i + 1);
        let tr = copie_ici(t, div, droite, i, true)?;
        sd_set(t, tr, "name", Value::from(NOM_TRAIT));
    }
    masquer(t, bloc);
    Ok(true)
}

fn vars_racine(t: &Modele) -> Option<i64> {
    premier(t, None, |t, r| {
        typ(t, r).ends_with("BindingVariablesComponent")
            && t.elem(r)
                .and_then(|e| e.get("m_Properties"))
                .and_then(Value::as_list)
                .is_some_and(|l| l.iter().any(|p| p.get("name").and_then(Value::as_str) == Some("value-vars")))
    })
}

/// légende des genres hors de l'aiguillage Pizza / Stats, centrée en bas : elle sert aussi aux pastilles de la liste
fn legende_en_bas(t: &mut Modele, f: &mut Feuille, racine: i64) -> Result<()> {
    let titre = traduit(GENRES[0].0);
    let texte = premier(t, Some(racine), |t, r| t.sd(r).and_then(|sd| sd.get("text")).and_then(Value::as_str) == Some(titre.as_str()));
    let genres = texte.and_then(|r| t.parent_de(r)).and_then(|r| t.parent_de(r)).filter(|&r| t.enfants(r).len() == GENRES.len());
    let (Some(genres), Some(&vars_)) = (genres, t.enfants(racine).first()) else { return Ok(()) };
    t.deplacer(genres, vars_, None)?;
    regle(
        f,
        t,
        genres,
        &[
            ("flex-direction", mot("row")),
            ("justify-content", mot("center")),
            ("align-items", mot("center")),
            ("flex-shrink", fl(0.0)),
            ("margin-top", fl(2.0)),
            ("margin-bottom", fl(4.0)),
        ],
    )?;
    for item in t.enfants(genres) {
        let css = [("flex-direction", mot("row")), ("align-items", mot("center")), ("margin-left", fl(4.0)), ("margin-right", fl(4.0))];
        regle(f, t, item, &css)?;
    }
    Ok(())
}

fn construire_bulle(l: &Lecture, t: &mut Modele, f: &mut Feuille, moderne: bool) -> Result<Vec<String>> {
    neutraliser(f);
    retirer_ecran_bulle(t)?;
    let attrs = premier(t, None, |t, r| {
        t.liaison(r, "Binding").as_deref() == Some("player.IsGoalkeeper") && typ(t, r).ends_with("BindableSwitchElement")
    });
    let rv = vars_racine(t);
    let (Some(attrs), Some(_)) = (attrs, rv) else {
        return Ok(vec!["attributs (player.IsGoalkeeper) ou variables de la racine introuvables".into()]);
    };
    let bloc = premier(t, None, |t, r| t.nom(r) == "UIPickerPolygoneInfobulle").unwrap_or(attrs);
    let contenu = t.parent_de(bloc).ok_or_else(|| Error("bloc sans parent".into()))?;
    let dedans = premier(t, None, |t, r| t.nom(r) == "Content");
    let entete = premier(t, None, |t, r| t.nom(r) == "InfoHeader").and_then(|r| t.enfants(r).first().copied());
    let (Some(dedans), Some(entete)) = (dedans, entete) else {
        return Ok(vec!["#Content ou #InfoHeader introuvable".into()]);
    };
    if ![bloc, entete].iter().all(|r| t.parcours(Some(dedans)).contains(r)) {
        return Ok(vec!["bloc commun à Infos et aux attributs introuvable".into()]);
    }
    let src = match sources(l)? {
        Ok(s) => s,
        Err(m) => return Ok(vec![m]),
    };
    let mut g = geo(210.0, 250.0, 140.0, 150.0, 34.0);
    g.tv = Some(13.0);
    g.tl = Some(11.0);
    g.ligne = 22.0; // Attaque + Gardien = 13 lignes : dans la hauteur de la pizza
    let c = Ctx { g, sujet: "player.".into(), src: &src, moderne, nue: false };
    regle_classe(f, CLASSE_MASQUE, display_none())?;
    masquer(t, bloc);
    for r in t.parcours(None) {
        let sel = t
            .sd(r)
            .and_then(|sd| sd.get("SelectionBinding"))
            .and_then(|b| b.get("m_path"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if typ(t, r).ends_with("SICheckBox") && sel.starts_with("game.gamecurrentmanager") {
            masquer(t, r);
        }
    }
    attacher(t, contenu);
    let haut = t.parent_de(contenu).unwrap_or(contenu);
    for r in t.parcours(Some(haut)) {
        if t.nom(r) == "InfoHeader" {
            attacher(t, r);
        }
    }
    bandes(f, &c.g, c.moderne)?;
    let racine = plain(t, contenu, index_de(t, contenu, bloc), &[sxp(CLASSE_BULLE, moderne).as_str()], NOM_BULLE)?;
    attacher(t, racine);
    regle(f, t, racine, &[("flex-grow", fl(1.0)), ("flex-direction", mot("column"))])?;
    let debut = f.nombre_regles()?;
    let erreurs = pizza_postes(&c, t, f, racine, None, 2, 1.0, false, Liste::Infos)?;
    legende_en_bas(t, f, racine)?;
    if moderne {
        stats90::pizza::une_fois(t, f, debut);
    }
    for r in t.parcours(Some(racine)) {
        if typ(t, r).ends_with("SIButton") {
            sd_set(t, r, "focusable", Value::Int(0));
            sd_set(t, r, "focusable_UxmlAttributeFlags", Value::Int(0));
        }
    }
    sans_souris(t, racine);
    bouton_infos(&c, t, f, dedans, entete, &["height-100-percent", "width-100-percent"])?;
    moderniser_boutons(t, f)?;
    let pieds_ok = pieds_dans_infos(t)?;
    if let Some(droite) = premier(t, None, |t, r| t.nom(r) == "RightBlock") {
        regle_classe(f, CLASSE_INFOS, vec![p(pid("margin-bottom"), 3, px(10.0))])?;
        attacher(t, droite);
        for r in t.enfants(droite) {
            if !t.template_alias(r).contains("divider") {
                ajouter(t, r, &[CLASSE_INFOS]);
            }
        }
    }
    let mut msg = vec![format!(
        "pizza Moneyball v{BULLE_VERSION} ({} postes, sélecteur en haut) à la place des attributs, case du polygone masquée",
        POSTES.len()
    )];
    msg.push(if pieds_ok {
        "pieds dans Infos au-dessus des caractéristiques".into()
    } else {
        "pieds : bloc des gardiens d'infobulle_pieds absent (laissés tels quels)".into()
    });
    if erreurs > 0 {
        msg.push(format!("{erreurs} valeur(s) sans chemin remplacé"));
    }
    Ok(msg)
}

fn bulle_appliquer(l: &Lecture, moderne: bool) -> Result<Etape> {
    let Some(mut o) = l.ouvrir(BULLE, false)? else { return Ok((vec![format!("{BULLE} introuvable")], vec![])) };
    if a_nom_classe(&o.t, NOM_BULLE, &sxp(CLASSE_BULLE, moderne)) {
        return Ok((vec![], vec![]));
    }
    let m = construire_bulle(l, &mut o.t, &mut o.f, moderne)?;
    let mut ecrits = Vec::new();
    if !m.iter().any(|x| x.contains("introuvable")) {
        ecrire(&mut o, &mut ecrits);
    }
    Ok((prefixe(BULLE, m), ecrits))
}

fn bulle_retirer(l: &Lecture) -> Result<Etape> {
    let Some(mut o) = l.ouvrir(BULLE, false)? else { return Ok((vec![], vec![])) };
    if !retirer_ecran_bulle(&mut o.t)? {
        return Ok((vec![], vec![]));
    }
    neutraliser(&mut o.f);
    let mut ecrits = Vec::new();
    ecrire(&mut o, &mut ecrits);
    Ok((vec![format!("{BULLE} : pizza Moneyball de l'infobulle retirée")], ecrits))
}

fn entier(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(0)
}

fn ajouter_entier(v: &mut Value, k: &str, n: i64) {
    let x = entier(v, k);
    v.set(k, Value::Int(x + n));
}

fn composition(a: &Atelier) -> Result<Option<(i64, Value)>> {
    for (pid, nom) in a.noms() {
        if nom == COMPOSITION {
            let tt = a.lire(pid)?;
            if tt.get("m_gridComponents").is_some() {
                return Ok(Some((pid, tt)));
            }
        }
    }
    Ok(None)
}

fn grille_voulue(orig: &Value) -> Option<Value> {
    let mut comps = orig.get("m_gridComponents")?.as_list()?.to_vec();
    let ib = comps.iter().position(|c| c.get("m_elementID").and_then(Value::as_str) == Some(BLOC_GRILLE))?;
    let loc = comps[ib].get("m_location")?;
    let bas = entier(loc, "y") + entier(loc, "height");
    for (i, c) in comps.iter_mut().enumerate() {
        if i == ib {
            continue;
        }
        if let Some(l) = c.get_mut("m_location") {
            if entier(l, "y") >= bas {
                ajouter_entier(l, "y", RANGEES_EN_PLUS);
            }
        }
    }
    let b = &mut comps[ib];
    if let Some(l) = b.get_mut("m_location") {
        ajouter_entier(l, "height", RANGEES_EN_PLUS);
    }
    if let Some(m) = b.get_mut("m_minSize") {
        ajouter_entier(m, "y", RANGEES_EN_PLUS);
    }
    if let Some(gs) = b.get_mut("m_gridElementConfigs").and_then(Value::as_list_mut) {
        for g in gs.iter_mut() {
            if let Some(sz) = g.get_mut("Size") {
                ajouter_entier(sz, "y", RANGEES_EN_PLUS);
            }
        }
    }
    Some(Value::List(comps))
}

/// grille de l'infobulle (`mb_bulle.grille`) : bloc des attributs plus haut, le bas descendu d'autant
pub fn grille(a: &mut Atelier, orig_a: &Atelier, retirer: bool) -> Result<(bool, Vec<String>)> {
    let (Some((pid, mut tt)), Some((_, orig))) = (composition(a)?, composition(orig_a)?) else {
        return Ok((false, vec![format!("{COMPOSITION} : introuvable, bulle pas agrandie")]));
    };
    let comps = if retirer {
        orig.get("m_gridComponents").cloned()
    } else {
        grille_voulue(&orig)
    };
    let Some(comps) = comps else { return Ok((false, vec![format!("{COMPOSITION} : autre forme, laissée")])) };
    if tt.get("m_gridComponents").is_some_and(|c| c.egal_py(&comps)) {
        return Ok((false, vec![]));
    }
    tt.set("m_gridComponents", comps);
    a.poser(pid, tt);
    Ok((
        true,
        vec![format!(
            "{COMPOSITION} : {}",
            if retirer { "d'origine".to_string() } else { format!("attributs +{RANGEES_EN_PLUS} rangées, bas descendu") }
        )],
    ))
}

// ---------------------------------------------------------------- mb_role
const ROLES: [&str; 2] = ["PlayerInstructionRoleDetailsBlock", "PlayerInstructionRoleSimplifiedDetailsBlock"];
const CLASSE_ROLE: &str = "uipicker-essai-moneyball-role-v1";
const PREFIXE_ROLE: &str = "uipicker-essai-moneyball-role-v";

fn role_cibles(t: &Modele) -> Vec<i64> {
    let Some(bloc) = premier(t, None, |t, r| t.nom(r) == "KeyAttributes") else { return vec![] };
    let mut out = vec![bloc];
    if let Some(pa) = t.parent_de(bloc) {
        let freres = t.enfants(pa);
        if let Some(i) = freres.iter().position(|&k| k == bloc) {
            if i > 0 && t.template_alias(freres[i - 1]).contains("divider") {
                out.insert(0, freres[i - 1]);
            }
        }
    }
    out
}

fn nettoyer_prefixe(t: &mut Modele, enlever: &[&str], prefixes: &[&str]) -> bool {
    let mut fait = false;
    for r in t.parcours(None) {
        let cl = t.classes(r);
        let garde: Vec<String> = cl
            .iter()
            .filter(|c| !enlever.contains(&c.as_str()) && !prefixes.iter().any(|p| c.starts_with(p)))
            .cloned()
            .collect();
        if garde != cl {
            t.set_classes(r, garde);
            fait = true;
        }
    }
    fait
}

fn role_appliquer(l: &Lecture) -> Result<Etape> {
    let (mut msgs, mut ecrits) = (Vec::new(), Vec::new());
    for modele in ROLES {
        let Some(mut o) = l.ouvrir(modele, false)? else {
            msgs.push(format!("{modele} introuvable"));
            continue;
        };
        let cibles = role_cibles(&o.t);
        if cibles.is_empty() {
            msgs.push(format!("{modele} : #KeyAttributes introuvable"));
            continue;
        }
        if a_classe(&o.t, *cibles.last().unwrap(), CLASSE_ROLE) {
            continue;
        }
        neutraliser(&mut o.f);
        nettoyer_prefixe(&mut o.t, &[CLASSE_MASQUE], &[PREFIXE_ROLE]);
        regle_classe(&mut o.f, CLASSE_MASQUE, display_none())?;
        for r in cibles {
            attacher(&mut o.t, r);
            ajouter(&mut o.t, r, &[CLASSE_MASQUE, CLASSE_ROLE]);
        }
        ecrire(&mut o, &mut ecrits);
        msgs.push(format!("{modele} : attributs-clés masqués (v1)"));
    }
    Ok((msgs, ecrits))
}

fn role_retirer(l: &Lecture) -> Result<Etape> {
    let (mut msgs, mut ecrits) = (Vec::new(), Vec::new());
    for modele in ROLES {
        let Some(mut o) = l.ouvrir(modele, false)? else { continue };
        if !nettoyer_prefixe(&mut o.t, &[CLASSE_MASQUE], &[PREFIXE_ROLE]) {
            continue;
        }
        neutraliser(&mut o.f);
        ecrire(&mut o, &mut ecrits);
        msgs.push(format!("{modele} : attributs-clés de retour"));
    }
    Ok((msgs, ecrits))
}

// ---------------------------------------------------------------- mb_partout
const PARTOUT_VERSION: f64 = 21.0; // 21 (2026-12-24) : pizza lissée ; 20 (2026-12-22) : pizza moderne ; 16 : PortalAbilityTablesTemplate (mail d'entraînement) dans VIDES ; 15 : vue liste forcée (polygonselected)
const NOM_PARTOUT: &str = "UIPickerMoneyballPartout";
const CLASSE_PARTOUT: &str = "uipicker-essai-moneyball-partout-v27";
const MODELES_PARTOUT: [&str; 6] = [
    "AttributesTableTemplateIndividualTraining",
    "ScoutingReportBlock_Large",
    "ScoutingReportBlock_Small",
    "PlayerRecommendationsMainBlock",
    "RecruitmentPlayerInfoCarouselWidget",
    "AttributesTableSmall",
];
const VIDES: [(&str, &str); 4] = [
    ("PlayerReportDevelopmentProgressReportBlock", "AttributePanel"),
    ("PlayerReportAttributesProgressReportBlock", "attribute_panel"),
    ("AbilityTablesTemplate", "data_available"),
    ("PortalAbilityTablesTemplate", "data_available"),
];
const TEXTE_VIDE: &str = "Mode Moneyball : pas d'attributs. Les stats /90 du joueur sont sur sa fiche.";
const POLYGONES: [&str; 11] = [
    "PlayerRecommendationsMainBlock",
    "PlayerAttributesCompactBlock",
    "PlayerAttributesSpiderChart",
    "PlayerInstructionSelectedPlayerBlock_4x6",
    "CoachReportBlock_8x10",
    "CoachReportBlock_12x7",
    "CoachReportBlock_16x7",
    "CoachReportBlock_20x9",
    "CoachReportMessageBlock_12x8",
    "PlayerSuitabilityBlock_4x4",
    "PlayerSuitabilityBlock_8x4",
];
const CLASSE_POLY: &str = "uipicker-mb-sans-polygone-v14";
const PREFIXE_POLY: &str = "uipicker-mb-sans-polygone-v";
const MODES_PARTOUT: [(f64, bool); 3] = [(0.78, false), (0.9, false), (1.0, false)];
const PETITS: [&str; 2] = ["Small", "Carousel"];
const GRANDS: [&str; 1] = ["PlayerRecommendationsMainBlock"];
const MODES_GRANDS: [(f64, bool); 3] = [(0.6, true), (0.82, true), (0.94, true)];
const SANS_TRAITS: [&str; 1] = ["AttributesTableTemplateIndividualTraining"];
const MODES_INDIV: [(f64, bool); 3] = [(0.88, false), (1.05, false), (1.3, false)];
const JOUEUR: i64 = 1145176065;

fn tous_partout() -> Vec<&'static str> {
    let mut v: Vec<&str> = MODELES_PARTOUT.to_vec();
    v.extend(VIDES.iter().map(|x| x.0));
    v.extend(POLYGONES.iter().filter(|p| !MODELES_PARTOUT.contains(p)));
    v
}

fn geo_partout(nom: &str) -> Geo {
    if SANS_TRAITS.contains(&nom) {
        geo(300.0, 375.0, 190.0, 150.0, 36.0)
    } else if GRANDS.contains(&nom) {
        geo(250.0, 270.0, 156.0, 140.0, 36.0)
    } else if PETITS.iter().any(|p| nom.contains(p)) {
        geo(150.0, 200.0, 100.0, 120.0, 32.0)
    } else {
        geo(200.0, 250.0, 125.0, 140.0, 34.0)
    }
}

fn liaison_min(t: &Modele, r: i64) -> String {
    t.liaison(r, "Binding").unwrap_or_default().to_lowercase()
}

fn est_liste(t: &Modele, r: i64) -> bool {
    let ty = typ(t, r);
    if !(ty.ends_with("StreamedObjectList") || ty.ends_with("StreamedTable")) {
        return false;
    }
    let b = liaison_min(t, r);
    ["technical", "mental", "physical", "setpieces", "goalkeeping", "technicalgoalkeeping"]
        .iter()
        .any(|w| b.ends_with(&format!(".attributes{w}")))
}

fn aiguillages(t: &Modele) -> Vec<i64> {
    let mut out: Vec<i64> = Vec::new();
    for r in t.parcours(None) {
        if !(typ(t, r).ends_with("BindableSwitchElement") && liaison_min(t, r).ends_with("isgoalkeeper")) {
            continue;
        }
        if out.iter().any(|&a| a == r || t.parcours(Some(a)).contains(&r)) {
            continue;
        }
        if t.parcours(Some(r)).into_iter().any(|k| est_liste(t, k)) {
            out.push(r);
        }
    }
    out
}

fn ancetres(t: &Modele, mut r: i64) -> Vec<i64> {
    let mut out = vec![r];
    while let Some(pa) = t.parent_de(r) {
        r = pa;
        out.push(r);
    }
    out
}

fn sujet(t: &Modele, sw: i64) -> String {
    let b = t.liaison(sw, "Binding").unwrap_or_default();
    let s = if b.len() >= "IsGoalkeeper".len() { b[..b.len() - "IsGoalkeeper".len()].to_string() } else { String::new() };
    let mut params: Vec<(String, Option<i64>)> = Vec::new();
    for r in t.parcours(None) {
        if let Some(l) = t.sd(r).and_then(|sd| sd.get("Parameters")).and_then(Value::as_list) {
            for pr in l {
                let nom = pr.get("name").and_then(Value::as_str).unwrap_or("").to_string();
                let id = pr.get("type").and_then(|ty| ty.get("id")).and_then(Value::as_i64);
                params.push((nom, id));
            }
        }
    }
    let nom = s.trim_end_matches('.').to_lowercase();
    let type_nom = params.iter().rev().find(|(n, _)| n.to_lowercase() == nom).map(|(_, id)| *id);
    if let Some(id) = type_nom {
        if id != Some(JOUEUR) {
            if let Some((autre, _)) = params.iter().find(|(_, id)| *id == Some(JOUEUR)) {
                return format!("{autre}.");
            }
        }
    }
    s
}

/// [(parent, index, sujet, portée)]
fn blocs(t: &Modele) -> Vec<(i64, usize, String, i64)> {
    let sws = aiguillages(t);
    if !sws.is_empty() {
        return sws
            .into_iter()
            .filter_map(|sw| {
                let pa = t.parent_de(sw)?;
                Some((pa, index_de(t, pa, sw)?, sujet(t, sw), sw))
            })
            .collect();
    }
    let listes: Vec<i64> = t.parcours(None).into_iter().filter(|&r| est_liste(t, r)).collect();
    if listes.is_empty() {
        return vec![];
    }
    let mut communs: HashSet<i64> = ancetres(t, listes[0]).into_iter().collect();
    for &r in &listes[1..] {
        let a: HashSet<i64> = ancetres(t, r).into_iter().collect();
        communs = communs.intersection(&a).copied().collect();
    }
    let Some(lca) = ancetres(t, listes[0]).into_iter().find(|a| communs.contains(a)) else { return vec![] };
    let gk = premier(t, Some(lca), |t, r| liaison_min(t, r).ends_with("isgoalkeeper"));
    vec![(lca, 0, gk.map_or_else(|| "player.".to_string(), |g| sujet(t, g)), lca)]
}

fn garder(s: &str) -> bool {
    let l = s.to_lowercase();
    l.contains("foot") || l.contains("trait")
}

fn a_masquer_partout(t: &Modele, sw: i64) -> Vec<i64> {
    let mut out: Vec<i64> = Vec::new();
    for r in t.parcours(Some(sw)) {
        let ty = typ(t, r);
        let b = liaison_min(t, r);
        let n = t.nom(r);
        if est_liste(t, r) {
            let Some(pa) = t.parent_de(r) else { continue };
            let freres = t.enfants(pa);
            if freres.iter().all(|&k| typ(t, k).ends_with("SIText") || t.template_alias(k).contains("divider") || k == r) {
                out.extend(freres);
            } else {
                out.push(r);
            }
        } else if (ty.ends_with("SIVisible") && (b.ends_with("outfieldrating") || b.ends_with("goalkeepingrating"))) || n == "GK_Rating" {
            out.extend(t.enfants(r));
        } else if t.template_alias(r).contains("divider")
            && t.parent_de(r).is_some_and(|pa| t.enfants(pa).into_iter().any(|k| t.nom(k) == "FootednessExpect"))
        {
            out.push(r);
        } else if n == "AttributesKey" || ty.ends_with("FMSpiderChart") {
            out.push(r);
        }
    }
    let mut vus = HashSet::new();
    out.retain(|r| vus.insert(*r));
    out.into_iter()
        .filter(|&r| !t.parcours(Some(r)).into_iter().any(|k| garder(&t.nom(k)) || garder(t.template_alias(k))))
        .collect()
}

fn nettoyer_partout(t: &mut Modele) -> bool {
    let mut fait = false;
    for r in nommes(t, NOM_PARTOUT) {
        if existe(t, r) {
            retirer(t, r);
            fait = true;
        }
    }
    let rendu = rendre_choix(t) > 0; // v15 : choix liste / polygone de FM rendu
    nettoyer_prefixe(t, &[CLASSE_MASQUE], &[PREFIXE_POLY]) || fait || rendu
}

fn sans_traits(t: &mut Modele, f: &mut Feuille) -> Result<Option<i64>> {
    let transparent = mapv(&[("r", fl(0.0)), ("g", fl(0.0)), ("b", fl(0.0)), ("a", fl(0.0))]);
    let mut cadre = vec![p(pid("background-color"), 4, transparent)];
    for k in [
        "padding-left", "padding-right", "padding-top", "padding-bottom", "border-top-width", "border-bottom-width",
        "border-left-width", "border-right-width",
    ] {
        cadre.push(p(pid(k), 3, px(0.0)));
    }
    for (nom_id, mut props) in [("traits-divider", display_none()), ("PlayerTraitsFrame", display_none()), ("FootednessAndTraitsFrame", cadre)] {
        props.push((-1, REPERE.to_string(), vec![(2, fl(PARTOUT_VERSION))]));
        let idx = f.ajouter_regle(&props)?;
        selecteurs(f, idx, nom_id, 6, 100)?;
    }
    let slot = premier(t, None, |t, r| t.nom(r) == "FootednessSlot");
    if let Some(s) = slot {
        attacher(t, s);
    }
    Ok(slot)
}

fn vider(c: &Ctx, t: &mut Modele, f: &mut Feuille, panneau_nom: &str) -> Result<Vec<String>> {
    let Some(panneau) = premier(t, None, |t, r| t.nom(r) == panneau_nom) else {
        return Ok(vec![format!("aucun panneau #{panneau_nom} trouvé")]);
    };
    regle_classe(f, CLASSE_MASQUE, display_none())?;
    for k in t.enfants(panneau) {
        if typ(t, k).ends_with("Component") {
            continue;
        }
        attacher(t, k);
        ajouter(t, k, &[CLASSE_MASQUE]);
    }
    let boite = plain(t, panneau, None, &[sxp(CLASSE_PARTOUT, c.moderne).as_str()], NOM_PARTOUT)?;
    regle(
        f,
        t,
        boite,
        &[
            ("flex-grow", fl(1.0)),
            ("justify-content", mot("center")),
            ("align-items", mot("center")),
            ("min-height", fl(200.0)),
            ("padding-left", fl(24.0)),
            ("padding-right", fl(24.0)),
        ],
    )?;
    let tx = texte_fixe(t, &c.src.nombre, boite, TEXTE_VIDE, &["global-text-secondary"])?;
    regle(f, t, tx, &[("font-size", fl(18.0))])?;
    Ok(vec![format!("attributs de la progression masqués, texte au milieu (#{panneau_nom})")])
}

fn construire_partout(src: &Sources, t: &mut Modele, f: &mut Feuille, nom: &str, moderne: bool) -> Result<Vec<String>> {
    neutraliser(f);
    nettoyer_partout(t);
    let bl = blocs(t);
    if bl.is_empty() {
        return Ok(vec!["aucun bloc d'attributs trouvé".into()]);
    }
    let g = geo_partout(nom);
    regle_classe(f, CLASSE_MASQUE, display_none())?;
    bandes(f, &g, moderne)?;
    let (mut msgs, mut erreurs, mut masques) = (Vec::new(), 0usize, 0usize);
    let slot = if SANS_TRAITS.contains(&nom) { sans_traits(t, f)? } else { None };
    for (parent, index, suj, portee) in bl {
        let c = Ctx { g, sujet: suj, src, moderne, nue: false };
        for r in a_masquer_partout(t, portee) {
            attacher(t, r);
            ajouter(t, r, &[CLASSE_MASQUE]);
            masques += 1;
        }
        attacher(t, parent);
        let racine = plain(t, parent, Some(index), &[sxp(CLASSE_PARTOUT, moderne).as_str()], NOM_PARTOUT)?;
        attacher(t, racine);
        regle(f, t, racine, &[("flex-direction", mot("column")), ("flex-shrink", fl(0.0)), ("align-items", mot("center"))])?;
        if GRANDS.contains(&nom) {
            regle(f, t, racine, &[("flex-direction", mot("column")), ("flex-shrink", fl(0.0)), ("align-items", mot("stretch"))])?;
        }
        if slot.is_some() {
            regle(f, t, racine, &[("flex-direction", mot("column")), ("flex-grow", fl(1.0)), ("align-items", mot("stretch"))])?;
        }
        let modes: &[(f64, bool)] = if slot.is_some() {
            &MODES_INDIV
        } else if GRANDS.contains(&nom) {
            &MODES_GRANDS
        } else {
            &MODES_PARTOUT
        };
        let liste = if PETITS.iter().any(|p| nom.contains(p)) { Liste::Non } else { Liste::Bouton };
        erreurs += pizza_modes(&c, t, f, racine, modes, slot, liste)?;
        sans_souris(t, racine);
        msgs.push(format!("pizza v{PARTOUT_VERSION} sur « {} »", c.sujet));
    }
    if let Some(s) = slot {
        for k in t.enfants(s) {
            attacher(t, k);
            ajouter(t, k, &[CLASSE_MASQUE]);
            masques += 1;
        }
        msgs.push("caractéristiques masquées, pieds sans cadre par-dessus la pizza".into());
    }
    moderniser_boutons(t, f)?;
    let mut out = vec![format!("{} ; {masques} éléments d'attributs masqués", msgs.join(", "))];
    if erreurs > 0 {
        out.push(format!("{erreurs} valeur(s) sans chemin remplacé"));
    }
    Ok(out)
}

fn partout_appliquer(l: &Lecture, moderne: bool) -> Result<Etape> {
    let src = match sources(l)? {
        Ok(s) => s,
        Err(m) => return Ok((vec![m], vec![])),
    };
    let (mut msgs, mut ecrits) = (Vec::new(), Vec::new());
    for nom in tous_partout() {
        let Some(mut o) = l.ouvrir(nom, false)? else {
            msgs.push(format!("{nom} introuvable"));
            continue;
        };
        let araignees: Vec<i64> = if POLYGONES.contains(&nom) {
            o.t.parcours(None).into_iter().filter(|&r| typ(&o.t, r).ends_with("FMSpiderChart")).collect()
        } else {
            vec![]
        };
        let vide = VIDES.iter().find(|v| v.0 == nom).map(|v| v.1);
        let fait_attr = (!MODELES_PARTOUT.contains(&nom) && vide.is_none()) || a_nom_classe(&o.t, NOM_PARTOUT, &sxp(CLASSE_PARTOUT, moderne));
        let a_forcer = o
            .t
            .parcours(None)
            .into_iter()
            .any(|r| o.t.liaison(r, "Binding").unwrap_or_default().to_lowercase() == "polygonselected");
        if fait_attr && !a_forcer && araignees.iter().all(|&r| a_classe(&o.t, r, CLASSE_POLY)) {
            continue;
        }
        neutraliser(&mut o.f);
        nettoyer_partout(&mut o.t);
        let mut res = if MODELES_PARTOUT.contains(&nom) {
            construire_partout(&src, &mut o.t, &mut o.f, nom, moderne)?
        } else if let Some(pn) = vide {
            let c = Ctx { g: geo(320.0, 320.0, 250.0, 160.0, 44.0), sujet: "person.".into(), src: &src, moderne, nue: false };
            vider(&c, &mut o.t, &mut o.f, pn)?
        } else {
            vec![]
        };
        if res.iter().any(|x| x.starts_with("aucun")) {
            msgs.extend(prefixe(nom, res));
            continue;
        }
        if !araignees.is_empty() {
            regle_classe(&mut o.f, CLASSE_MASQUE, display_none())?;
            for &r in &araignees {
                attacher(&mut o.t, r);
                ajouter(&mut o.t, r, &[CLASSE_MASQUE, CLASSE_POLY]);
            }
            res.push(format!("{} polygone(s) masqué(s)", araignees.len()));
        }
        // v15 (le joueur : « certains ont toujours le polygone ») : vue liste forcée quel que soit leur choix dans FM
        let forces = forcer_liste(&mut o.t);
        if forces > 0 {
            res.push(format!("vue liste forcée ({forces} liaison(s) polygonselected)"));
        }
        msgs.extend(prefixe(nom, res));
        ecrire(&mut o, &mut ecrits);
    }
    Ok((msgs, ecrits))
}

fn partout_retirer(l: &Lecture) -> Result<Etape> {
    let (mut msgs, mut ecrits) = (Vec::new(), Vec::new());
    for nom in tous_partout() {
        let Some(mut o) = l.ouvrir(nom, false)? else { continue };
        if !nettoyer_partout(&mut o.t) {
            continue;
        }
        neutraliser(&mut o.f);
        ecrire(&mut o, &mut ecrits);
        msgs.push(format!("{nom} : attributs de retour"));
    }
    Ok((msgs, ecrits))
}

// ---------------------------------------------------------------- mb_comparaison
const NOM_COMP: &str = "UIPickerMoneyballComparaison";
const NOM_ENVELOPPE: &str = "UIPickerMoneyballComparaisonVue";
const CLASSE_COMP: &str = "uipicker-essai-moneyball-comparaison-v20";
const ONGLET: &str = "OnThePitchComparisonAttributesTab";
const ENSEMBLE: &str = "PlayerAttributesComparison";
const JOUEURS: [&str; 2] = ["selectedleftplayer.", "selectedrightplayer."];
const MODES_COMP: [(f64, bool); 3] = [(0.66, false), (1.18, false), (1.48, false)];
const CLASSE_GRANDIT: &str = "uipicker-mb-grandit";
const CLASSE_FIXE: &str = "uipicker-mb-fixe";

fn masquer_comp(t: &mut Modele, r: i64) {
    attacher(t, r);
    ajouter_si_absent(t, r, CLASSE_MASQUE);
}

fn nettoyer_comp(t: &mut Modele) -> Result<bool> {
    let mut fait = false;
    for env in nommes(t, NOM_ENVELOPPE) {
        let Some(pa) = t.parent_de(env) else { continue };
        let mut i = index_de(t, pa, env).unwrap_or(0);
        for k in t.enfants(env) {
            t.deplacer(k, pa, Some(i))?;
            i += 1;
        }
        retirer(t, env);
        fait = true;
    }
    for r in t.parcours(None).into_iter().filter(|&r| [NOM_COMP, NOM_BOUTON_VUE].contains(&t.nom(r).as_str())).collect::<Vec<_>>() {
        if existe(t, r) {
            retirer(t, r);
            fait = true;
        }
    }
    Ok(nettoyer_prefixe(t, &[CLASSE_MASQUE, CLASSE_FIXE, CLASSE_GRANDIT], &[PREFIXE_POLY]) || fait)
}

fn onglet(t: &mut Modele, moderne: bool) -> Result<Vec<String>> {
    let mut n = 0;
    let svs: Vec<i64> =
        t.parcours(None).into_iter().filter(|&r| typ(t, r).ends_with("SIVisible") && t.nom(r).starts_with("is-")).collect();
    for sv in svs {
        for k in t.enfants(sv) {
            if t.nom(k) == "breakpoint-visible" {
                for kk in t.enfants(k) {
                    if t.nom(kk) != "generic-container" {
                        masquer_comp(t, kk);
                        n += 1;
                    }
                }
            } else {
                masquer_comp(t, k);
                n += 1;
            }
        }
    }
    let Some(gauche) = premier(t, None, |t, r| t.nom(r) == "is-left-player-goalkeeper") else {
        return Ok(vec!["#is-left-player-goalkeeper introuvable".into()]);
    };
    let pa = t.parent_de(gauche).ok_or_else(|| Error("sans parent".into()))?;
    plain(t, pa, None, &[sxp(CLASSE_COMP, moderne).as_str()], NOM_COMP)?;
    Ok(vec![format!("onglet Attributs : {n} blocs d'attributs masqués (pied / taille gardés)")])
}

fn bouton_sur_le_cote(src: &Sources, t: &mut Modele, f: &mut Feuille, fr: i64, rangee: i64) -> Result<()> {
    let gauche = t.enfants(fr).into_iter().find(|&k| t.nom(k) == "Left").ok_or_else(|| Error("#Left introuvable".into()))?;
    let droite = t.enfants(fr).into_iter().find(|&k| t.nom(k) == "Right").ok_or_else(|| Error("#Right introuvable".into()))?;
    let env = copie(t, &src.regleur, fr, index_de(t, fr, gauche), false, false)?;
    sd_set(t, env, "name", Value::from(NOM_ENVELOPPE));
    sd_set(t, env, "ValueVariables", Value::List(vec![var_vue()]));
    sd_set(t, env, "ValueVariables_UxmlAttributeFlags", Value::Int(1));
    sd_set(t, env, "BindFunction", Value::List(vec![]));
    sd_set(t, env, "BindFunction_UxmlAttributeFlags", Value::Int(1));
    t.set_classes(env, vec![sx(CLASSE_COMP)]);
    regle(f, t, env, &[("flex-direction", mot("row")), ("flex-grow", fl(1.0)), ("flex-shrink", fl(1.0)), ("min-width", fl(0.0))])?;
    for k in [gauche, rangee, droite] {
        t.deplacer(k, env, None)?;
    }
    for r in t.parcours(Some(rangee)) {
        if let Some(l) = t.sd_mut(r).and_then(|sd| sd.get_mut("ValueVariables")).and_then(Value::as_list_mut) {
            if !l.is_empty() && l.iter().any(|v| v.get("m_name").and_then(Value::as_str) == Some(VAR_VUE)) {
                l.retain(|v| v.get("m_name").and_then(Value::as_str) != Some(VAR_VUE));
            }
        }
    }
    for (cote, col) in [gauche, droite].into_iter().zip(t.enfants(rangee)) {
        let Some(&sw) = t.enfants(col).first() else { continue };
        let Some(&grand) = t.enfants(sw).first() else { continue };
        let Some(bas) = premier(t, Some(grand), |t, r| t.nom(r) == NOM_BOUTON_VUE) else { continue };
        t.deplacer(bas, cote, None)?;
        attacher(t, bas);
        regle(
            f,
            t,
            bas,
            &[
                ("flex-direction", mot("row")),
                ("flex-shrink", fl(0.0)),
                ("margin-top", fl(14.0)),
                ("justify-content", mot(if cote == gauche { "flex-start" } else { "flex-end" })),
            ],
        )?;
        // l'un sous l'autre : côte à côte, #Left / #Right volaient la largeur des listes
        if let Some(&grp) = t.enfants(bas).first() {
            f.styler(t, grp, &[("flex-direction", mot("column"))])?;
            for b in t.enfants(grp) {
                f.styler(t, b, &[("margin-right", fl(0.0)), ("margin-bottom", fl(4.0))])?;
            }
        }
    }
    Ok(())
}

/// Grand : la part fixe d'une ligne de la liste (pastilles, valeur, marges) x 3 colonnes est plus large qu'une moitié ;
/// marges et valeur réduites, chaque moitié coupe ce qui dépasse
fn compacter(t: &mut Modele, f: &mut Feuille, rangee: i64) -> Result<()> {
    for col in t.enfants(rangee) {
        f.styler(t, col, &[("min-width", fl(0.0)), ("overflow", mot("hidden"))])?;
    }
    for sw in t.parcours(Some(rangee)) {
        if t.liaison(sw, "Binding").as_deref() != Some(VAR_VUE) {
            continue;
        }
        let Some(&c1) = t.enfants(sw).get(1) else { continue };
        let css = [("padding-left", fl(2.0)), ("padding-right", fl(2.0)), ("min-width", fl(0.0)), ("overflow", mot("hidden"))];
        f.styler(t, c1, &css)?;
        for colonne in t.enfants(c1) {
            f.styler(t, colonne, &[("margin-left", fl(4.0)), ("margin-right", fl(4.0))])?;
            for ligne in t.enfants(colonne) {
                if let [_, pastilles, valeur] = t.enfants(ligne)[..] {
                    f.styler(t, pastilles, &[("margin-left", fl(3.0)), ("margin-right", fl(3.0))])?;
                    f.styler(t, valeur, &[("width", fl(40.0))])?;
                }
            }
        }
    }
    Ok(())
}

fn ensemble(src: &Sources, t: &mut Modele, f: &mut Feuille, moderne: bool) -> Result<Vec<String>> {
    let Some(cadre) = premier(t, None, |t, r| t.nom(r) == "Attributes-frame") else {
        return Ok(vec!["#Attributes-frame introuvable".into()]);
    };
    if let Some(poly) = premier(t, None, |t, r| typ(t, r).ends_with("FMSpiderChart")) {
        if let Some(case) = t.enfants(cadre).into_iter().find(|&k| t.parcours(Some(k)).contains(&poly)) {
            masquer_comp(t, case);
        }
    }
    let g = geo(260.0, 300.0, 180.0, 150.0, 38.0);
    bandes(f, &g, moderne)?;
    attacher(t, cadre);
    regle_classe(f, CLASSE_FIXE, vec![p(pid("flex-shrink"), 2, fl(0.0))])?;
    let fr = t.enfants(cadre).into_iter().find(|&k| t.nom(k) == "Frame");
    if let Some(fr) = fr {
        for r in t.parcours(Some(fr)) {
            ajouter(t, r, &[CLASSE_FIXE]);
        }
    }
    let droite = fr.and_then(|fr| t.enfants(fr).into_iter().find(|&k| t.nom(k) == "Right"));
    let rangee = match (fr, droite) {
        (Some(fr), Some(dr)) => {
            regle_classe(f, CLASSE_GRANDIT, vec![p(pid("flex-grow"), 2, fl(1.0))])?;
            ajouter(t, fr, &[CLASSE_GRANDIT]);
            let rangee = plain(t, fr, index_de(t, fr, dr), &[sxp(CLASSE_COMP, moderne).as_str()], NOM_COMP)?;
            attacher(t, fr);
            regle(
                f,
                t,
                rangee,
                &[
                    ("flex-direction", mot("row")),
                    ("justify-content", mot("space-around")),
                    ("flex-grow", fl(1.0)),
                    ("flex-shrink", fl(1.0)),
                    ("min-width", fl(0.0)),
                ],
            )?;
            rangee
        }
        _ => {
            let rangee = plain(t, cadre, None, &[sxp(CLASSE_COMP, moderne).as_str()], NOM_COMP)?;
            regle(
                f,
                t,
                rangee,
                &[
                    ("flex-direction", mot("row")),
                    ("justify-content", mot("space-around")),
                    ("margin-top", fl(12.0)),
                    ("flex-shrink", fl(0.0)),
                ],
            )?;
            rangee
        }
    };
    attacher(t, rangee);
    let mut erreurs = 0;
    for sujet in JOUEURS {
        let c = Ctx { g, sujet: sujet.into(), src, moderne, nue: false };
        let col = plain(t, rangee, None, &["flex-basis-0"], "")?;
        regle(
            f,
            t,
            col,
            &[
                ("flex-grow", fl(1.0)),
                ("flex-direction", mot("column")),
                ("align-items", mot("center")),
                ("justify-content", mot("center")),
            ],
        )?;
        erreurs += pizza_modes(&c, t, f, col, &MODES_COMP, None, Liste::Bouton)?;
    }
    sans_souris(t, rangee);
    compacter(t, f, rangee)?;
    if let (Some(fr), Some(_)) = (fr, droite) {
        bouton_sur_le_cote(src, t, f, fr, rangee)?;
    }
    moderniser_boutons(t, f)?;
    let mut msg = vec!["Vue d'ensemble : polygone masqué, 2 pizzas (joueur de gauche / de droite) avec leur sélecteur".to_string()];
    if erreurs > 0 {
        msg.push(format!("{erreurs} valeur(s) sans chemin remplacé"));
    }
    Ok(msg)
}

fn comparaison_appliquer(l: &Lecture, moderne: bool) -> Result<Etape> {
    let src = match sources(l)? {
        Ok(s) => s,
        Err(m) => return Ok((vec![m], vec![])),
    };
    let (mut msgs, mut ecrits) = (Vec::new(), Vec::new());
    for nom in [ONGLET, ENSEMBLE] {
        let Some(mut o) = l.ouvrir(nom, false)? else {
            msgs.push(format!("{nom} introuvable"));
            continue;
        };
        if a_nom_classe(&o.t, NOM_COMP, &sxp(CLASSE_COMP, moderne)) {
            continue;
        }
        neutraliser(&mut o.f);
        nettoyer_comp(&mut o.t)?;
        regle_classe(&mut o.f, CLASSE_MASQUE, display_none())?;
        let res = if nom == ONGLET { onglet(&mut o.t, moderne)? } else { ensemble(&src, &mut o.t, &mut o.f, moderne)? };
        let introuvable = res.iter().any(|x| x.contains("introuvable"));
        msgs.extend(prefixe(nom, res));
        if introuvable {
            continue;
        }
        ecrire(&mut o, &mut ecrits);
    }
    Ok((msgs, ecrits))
}

fn comparaison_retirer(l: &Lecture) -> Result<Etape> {
    let (mut msgs, mut ecrits) = (Vec::new(), Vec::new());
    for nom in [ONGLET, ENSEMBLE] {
        let Some(mut o) = l.ouvrir(nom, false)? else { continue };
        if !nettoyer_comp(&mut o.t)? {
            continue;
        }
        neutraliser(&mut o.f);
        ecrire(&mut o, &mut ecrits);
        msgs.push(format!("{nom} : attributs / polygone de retour"));
    }
    Ok((msgs, ecrits))
}

// ---------------------------------------------------------------- mb_bandeau
const BANDEAU: &str = "PlayerRecommendationsMainBlock";
const ACTIONS: &str = "ScoutingCentreActionsButtons";
const BANDEAU_VERSION: i64 = 5;
const CLASSE_RETRECI: &str = "uipicker-essai-bandeau-v5-retreci";
const CLASSE_BD: &str = "uipicker-essai-bandeau-v5";
const CLASSE_GAUCHE: &str = "uipicker-essai-bandeau-v5-gauche";
const GROW_GAUCHE: (f64, f64) = (2.0, 1.0);
const CLASSE_BANDEAU: &str = "uipicker-essai-bandeau-v5-ligne";
const PREFIXE_BD: &str = "uipicker-essai-bandeau-v";

fn bd_cibles(t: &Modele) -> Vec<i64> {
    let mut out = Vec::new();
    for r in t.parcours(None) {
        if t.template_alias(r) == ACTIONS {
            out.push(r);
            if let Some(pa) = t.parent_de(r) {
                out.push(pa);
            }
        }
    }
    out
}

fn bandeaux(t: &Modele) -> Vec<i64> {
    t.parcours(None)
        .into_iter()
        .filter(|&r| t.template_alias(r) == ACTIONS)
        .filter_map(|r| t.parent_de(r).and_then(|pa| t.parent_de(pa)))
        .collect()
}

fn gauches(t: &Modele) -> Vec<i64> {
    let mut out = Vec::new();
    for b in bandeaux(t) {
        let Some(haut) = t.parent_de(b) else { continue };
        let kids = t.enfants(haut);
        let Some(i) = kids.iter().position(|&k| k == b) else { continue };
        let rangee = kids[i + 1..].iter().copied().find(|&k| a_classe(t, k, "row-direction-normal"));
        if let Some(rg) = rangee {
            if let Some(&premier_enfant) = t.enfants(rg).first() {
                out.push(premier_enfant);
            }
        }
    }
    out
}

fn a_la_regle(f: &Feuille) -> bool {
    let mut vus: HashSet<String> = HashSet::new();
    for rg in f.valeur.get("m_Rules").and_then(Value::as_list).unwrap_or(&[]) {
        for cs in rg.get("m_ComplexSelectors").and_then(Value::as_list).unwrap_or(&[]) {
            for s in cs.get("m_Selectors").and_then(Value::as_list).unwrap_or(&[]) {
                for pt in s.get("m_Parts").and_then(Value::as_list).unwrap_or(&[]) {
                    if let Some(v) = pt.get("m_Value").and_then(Value::as_str) {
                        vus.insert(v.to_string());
                    }
                }
            }
        }
    }
    vus.contains(CLASSE_BD) && vus.contains(CLASSE_BANDEAU)
}

fn nettoyer_bandeau(t: &mut Modele, mut f: Option<&mut Feuille>) -> Result<bool> {
    let mut fait = false;
    for r in t.parcours(None) {
        let cl = t.classes(r);
        if let Some(f) = f.as_deref_mut() {
            if cl.iter().any(|c| c.starts_with(PREFIXE_BD) && c.ends_with("-gauche")) {
                f.styler(t, r, &[("flex-grow", fl(GROW_GAUCHE.0))])?;
            }
            if cl.iter().any(|c| c.starts_with(PREFIXE_BD) && c.ends_with("-retreci")) {
                f.styler(t, r, &[("flex-shrink", fl(0.0))])?;
            }
        }
        let garde: Vec<String> = cl.iter().filter(|c| !c.starts_with(PREFIXE_BD)).cloned().collect();
        if garde != cl {
            t.set_classes(r, garde);
            fait = true;
        }
    }
    Ok(fait)
}

fn bandeau_appliquer(l: &Lecture) -> Result<Etape> {
    let Some(mut o) = l.ouvrir(BANDEAU, false)? else { return Ok((vec![format!("{BANDEAU} introuvable")], vec![])) };
    let cs = bd_cibles(&o.t);
    if cs.is_empty() {
        return Ok((vec![format!("{BANDEAU} : #{ACTIONS} introuvable")], vec![]));
    }
    let t = &mut o.t;
    let f = &mut o.f;
    let deja_regle = a_la_regle(f);
    let bs = bandeaux(t);
    let poses = cs.iter().all(|&r| a_classe(t, r, CLASSE_BD))
        && bs.iter().all(|&r| a_classe(t, r, CLASSE_BANDEAU))
        && gauches(t).iter().all(|&r| a_classe(t, r, CLASSE_GAUCHE))
        && nommes(t, NOM_PARTOUT).iter().all(|&r| a_classe(t, r, CLASSE_RETRECI));
    if deja_regle && poses {
        return Ok((vec![], vec![]));
    }
    nettoyer_bandeau(t, Some(f))?;
    if !deja_regle {
        regle_classe(f, CLASSE_BD, vec![p(pid("flex-shrink"), 2, fl(0.0)), p(pid("justify-content"), 7, mot("flex-end"))])?;
        regle_classe(f, CLASSE_BANDEAU, vec![p(FLEX_WRAP, 7, mot("wrap"))])?;
    }
    for &r in &cs {
        attacher(t, r);
        ajouter(t, r, &[CLASSE_BD]);
    }
    for &r in &bs {
        attacher(t, r);
        ajouter(t, r, &[CLASSE_BANDEAU]);
    }
    let gs = gauches(t);
    let mut n_retreci = 0;
    let (largeur, position) = (pid("width"), pid("position"));
    for &r in &gs {
        f.styler(t, r, &[("flex-grow", fl(GROW_GAUCHE.1))])?;
        ajouter(t, r, &[CLASSE_GAUCHE]);
        let racine = premier(t, Some(r), |t, k| t.nom(k) == NOM_PARTOUT);
        if let Some(rc) = racine {
            n_retreci += 1;
            for k in t.parcours(Some(rc)).into_iter().skip(1) {
                let ri = t.elem(k).and_then(|e| e.get("m_RuleIndex")).and_then(Value::as_i64).unwrap_or(-1);
                let ids: Vec<i64> = if ri >= 0 { f.valeurs(ri as usize)?.into_iter().map(|x| x.0).collect() } else { vec![] };
                if !ids.iter().any(|&i| i == largeur || i == position) && !t.enfants(k).is_empty() {
                    f.styler(t, k, &[("max-width", pc(100.0)), ("min-width", fl(0.0))])?;
                }
            }
        }
        let mut a = racine;
        while let Some(x) = a {
            if x == r {
                break;
            }
            f.styler(t, x, &[("flex-shrink", fl(1.0)), ("min-width", fl(0.0)), ("max-width", pc(100.0))])?;
            ajouter(t, x, &[CLASSE_RETRECI]);
            a = t.parent_de(x);
        }
    }
    let msg = format!(
        "{BANDEAU} : bandeau du recruteur sur une ligne ({} bandeau(x)), colonne de droite élargie ({}), liste rétrécissable ({n_retreci}), v{BANDEAU_VERSION}",
        cs.len() / 2,
        gs.len()
    );
    let mut ecrits = Vec::new();
    ecrire(&mut o, &mut ecrits);
    Ok((vec![msg], ecrits))
}

fn bandeau_retirer(l: &Lecture) -> Result<Etape> {
    let Some(mut o) = l.ouvrir(BANDEAU, false)? else { return Ok((vec![], vec![])) };
    if !nettoyer_bandeau(&mut o.t, Some(&mut o.f))? {
        return Ok((vec![], vec![]));
    }
    let mut ecrits = Vec::new();
    ecrire(&mut o, &mut ecrits);
    Ok((vec![format!("{BANDEAU} : bandeau du recruteur d'origine")], ecrits))
}

// ---------------------------------------------------------------- enchaînement
type FnEtape<'a> = &'a dyn Fn(&Lecture) -> Result<Etape>;

fn passer(ateliers: &mut [Atelier], originaux: &[Option<Atelier>], etapes: &[FnEtape]) -> Result<Vec<String>> {
    let mut msgs = Vec::new();
    for e in etapes {
        let (m, ecrits) = e(&Lecture { ateliers: &*ateliers, originaux })?;
        for (i, pid, v) in ecrits {
            ateliers[i].poser(pid, v);
        }
        msgs.extend(m);
    }
    Ok(msgs)
}

/// les 6 étapes, dans l'ordre de `moneyball.py` (la grille de l'infobulle à part : [`grille`]) ;
/// `moderne` : dessin de la pizza (option `pizza_style`)
pub fn appliquer(ateliers: &mut [Atelier], originaux: &[Option<Atelier>], moderne: bool) -> Result<Vec<String>> {
    passer(
        ateliers,
        originaux,
        &[
            &|l| fiche_appliquer(l, moderne),
            &|l| bulle_appliquer(l, moderne),
            &role_appliquer,
            &|l| partout_appliquer(l, moderne),
            &|l| comparaison_appliquer(l, moderne),
            &bandeau_appliquer,
        ],
    )
}

pub fn retirer_tout(ateliers: &mut [Atelier], originaux: &[Option<Atelier>]) -> Result<Vec<String>> {
    passer(
        ateliers,
        originaux,
        &[&bandeau_retirer, &comparaison_retirer, &partout_retirer, &role_retirer, &bulle_retirer, &fiche_retirer, &elaguer_tous],
    )
}

// ---------------------------------------------------------------- règles restées dans les feuilles
/// Règles ajoutées à la feuille de FM, sans sélecteur et portées par aucun élément : vidées, celles de la fin enlevées
/// (jamais de renumérotation : les autres règles gardent leur numéro). `depart` = nombre de règles de FM.
fn elaguer(f: &mut Feuille, t: &Modele, depart: usize) -> usize {
    let servies: HashSet<i64> =
        t.toutes_refs().filter_map(|x| x.get("data").and_then(|d| d.get("m_RuleIndex")).and_then(Value::as_i64)).collect();
    let Some(regles) = f.valeur.get_mut("m_Rules").and_then(Value::as_list_mut) else { return 0 };
    let taille = |rg: &Value, k: &str| rg.get(k).and_then(Value::as_list).map_or(0, <[Value]>::len);
    let mut n = 0;
    for (i, rg) in regles.iter_mut().enumerate().skip(depart) {
        if !servies.contains(&(i as i64)) && taille(rg, "m_ComplexSelectors") == 0 && taille(rg, "m_Properties") > 0 {
            rg.set("m_Properties", Value::List(vec![]));
            n += 1;
        }
    }
    while regles.len() > depart.max(1)
        && !servies.contains(&(regles.len() as i64 - 1))
        && regles.last().is_some_and(|rg| taille(rg, "m_ComplexSelectors") + taille(rg, "m_Properties") == 0)
    {
        regles.pop();
        n += 1;
    }
    if n > 0 {
        f.modifiee = true;
    }
    n
}

fn elaguer_modeles(l: &Lecture, si_restes: bool) -> Result<Etape> {
    let (mut n, mut ecrits) = (0, Vec::new());
    let mut noms: Vec<&str> = vec![MODELE, BULLE, ONGLET, ENSEMBLE, BANDEAU];
    noms.extend(ROLES);
    noms.extend(tous_partout());
    noms.sort_unstable();
    noms.dedup();
    for nom in noms {
        let Some((i, pid)) = crate::separateur::trouver(l.ateliers, nom) else { continue };
        let tt = l.ateliers[i].lire(pid)?;
        let mut f = Feuille::lire(&l.ateliers[i], &tt)?;
        // sans la feuille de FM, on ne sait pas quelles règles sont à nous
        let Some(depart) = l
            .original(i, f.path_id)
            .and_then(|o| o.get("m_Rules").and_then(Value::as_list).map(<[Value]>::len))
        else {
            continue;
        };
        let repere = |rg: &Value| {
            rg.get("m_Properties")
                .and_then(Value::as_list)
                .is_some_and(|x| x.iter().any(|p| p.get("m_CustomName").and_then(Value::as_str) == Some(REPERE)))
        };
        if si_restes && !f.valeur.get("m_Rules").and_then(Value::as_list).is_some_and(|x| x.iter().any(repere)) {
            continue;
        }
        let k = elaguer(&mut f, &Modele::depuis(tt)?, depart);
        if k > 0 {
            n += k;
            ecrits.push((i, f.path_id, f.valeur));
        }
    }
    Ok((if n > 0 { vec![format!("styles Moneyball inutiles enlevés : {n}")] } else { vec![] }, ecrits))
}

fn elaguer_tous(l: &Lecture) -> Result<Etape> {
    elaguer_modeles(l, false)
}

fn elaguer_restes(l: &Lecture) -> Result<Etape> {
    elaguer_modeles(l, true)
}

/// Mode coupé par une version d'avant la v2.36 : ses règles encore dans les feuilles (repère du mode) enlevées.
pub fn nettoyer_restes(ateliers: &mut [Atelier], originaux: &[Option<Atelier>]) -> Result<Vec<String>> {
    passer(ateliers, originaux, &[&elaguer_restes])
}
