//! Comparaison de deux joueurs refaite :
//!   [ photo, nom + « Changer », club, âge, poste, valeur…  |  VS  |  la même chose en miroir      ]
//!   [ onglets de FM                                             « Attributs du poste » : 11 boutons ]
//!   [ attributs (duel)      | pizza en thèmes        | statistiques de la saison (duel)           ]
//!   [ rapport du 1er joueur | niveau selon le staff  | rapport du 2e          (grande fenêtre)    ]
//! Hors Moneyball : boutons Pizza | Polygone (les 8 axes d'attributs de FM, un triangle teinté par paire d'axes).
//! Mode Moneyball posé : pas de bouton de poste ; 36 stats face à face de part et d'autre de la pizza, saison en une ligne.
//! Pizza : 20 stats en 4 thèmes (gardien à gauche : les siennes) ; la part de chaque joueur, puis la plus petite des deux
//! redessinée devant ; les deux au-delà du maximum = parts pleines : le meilleur devant (`VAR_MAX`).
//! Couleurs : celle du club de chaque joueur, choisie UNE fois en haut de page (`o_regleur`), tout le reste la lit ; 2e joueur
//! du même club = la secondaire ; sans club = blanc. FM ne sait brancher ni la couleur d'une barre ni celle d'une jauge ronde :
//! barre = calque coloré rogné par une barre creuse ; part = disque coloré dans un coin (2 découpes à angle droit).
//! Gagnant d'une ligne = pastille pleine PAR-DESSUS la valeur grise : sans donnée ou à égalité, rien ne disparaît.
//! Un seul modèle réécrit ; les autres onglets (dont ceux du mode Moneyball) sont inclus tels quels.

use super::*;
use crate::ecrans::histoire::souple;
use crate::ecrans::match_commun::pleine;
use crate::ecrans::portail::{self, DROITE_A_GAUCHE, GAUCHE_A_DROITE};
use crate::ecrans::prets::RAPPORT;
use crate::ecrans::CLASSE_FOND;
use crate::ecrans::{
    absent, bouton_plein, calque, classe, css, fixer_classes, fus, garder_classes, mapping, poser, poser_classes,
    regles_effets, va, Contexte, Css, Ecran, Pose, INFO_JOUEUR, P, STYLE_TITRE, VOILE_SURVOL, ZOOM,
};
use crate::hierarchie::{pct, plein, regle_vide, sans_clic, vider, MODE_AFFICHAGE, OP_EGAL, TYPE_PERSONNE};
use crate::uiargs::make_comparison_binding;

/// au-dessus de la v13 des essais Python, même préfixe
const VERSION_C: i64 = 18;
const ECART: f64 = 12.0;
const MARGE: f64 = 14.0;
/// % de la largeur
const COLONNES: [f64; 3] = [31.0, 38.0, 31.0];
/// px : l'en-tête cède sa hauteur le premier (1080p)
const ENTETE: f64 = 210.0;
const ENTETE_MIN: f64 = 170.0;
const CONTENU_MIN: f64 = 560.0;
/// px, rapports et étoiles (grande fenêtre seulement)
const BAS: f64 = 190.0;
/// largeurs du bas : rapports larges, niveau selon le staff (deux lignes d'étoiles) étroit
const COLONNES_BAS: [f64; 3] = [40.0, 20.0, 40.0];
const PHOTO: f64 = 156.0;
const CERCLE: f64 = 5.0;

struct Cote {
    nom: &'static str,
}
const COTES: [Cote; 2] = [Cote { nom: "selectedleftplayer" }, Cote { nom: "selectedrightplayer" }];
/// texte sur une pastille pleine
const SOMBRE: [f64; 4] = [0.07, 0.08, 0.10, 1.0];
/// valeur du perdant
const GRISE: [f64; 4] = [0.74, 0.77, 0.81, 1.0];
const VERT: [f64; 4] = [0.27, 0.77, 0.42, 1.0];
const ROUGE: [f64; 4] = [0.91, 0.38, 0.36, 1.0];
const PISTE: [f64; 4] = [1.0, 1.0, 1.0, 0.07];
/// couleur du club : opacité au bord, % de l'en-tête
const FONDU: f64 = 0.45;
const PART_FONDU: f64 = 46.0;
/// barre du perdant
const OPACITE_TERNE: f64 = 0.42;
/// bord clair fin : un club sombre reste visible
const LISERE: [f64; 4] = [1.0, 1.0, 1.0, 0.35];
/// partie vide d'une barre : gris de la piste, opaque (il cache la couleur du club)
const FOND_CREUX: [f64; 3] = [0.20, 0.22, 0.255];
const CREUX: &str = "uipicker-comparaison-creux";
/// variables réglées en haut de page : couleur du club, écriture dessus, couleurs de repli, zéro à virgule
pub(super) const V_CLUB: &str = "uipickerclub";
const V_TEXTE: &str = "uipickertexte";
const V_CHOIX: &str = "uipickerchoix";
pub(super) const V_BLANC: &str = "uipickerblanc";
const V_NOIR: &str = "uipickernoir";
const V_RIEN: &str = "uipickerrien";
pub(super) const BLANC_FM: &str = "Color|FFFFFFFF";
const NOIR_FM: &str = "Color|12141AFF";
const FN_FOND: &str = "76b11a74d053f6a469f7dd0da19d3c91";
const FN_TEXTE: &str = "0b67840da7fafe2499310f8ea4a5459d";
pub(super) const FN_SI_EXISTE: &str = "079b54afdf49eb242aba84c36407187b";
/// px, une ligne de duel
const CASE: f64 = 58.0;
const BARRE: f64 = 8.0;
/// (attributs, mode Moneyball)
const LIBELLE: [f64; 2] = [132.0, 156.0];
const LIGNE_MAX: f64 = 46.0;
/// pizza à l'échelle 1 : cadre, disque, anneau des thèmes (diamètre, épaisseur, vide en degrés)
const GRAPHE: (f64, f64) = (608.0, 480.0);
const D: f64 = 340.0;
const ANNEAU: (f64, f64, f64) = (356.0, 5.0, 1.2);
/// étiquettes, à l'extérieur, du côté de leur part : rayons, taille, un cran de plus en haut et en bas
const ETIQUETTE: (f64, f64, f64, f64, f64) = (186.0, 200.0, 112.0, 42.0, 20.0);
/// (fenêtre 1080p, grande fenêtre) en Grand, Moyen, Petit
const ECHELLES: [[f64; 2]; 3] = [[0.86, 1.02], [0.99, 1.24], [1.1, 1.48]];
const REPERES: [f64; 3] = [0.5, 0.75, 1.0];
/// rond de la couleur de la tuile : les pointes des parts se chevauchent au centre
const CENTRE: f64 = 12.0;

/// polygone : 0 à 20 = le rayon de la pizza ; les liaisons de FM donnent des %, donc 1 point = 1 % d'un côté de 5 rayons
const COTE: f64 = 2.5;
const POINT: f64 = 6.0;
const GRILLE: [f64; 4] = [0.8, 0.83, 0.9, 0.45];
const GRILLE_DEMI: [f64; 4] = [0.8, 0.83, 0.9, 0.12];
const GRILLE_AXE: [f64; 4] = [1.0, 1.0, 1.0, 0.14];
const CONTOUR: [f64; 4] = [1.0, 1.0, 1.0, 0.45];
/// choix Pizza | Polygone, gardé pendant la partie
const V_VUE: &str = "uipickercomparaisonvue";
/// noms des cadres des deux dessins
const VUES: [&str; 2] = ["Pizza", "Polygone"];
const CLASSE_BOUTON: &str = "uipicker-comparaison-bouton";
const FN_TEINTE: &str = "06cf5b0959d56754daf4e64328d273b2";
/// hauteur / largeur d'un élément en %, nombre à virgule
const FN_HAUTEUR_POLY: &str = "80300c4f18aa58249a7d5e2ec2485acc";
const FN_LARGEUR_POLY: &str = "4469ccf614d1cd54581b10eb8239a98e";
/// axes de FM, depuis le haut, sens des aiguilles d'une montre ; joueur de champ, gardien
pub(super) const AXES: [[&str; 8]; 2] = [
    [
        "AttributeDefending", "AttributePhysical", "AttributeSpeed", "AttributeVision", "AttributeAttacking",
        "AttributePolygonTechnical", "AttributesOutfieldAerial", "AttributeMentals",
    ],
    [
        "AttributeShotStopping", "AttributePhysical", "AttributeSpeed", "AttributeMentals", "AttributeCommunication",
        "AttributeEccentricity", "AttributeDistribution", "AttributeAerialReach",
    ],
];

/// (titre, n° de couleur dans [`GENRES`], stats) ; joueur de champ, gardien
type Theme = (&'static str, usize, &'static [&'static str]);
const PIZZAS: [&[Theme]; 2] = [
    &[
        ("Attaque", 0, &["buts", "xg", "xgtir", "tirs", "conv"]),
        ("Création", 1, &["pd", "xa", "pcl", "cenr", "dri"]),
        ("Possession et physique", 3, &["pas", "pasp", "prog", "perte", "dist"]),
        ("Défense et jeu aérien", 2, &["rec", "pressr", "tac", "int", "tetg"]),
    ],
    &[
        ("Gardien", 0, &["arr", "arrp", "arra", "xgev", "enc", "csn"]),
        ("Relance", 1, &["pas", "pasp", "prog", "perte"]),
    ],
];
/// mode Moneyball : colonnes de gauche et de droite ; joueur de champ, gardien
const LISTES: [[&[Theme]; 2]; 2] = [
    [
        &[
            ("Attaque", 0, &["buts", "xg", "xgt", "xgtir", "conv", "tirs", "tc", "tcp", "loin"]),
            ("Création", 1, &["pd", "xa", "occ", "pcl", "pclj", "cent", "cenr", "cenp", "dri"]),
        ],
        &[
            ("Gardien", 0, &["arr", "arrp", "arra", "xgev", "enc", "csn"]),
            ("Saison du gardien", 4, &["cst", "capt", "repo", "deto"]),
        ],
    ],
    [
        &[
            ("Possession et physique", 3, &["past", "pas", "pasp", "prog", "perte", "dist", "spr"]),
            (
                "Défense et jeu aérien",
                2,
                &["press", "pressr", "rec", "tac", "tacp", "int", "degag", "blocs", "teta", "tetg", "tetp"],
            ),
        ],
        &[
            ("Relance", 1, &["past", "pas", "pasp", "prog", "perte", "degag"]),
            ("Physique et défense", 3, &["dist", "spr", "rec", "int"]),
        ],
    ],
];
/// maximum des barres des totaux d'une saison
const TOTAUX: [(&str, f64); 4] = [("cst", 20.0), ("capt", 60.0), ("repo", 60.0), ("deto", 40.0)];

/// (donnée de FM, fr, en)
const ATTRIBUTS: [(&str, &str, &str); 37] = [
    ("Finishing", "Finition", "Finishing"), ("Technique", "Technique", "Technique"), ("FirstTouch", "Contrôle", "First touch"),
    ("Dribbling", "Dribbles", "Dribbling"), ("Passing", "Passes", "Passing"), ("Crossing", "Centres", "Crossing"),
    ("LongShots", "Tirs de loin", "Long shots"), ("Heading", "Jeu de tête", "Heading"), ("Marking", "Marquage", "Marking"),
    ("Tackling", "Tacles", "Tackling"), ("Positioning", "Placement", "Positioning"), ("Movement", "Appels de balle", "Off the ball"),
    ("Vision", "Vision du jeu", "Vision"), ("Flair", "Inspiration", "Flair"), ("Composure", "Sang-froid", "Composure"),
    ("Decisions", "Décisions", "Decisions"), ("Anticipation", "Anticipation", "Anticipation"), ("Concentration", "Concentration", "Concentration"),
    ("WorkRate", "Volume de jeu", "Work rate"), ("Teamwork", "Collectif", "Teamwork"), ("Bravery", "Courage", "Bravery"),
    ("Aggression", "Agressivité", "Aggression"), ("Pace", "Vitesse", "Pace"), ("Acceleration", "Accélération", "Acceleration"),
    ("Agility", "Agilité", "Agility"), ("Balance", "Équilibre", "Balance"), ("Strength", "Puissance", "Strength"),
    ("Stamina", "Endurance", "Stamina"), ("JumpingReach", "Détente", "Jumping reach"), ("Handling", "Prise de balle", "Handling"),
    ("Reflexes", "Réflexes", "Reflexes"), ("OneOnOnes", "Face-à-face", "One on ones"), ("CommandOfArea", "Autorité", "Command of area"),
    ("Communication", "Communication", "Communication"), ("RushingOut", "Sorties", "Rushing out"), ("Kicking", "Dégagements", "Kicking"),
    ("Throwing", "Relance à la main", "Throwing"),
];
/// attributs montrés pour chaque poste de [`POSTES`] : physique, mental, technique ; dans chaque groupe, du plus important
/// au moins important pour le poste
const PAR_POSTE: [[&[&str]; 3]; POSTES.len()] = [
    // Tous
    [
        &["Pace", "Acceleration", "Stamina"],
        &["Decisions", "Anticipation", "Positioning", "Movement", "Composure"],
        &["Passing", "FirstTouch", "Technique", "Dribbling", "Finishing", "Tackling", "Marking", "Heading"],
    ],
    // GB
    [
        &["Agility", "JumpingReach"],
        &["Positioning", "Concentration", "Composure", "Decisions", "Anticipation"],
        &["Handling", "Reflexes", "OneOnOnes", "CommandOfArea", "Communication", "RushingOut", "Kicking", "Throwing", "Passing"],
    ],
    // D (C)
    [
        &["JumpingReach", "Strength", "Pace", "Acceleration"],
        &["Positioning", "Anticipation", "Concentration", "Decisions", "Composure", "Bravery", "Aggression"],
        &["Marking", "Tackling", "Heading", "Passing", "FirstTouch"],
    ],
    // D (D/G)
    [
        &["Pace", "Acceleration", "Stamina", "Agility"],
        &["Positioning", "WorkRate", "Anticipation", "Concentration", "Decisions", "Teamwork"],
        &["Tackling", "Marking", "Crossing", "Passing", "Dribbling", "Technique"],
    ],
    // DL (D/G)
    [
        &["Stamina", "Pace", "Acceleration", "Agility"],
        &["WorkRate", "Positioning", "Teamwork", "Decisions", "Movement"],
        &["Crossing", "Dribbling", "Tackling", "Marking", "Technique", "FirstTouch", "Passing"],
    ],
    // MD
    [
        &["Stamina", "Strength"],
        &["Positioning", "Anticipation", "Decisions", "WorkRate", "Concentration", "Teamwork", "Composure", "Vision", "Aggression"],
        &["Tackling", "Passing", "Marking", "FirstTouch", "Technique"],
    ],
    // M (C)
    [
        &["Stamina", "Pace"],
        &["Decisions", "Vision", "WorkRate", "Teamwork", "Composure", "Anticipation", "Movement", "Positioning"],
        &["Passing", "FirstTouch", "Technique", "Tackling", "LongShots", "Dribbling"],
    ],
    // M (D/G)
    [
        &["Pace", "Acceleration", "Stamina", "Agility"],
        &["WorkRate", "Movement", "Decisions", "Teamwork", "Vision"],
        &["Crossing", "Dribbling", "Technique", "Passing", "FirstTouch", "Finishing", "Tackling"],
    ],
    // MO (C)
    [
        &["Agility", "Acceleration", "Pace", "Balance"],
        &["Vision", "Decisions", "Movement", "Composure", "Flair", "Anticipation"],
        &["Passing", "Technique", "FirstTouch", "Dribbling", "LongShots", "Finishing"],
    ],
    // MO (D/G)
    [
        &["Pace", "Acceleration", "Agility", "Balance", "Stamina"],
        &["Movement", "Flair", "Decisions", "Composure", "Anticipation"],
        &["Dribbling", "Technique", "Crossing", "FirstTouch", "Finishing", "Passing"],
    ],
    // BT
    [
        &["Pace", "Acceleration", "Strength", "JumpingReach", "Agility", "Balance"],
        &["Movement", "Composure", "Anticipation", "Decisions"],
        &["Finishing", "FirstTouch", "Heading", "Technique", "Dribbling", "LongShots"],
    ],
];

#[derive(Clone, Copy, PartialEq)]
enum Genre {
    Entier,
    Decimal,
    Pourcent,
}
use Genre::{Decimal, Entier, Pourcent};
/// (genre, donnée, fr, en, maximum de la barre)
type Ligne = (Genre, &'static str, &'static str, &'static str, f64);
const SAISON: [Ligne; 6] = [
    (Decimal, "AverageRating", "Note moyenne", "Average rating", 10.0),
    (Entier, "Appearances", "Matchs", "Appearances", 40.0),
    (Entier, "Goals", "Buts", "Goals", 30.0),
    (Entier, "Assists", "Passes décisives", "Assists", 15.0),
    (Entier, "PlayerOfTheMatchAwards", "Homme du match", "Player of the match", 15.0),
    (Entier, "YellowCards", "Cartons jaunes", "Yellow cards", 10.0),
];
const PAR_90: [Ligne; 8] = [
    (Decimal, "GoalsPer90", "Buts / 90", "Goals / 90", 1.2),
    (Decimal, "ExpectedGoalsPer90", "xG / 90", "xG / 90", 1.2),
    (Decimal, "ShotsPer90", "Tirs / 90", "Shots / 90", 5.0),
    (Decimal, "KeyPassesPer90", "Passes clés / 90", "Key passes / 90", 3.0),
    (Decimal, "DribblesMadePer90", "Dribbles / 90", "Dribbles / 90", 5.0),
    (Pourcent, "TackleCompletionPercentage", "Tacles réussis %", "Tackles won %", 100.0),
    (Pourcent, "PassCompletionPercentage", "Passes réussies %", "Pass completion %", 100.0),
    (Decimal, "DistanceRanPer90", "Distance / 90", "Distance / 90", 14.0),
];
const PAR_90_GARDIEN: [Ligne; 10] = [
    (Decimal, "ConcededPer90", "Encaissés / 90", "Conceded / 90", 2.5),
    (Decimal, "ExpectedGoalsPreventedPer90", "xG évités / 90", "xG prevented / 90", 0.3),
    (Entier, "TotalSavesPer90", "Arrêts / 90", "Saves / 90", 5.0),
    (Pourcent, "TotalSavePercentage", "Arrêts %", "Saves %", 100.0),
    (Decimal, "ClearancesPer90", "Dégagements / 90", "Clearances / 90", 4.0),
    (Decimal, "PossessionLostPer90", "Ballons perdus / 90", "Possession lost / 90", 20.0),
    (Decimal, "PassCompletedPer90", "Passes / 90", "Passes / 90", 40.0),
    (Pourcent, "PassCompletionPercentage", "Passes réussies %", "Pass completion %", 100.0),
    (Decimal, "ProgressivePassesPer90", "Passes prog. / 90", "Prog. passes / 90", 6.0),
    (Decimal, "DistanceRanPer90", "Distance / 90", "Distance / 90", 14.0),
];
const MOINS_MIEUX: [&str; 3] = ["YellowCards", "PossessionLostPer90", "ConcededPer90"];
/// mode Moneyball : la saison en une ligne ; « saison. » = ligne de FM, sinon donnée du joueur
const LIGNE_SAISON: [(Genre, &str); 5] = [
    (Decimal, "saison.AverageRating"),
    (Entier, "saison.Appearances"),
    (Entier, "Minutes.PropertyValue"),
    (Entier, "saison.PlayerOfTheMatchAwards"),
    (Entier, "saison.YellowCards"),
];

pub(crate) const PAGE: &str = "OnThePitchComparisonMainBlock";
const ENTETE_FM: &str = "OnThePitchPlayerComparisonHeader";
const RAPPORT_FM: &str = "OnThePitchComparisonReportTab";
/// rapport que FM montre dans son onglet Rapport (`ClubCoachReport` = préparateur seul, vide pour un joueur d'un autre club)
const RAPPORT_JOUEUR: &str = "ComparisonPlayerReport";
/// maximum d'une part (variable du poste + rang de la part), pour le comparer à la donnée de FM
const VAR_MAX: &str = "uipickercomparaisonmax";
const VAR_THEME: &str = "uipickercomparaisontheme";
const GARDIEN: &str = "selectedleftplayer.IsGoalkeeper";
const PREFIXE_C: &str = "UIPickerComparaison";
const GRANDE_FENETRE: &str = "app.GridBreakpointIsLarge";
/// SIVisible « nombre à virgule OP nombre à virgule » de FM
pub(crate) const DECIMAUX: (&str, &str) = ("SpiderChartComparisonLabel_12px", "fb97f438fc270b343a790c149a799fb2");
/// largeur d'un élément en % (entier)
const FN_LARGEUR: &str = "a48f70ddd444b104b9280ca0da85c691";
const SAISON_FM: i64 = 2036487033;
const ETOILES: i64 = 1398035015;
const EQUIPE: i64 = 1145176088;
const GRIS: [&str; 2] = ["body-sm", "global-text-secondary"];
const GRIS_LIGNE: [&str; 4] = ["body-sm", "global-text-secondary", "content-no-wrap", "content-ellipsis"];
const BLANC: [&str; 2] = ["body-md", "global-text-primary"];
const BLANC_LIGNE: [&str; 4] = ["body-md", "global-text-primary", "content-no-wrap", "content-ellipsis"];
const FORT: [&str; 1] = ["body-md-strong"];
const FORT_LIGNE: [&str; 3] = ["body-md-strong", "content-no-wrap", "content-ellipsis"];

/// ComparisonOperator de FM
const INF: i32 = 0;
const INF_EGAL: i32 = 1;
const SUP_EGAL: i32 = 3;
const SUP: i32 = 4;

/// opérateur « valeur du joueur 0 OP valeur du joueur 1 » vrai quand le joueur j gagne (égalité : personne)
fn gagne(j: usize, moins: bool) -> i32 {
    if (j == 0) == moins { INF } else { SUP }
}

fn contraire(op: i32) -> i32 {
    if op == INF { SUP_EGAL } else { INF_EGAL }
}

fn theme_c(genre: usize) -> String {
    format!("uipicker-comparaison-theme-{genre}")
}

/// (donnée, libellé, genre, maximum, moins = mieux) d'une stat de la pizza ou des listes
fn stat_c(cle: &str) -> (&'static str, String, Genre, f64, bool) {
    let (donnee, _, pourcent) = stat(cle);
    let genre = if pourcent { Pourcent } else if STATS_ENTIERES.contains(&cle) { Entier } else { Decimal };
    let maximum = TOTAUX.iter().find(|x| x.0 == cle).map_or_else(|| max_liste(cle), |x| x.1);
    (donnee, traduit(&stats_plus::libelle(cle)), genre, maximum, stats90::MOINS_MIEUX.contains(&cle))
}

fn colonne() -> Css {
    fus(pleine(), css! { "flex-direction" => "column" })
}

/// valeur d'une variable de FM ; nombre à virgule écrit 2500E-3 : ni point ni virgule, lu pareil dans toutes les langues
fn donnee_max(maximum: f64, entier: bool) -> String {
    if entier {
        format!("Int|{}|", maximum as i64)
    } else if maximum.fract() == 0.0 {
        format!("Float|{maximum}|")
    } else {
        format!("Float|{}E-3|", (maximum * 1000.0).round())
    }
}

fn au_milieu(large: f64, haut: f64) -> Css {
    css! {
        "position" => "absolute", "left" => pct(50.0), "top" => pct(50.0), "margin-left" => -large / 2.0, "margin-top" => -haut / 2.0,
        "width" => large, "height" => haut,
    }
}

/// carré de côté d, centré dans son parent
pub(super) fn carre(d: f64) -> Css {
    au_milieu(d, d)
}

pub(super) fn centre() -> Css {
    fus(plein(), css! { "align-items" => "center", "justify-content" => "center" })
}

fn axe_de(joueur: &str, axes: &[&str; 8], n: usize) -> String {
    format!("{joueur}.SpiderChartAttributes.{}", axes[n % 8])
}

/// une ligne de duel
struct Duel<'a> {
    genre: Genre,
    libelle: &'a str,
    maximum: f64,
    moins: bool,
    /// moins = mieux montré par la barre aussi : longue = petite valeur, avec une flèche après le nom
    rogne: bool,
}

pub(super) struct Outils {
    pub(super) mb: Sources,
    /// SIStyleSetter de FM qui lit une couleur
    setter: Src,
    decimaux: (Modele, i64),
    moneyball: bool,
    /// n° de notre triangle
    image: i64,
}

impl Outils {
    pub(super) fn lire(l: &Lecture, moneyball: bool, image: i64) -> Result<Outils> {
        let decimaux = crate::pastilles::visible_model_fn(l, DECIMAUX.0, DECIMAUX.1)?.ok_or_else(|| absent("comparaison de FM"))?;
        let setter = trouver_src(l, "FeedbackMatchBlock", |t, r| typ(t, r).ends_with("SIStyleSetter") && fn_de(t, r, "BindFunction") == FN_FOND)?
            .ok_or_else(|| absent("couleur de fond de FM"))?;
        Ok(Outils { mb: sources(l)?.map_err(Error)?, setter, decimaux, moneyball, image })
    }
}

impl P<'_> {
    // ---------- briques
    /// SIVisible « a OP b » (deux données de FM)
    fn o_compare(&mut self, k: &Outils, parent: i64, op: i32, [a, b]: [&str; 2], entier: bool, css: Css) -> Result<i64> {
        let vis = if entier { self.src.identique.as_ref().ok_or_else(|| absent("comparaison de FM"))? } else { &k.decimaux };
        let modele = vis.0.sd(vis.1).and_then(|d| d.get("Binding")).cloned().unwrap_or(Value::None);
        let l = make_comparison_binding(&modele, op, &[a, b], None)?;
        let v = crate::etat_esprit::nouveau_visible(&mut self.o.t, vis, parent, None, "", l)?;
        sd_set(&mut self.o.t, v, "name_UxmlAttributeFlags", Value::Int(1));
        regle_vide(&mut self.o.t, v);
        sans_clic(&mut self.o.t, v);
        self.style(v, css)?;
        Ok(v)
    }

    /// enfant choisi par position, un seul construit
    pub(super) fn o_aiguillage(&mut self, parent: i64, chemin: &str) -> Result<i64> {
        let sw = self.aiguillage(None, parent, "")?;
        if let Some(sd) = self.o.t.sd_mut(sw) {
            poser(sd, &["Binding", "m_direct", "Path", "m_path"], Value::from(chemin));
        }
        fixer_classes(&mut self.o.t, sw, &["flex-grow-class"]);
        Ok(sw)
    }

    /// barre creuse et anneau des thèmes
    fn o_regles(&mut self) -> Result<()> {
        let mut props = vec![(458752, vec![(4, rgba(FOND_CREUX, 1.0))])];
        let droits = rond(0.0).into_iter().map(|(k, _)| pid(k)); // bout droit
        props.extend([131079, 131076, 131077, 131078].into_iter().chain(droits).map(|id| (id, vec![(3, px(0.0))])));
        portail::regle(&mut self.o, &[(&format!(".{CREUX}"), false), (".progress-bar-value", false)], props, None, 0)?;
        for (i, (_, couleur)) in GENRES.iter().enumerate() {
            let perso = |n: &str, ty: i64, v: Value| (-1, n.to_string(), vec![(ty, v)]);
            let rien = || rgba([0.0; 3], 0.0);
            let props = vec![
                perso("--track-width", 2, fl(ANNEAU.1)),
                perso("--track-colour", 4, rien()),
                perso("--current-colour", 4, rgba(*couleur, 1.0)),
                perso("--line-width", 2, fl(0.0)),
                perso("--line-colour", 4, rien()),
            ];
            regle_classe(&mut self.o.f, &theme_c(i), props)?;
        }
        Ok(())
    }

    // ---------- les couleurs des clubs
    /// élément de FM qui lit la couleur `chemin` (fond de l'élément, ou écriture de ses enfants)
    fn o_setter(&mut self, k: &Outils, parent: i64, index: Option<usize>, (guid, enfants): (&str, bool), chemin: &str, css: Css) -> Result<i64> {
        let args = [(T_CHEMIN.to_vec(), chemin_arg(chemin)), (T_BOOL.to_vec(), vec![u8::from(enfants)])];
        self.o_lier(k, parent, index, guid, &args, css)
    }

    /// élément réglé par la fonction `guid` de FM
    fn o_lier(&mut self, k: &Outils, parent: i64, index: Option<usize>, guid: &str, args: &[(Vec<u8>, Vec<u8>)], css: Css) -> Result<i64> {
        let r = copie(&mut self.o.t, &k.setter, parent, index, false, false)?;
        if let Some(sd) = self.o.t.sd_mut(r) {
            poser(sd, &["BindFunction", "m_target", "m_guid"], Value::from(guid));
        }
        poser_args(&mut self.o.t, r, "BindFunction", args);
        sans_clic(&mut self.o.t, r);
        self.style(r, css)?;
        Ok(r)
    }

    /// calque plein à la couleur du club du joueur j, sous le contenu de `parent`
    fn o_fond(&mut self, k: &Outils, parent: i64, j: usize, css: Css) -> Result<()> {
        self.o_setter(k, parent, Some(0), (FN_FOND, false), &format!("{V_CLUB}{j}"), fus(plein(), css))?;
        Ok(())
    }

    /// là où poser un texte écrit sur la couleur du club j
    fn o_ecrire(&mut self, k: &Outils, parent: i64, j: usize) -> Result<i64> {
        let css = css! { "flex-direction" => "row", "align-items" => "center", "flex-shrink" => 1, "min-width" => 0 };
        self.o_setter(k, parent, None, (FN_TEXTE, true), &format!("{V_TEXTE}{j}"), css)
    }

    /// fabrique des réglages du régleur `haut` : (fonction de FM, chemins, chemins égaux)
    pub(super) fn o_fonction(&self, haut: i64) -> Result<Box<dyn Fn(&str, &[&str], &[&str]) -> Value>> {
        let quoi = || absent("régleur de FM");
        let modele = self.o.t.sd(haut).and_then(|d| d.get("BindFunction")).and_then(Value::as_list).and_then(|l| {
            l.iter().find(|f| va(f, &["m_target", "m_guid"]).and_then(Value::as_str) == Some(FN_REGLER_SI)).cloned()
        });
        let modele = modele.ok_or_else(quoi)?;
        let type_op = args_fn(&modele)?.into_iter().find(|a| a.0.ends_with(b"ComparisonOperator]")).ok_or_else(quoi)?.0;
        Ok(Box::new(move |guid: &str, avant: &[&str], egaux: &[&str]| {
            let chemins = |c: &[&str]| c.iter().map(|x| (T_CHEMIN.to_vec(), chemin_arg(x))).collect::<Vec<_>>();
            let mut args = chemins(avant);
            args.push((T_BOOL.to_vec(), vec![0]));
            if !egaux.is_empty() {
                args.push((type_op.clone(), OP_EGAL.to_le_bytes().to_vec()));
                args.extend(chemins(egaux));
            }
            let mut f = modele.clone();
            poser(&mut f, &["m_target", "m_guid"], Value::from(guid));
            poser_args_fn(&mut f, &args);
            f
        }))
    }

    pub(super) fn o_variables(&mut self, haut: i64, vars: Vec<Value>, fns: Vec<Value>) {
        for (cle, liste) in [("ValueVariables", vars), ("ReferenceVariables", vec![]), ("BindFunction", fns)] {
            sd_set(&mut self.o.t, haut, &format!("{cle}_UxmlAttributeFlags"), Value::Int(i64::from(!liste.is_empty())));
            sd_set(&mut self.o.t, haut, cle, Value::List(liste));
        }
    }

    /// au-dessus de `r` : uipickerclub0 / 1 (couleur du club) et uipickertexte0 / 1 (écriture dessus)
    fn o_regleur(&mut self, k: &Outils, r: i64) -> Result<()> {
        let quoi = || absent("régleur de FM");
        let parent = self.o.t.parent_de(r).ok_or_else(quoi)?;
        let index = index_de(&self.o.t, parent, r);
        let haut = copie(&mut self.o.t, &k.mb.regleur, parent, index, false, false)?;
        let fonction = self.o_fonction(haut)?;
        let [g, d] = COTES.each_ref().map(|x| format!("{}.Team.Club", x.nom));
        let mut fns = Vec::new();
        for (v, a, b, repli) in [(V_CLUB, "PrimaryColor", "SecondaryColor", V_BLANC), (V_TEXTE, "SecondaryColor", "PrimaryColor", V_NOIR)] {
            let choix = format!("{V_CHOIX}{v}");
            fns.push(fonction(FN_SI_EXISTE, &[&g, &format!("{g}.{a}"), repli, &format!("{v}0")], &[]));
            let egaux = [format!("{g}.UniqueId"), format!("{d}.UniqueId")];
            fns.push(fonction(FN_REGLER_SI, &[&format!("{d}.{b}"), &format!("{d}.{a}"), &choix], &[&egaux[0], &egaux[1]]));
            fns.push(fonction(FN_SI_EXISTE, &[&d, &choix, repli, &format!("{v}1")], &[]));
        }
        let mut vars = vec![var(V_BLANC, BLANC_FM), var(V_NOIR, NOIR_FM), var(V_RIEN, "Float|0|")];
        if !k.moneyball {
            vars.push(var(V_VUE, &format!("Int|0|(Session,Implicit,{{{V_VUE}}},{{{V_VUE}}})")));
        }
        for (v, depart) in [(V_CLUB, BLANC_FM), (V_TEXTE, NOIR_FM)] {
            vars.extend([format!("{v}0"), format!("{v}1"), format!("{V_CHOIX}{v}")].map(|n| var(&n, depart)));
        }
        self.o_variables(haut, vars, fns);
        self.style(haut, colonne())?;
        self.o.t.deplacer(r, haut, None)
    }

    /// moins = mieux
    fn o_fleche(&mut self, parent: i64, marge: f64) -> Result<()> {
        let css = css! { "width" => 12, "height" => 12, "flex-shrink" => 0, "margin-left" => marge, "opacity" => 0.6 };
        self.boite(parent, css, &[stats_plus::FLECHE])?;
        Ok(())
    }

    fn o_valeur(&mut self, k: &Outils, parent: i64, genre: Genre, chemin: &str, classes: &[&str], css: Css) -> Result<()> {
        if genre == Entier {
            self.texte_lie(chemin, parent, classes, css)?;
            return Ok(());
        }
        let (src, ancien) = if genre == Pourcent {
            (&k.mb.pourcent, "allcomps.PassCompletionPercentage")
        } else {
            (&k.mb.nombre, "SeasonStats.PossessionWonPer90")
        };
        let x = copie(&mut self.o.t, src, parent, None, false, false)?;
        if !remplacer_chemin_texte(&mut self.o.t, x, ancien, chemin)? {
            return Err(absent(format!("texte {ancien}")));
        }
        poser_classes(&mut self.o.t, x, classes);
        self.style(x, css)
    }

    // ---------- une ligne de duel
    /// barre qui part du centre ; la piste (parent) coupe ce qui dépasse
    fn o_barre(&mut self, k: &Outils, parent: i64, l: &Duel, chemin: &str, j: usize, vive: bool) -> Result<()> {
        let teinte = if vive { vec![] } else { css! { "opacity" => OPACITE_TERNE } };
        let b = if l.genre == Entier {
            let (bord, sens) = if j == 0 { ("right", "flex-end") } else { ("left", "flex-start") };
            let css = css! {
                "position" => "absolute", "top" => 0, "bottom" => 0, "flex-direction" => "row", "width" => pct(10000.0 / l.maximum),
                "justify-content" => sens,
            };
            let boite = self.boite(parent, fus(css, vec![(bord, Value::from(0))]), &[])?;
            let b = self.copier("FeedbackMatchBlock", "largeur en %", boite, vec![], |t, r| {
                crate::hierarchie::typ(t, r) == "SIStyleSetter" && fn_de(t, r, "BindFunction") == FN_LARGEUR
            })?;
            vider(&mut self.o.t, b);
            fixer_classes(&mut self.o.t, b, &[]);
            let css = css! { "width" => 0, "height" => BARRE, "flex-shrink" => 0, "border-radius" => BARRE / 2.0 };
            self.style(b, css)?;
            self.o_fond(k, b, j, fus(teinte, css! { "border-radius" => BARRE / 2.0 }))?;
            b
        } else {
            // calque plein à la couleur du club, puis la partie vide par-dessus
            let boite = self.boite(parent, plein(), &[])?;
            sans_clic(&mut self.o.t, boite);
            self.o_fond(k, boite, j, teinte)?;
            let b = self.copier("MatchPreviewTileMatchPrediction", "barre", boite, vec![], |t, r| {
                crate::hierarchie::typ(t, r) == "SIProgressBar"
            })?;
            fixer_classes(&mut self.o.t, b, &[CREUX]);
            // 1 px de plus que la piste, qui coupe : aucun filet de couleur autour
            let css = css! {
                "width" => pct(100.0), "height" => BARRE + 2.0, "top" => -1, "bottom" => -1, "background-color" => [0.0, 0.0, 0.0, 0.0],
            };
            self.style(b, fus(plein(), css))?;
            if j == 1 {
                self.echelle(b, -1.0, 1.0)?; // retournée : le vide part du bord extérieur
            }
            b
        };
        sd_set(&mut self.o.t, b, "name", Value::from(""));
        let mut args = args_de(&self.o.t, b, "BindFunction")?;
        let mut bornes = [0.0, l.maximum].into_iter();
        for a in args.iter_mut() {
            if a.0 == T_CHEMIN {
                a.1 = chemin_arg(chemin);
            } else if a.0 == T_SINGLE {
                let v = bornes.next().ok_or_else(|| absent("barre : bornes"))?;
                a.1 = (v as f32).to_le_bytes().to_vec();
            } else if a.0 == T_BOOL && l.genre != Entier {
                a.1 = vec![u8::from(!l.rogne)]; // Inverted : la barre montre ce qui manque
            }
        }
        poser_args(&mut self.o.t, b, "BindFunction", &args);
        sans_clic(&mut self.o.t, b);
        Ok(())
    }

    /// [valeur] [barre] libellé [barre] [valeur] ; chemins : la donnée comparée de chaque joueur, textes : celle affichée
    fn o_duel(&mut self, k: &Outils, parent: i64, l: Duel, chemins: [&str; 2], textes: [&str; 2]) -> Result<()> {
        let entier = l.genre == Entier;
        let css = css! {
            "flex-direction" => "row", "align-items" => "center", "max-height" => LIGNE_MAX, "border-top-width" => 1,
            "border-top-color" => PISTE,
        };
        let lg = self.boite(parent, fus(pleine(), css), &[])?;
        let mut cotes = [(0, 0); 2];
        for (j, cote) in cotes.iter_mut().enumerate() {
            let css = css! { "width" => CASE, "height" => 23, "flex-shrink" => 0, "align-items" => "center", "justify-content" => "center" };
            let case = self.boite(lg, css, &[])?;
            let milieu = |c: [f64; 4]| css! { "text-align" => "middle-center", "color" => c };
            let v = self.o_si_note(k, case, chemins[j])?;
            self.o_valeur(k, v, l.genre, textes[j], &FORT, milieu(GRISE))?;
            let v = self.o_compare(k, case, gagne(j, l.moins), chemins, entier, plein())?;
            let pastille = self.boite(v, fus(centre(), css! { "border-radius" => 3 }), &[])?;
            self.o_fond(k, pastille, j, css! { "border-radius" => 3, "border-width" => 1, "border-color" => LISERE })?;
            let v = self.o_ecrire(k, pastille, j)?;
            self.o_valeur(k, v, l.genre, textes[j], &FORT, milieu(SOMBRE))?;
            let css = css! {
                "height" => BARRE, "border-radius" => BARRE / 2.0, "background-color" => PISTE, "overflow" => "hidden",
                "margin-left" => 10, "margin-right" => 10, "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0,
            };
            let piste = self.boite(lg, css, &[])?;
            self.o_barre(k, piste, &l, chemins[j], j, false)?;
            let v = self.o_compare(k, piste, gagne(j, l.moins), chemins, entier, plein())?;
            self.o_barre(k, v, &l, chemins[j], j, true)?;
            *cote = (case, piste);
        }
        let largeur = LIBELLE[usize::from(k.moneyball)];
        let css = css! { "width" => largeur, "flex-shrink" => 0, "text-align" => "middle-center" };
        self.texte_fixe(l.libelle, lg, &BLANC_LIGNE, css)?;
        let (case, piste) = cotes[1];
        self.o.t.deplacer(piste, lg, None)?;
        self.o.t.deplacer(case, lg, None)?;
        if l.rogne {
            // par-dessus la fin de la case du libellé : sa largeur ne change pas
            let b = self.boite(lg, centre(), &[])?;
            sans_clic(&mut self.o.t, b);
            self.o_fleche(b, largeur - 14.0)?;
        }
        Ok(())
    }

    /// note moyenne d'un joueur sans match : rien (FM écrirait « fraction#1 »)
    fn o_si_note(&mut self, k: &Outils, parent: i64, chemin: &str) -> Result<i64> {
        if !chemin.ends_with(".AverageRating") {
            return Ok(parent);
        }
        self.o_compare(k, parent, SUP, [chemin, V_RIEN], false, css! { "flex-direction" => "row", "align-items" => "center" })
    }

    /// « valeur | valeur », la meilleure dans une petite case à la couleur du club
    fn o_paire(&mut self, k: &Outils, parent: i64, genre: Genre, chemins: [&str; 2], moins: bool) -> Result<()> {
        let entier = genre == Entier;
        let lg = self.boite(parent, css! { "flex-direction" => "row", "align-items" => "center", "justify-content" => "center" }, &[])?;
        for (j, c) in chemins.into_iter().enumerate() {
            let op = gagne(j, moins);
            let cote = self.o_si_note(k, lg, c)?;
            let v = self.o_compare(k, cote, op, chemins, entier, vec![])?;
            let css = css! {
                "flex-direction" => "row", "align-items" => "center", "flex-shrink" => 1, "min-width" => 0, "padding-left" => 6,
                "padding-right" => 6,
            };
            let case = self.boite(v, css, &[])?;
            self.o_fond(k, case, j, css! { "border-radius" => 3, "border-width" => 1, "border-color" => LISERE })?;
            let v = self.o_ecrire(k, case, j)?;
            self.o_valeur(k, v, genre, c, &FORT, vec![])?;
            let v = self.o_compare(k, cote, contraire(op), chemins, entier, vec![])?;
            self.o_valeur(k, v, genre, c, &GRIS, vec![])?;
            if j == 0 {
                self.texte_fixe("|", lg, &GRIS, css! { "margin-left" => 4, "margin-right" => 4 })?;
            }
        }
        Ok(())
    }

    /// « i » de FM (aperçu du joueur au survol), 16 px, à gauche du nom
    fn o_info(&mut self, parent: i64, j: usize, css: Css) -> Result<()> {
        let base = css! { "width" => 16, "height" => 16, "margin-right" => 4, "align-self" => "center" };
        self.cellule(parent, INFO_JOUEUR.0, INFO_JOUEUR.1, &[("binding", COTES[j].nom, TYPE_PERSONNE)], fus(base, css))?;
        Ok(())
    }

    fn o_nom(&mut self, parent: i64, j: usize, classes: &[&str], css: Css) -> Result<()> {
        self.o_info(parent, j, vec![])?;
        self.texte_lie(&format!("{}.InitialSurname", COTES[j].nom), parent, classes, css)?;
        Ok(())
    }

    /// nom en blanc, trait à la couleur du club dessous : FM n'applique pas une couleur d'écriture branchée à un texte montré
    /// dès l'ouverture, et du blanc sur un club jaune ne se lit pas
    fn o_nom_club(&mut self, k: &Outils, parent: i64, j: usize, classes: &[&str], marge: f64) -> Result<()> {
        self.o_info(parent, j, vec![])?;
        let css = css! {
            "flex-direction" => "row", "align-items" => "center", "flex-shrink" => 1, "min-width" => 0, "padding-bottom" => 5,
            "margin-right" => marge,
        };
        let case = self.boite(parent, css, &[])?;
        let css = css! {
            "position" => "absolute", "left" => 0, "right" => 0, "bottom" => 0, "height" => 4, "border-radius" => 2, "border-width" => 1,
            "border-color" => LISERE,
        };
        self.o_setter(k, case, None, (FN_FOND, false), &format!("{V_CLUB}{j}"), css)?;
        let css = css! { "flex-shrink" => 1, "min-width" => 0, "color" => [1.0, 1.0, 1.0, 1.0] };
        self.texte_lie(&format!("{}.InitialSurname", COTES[j].nom), case, classes, css)?;
        Ok(())
    }

    /// titre, puis le nom de chaque joueur
    fn o_tete(&mut self, k: &Outils, tu: i64, titre: &str) -> Result<()> {
        self.texte_fixe(titre, tu, &STYLE_TITRE, css! { "flex-shrink" => 0, "margin-bottom" => 6 })?;
        let lg = self.rangee(tu, css! { "justify-content" => "space-between", "margin-bottom" => 6 })?;
        for j in 0..COTES.len() {
            let css = css! { "flex-direction" => "row", "align-items" => "center", "flex-shrink" => 1, "min-width" => 0 };
            let cote = self.boite(lg, css, &[])?;
            self.o_nom_club(k, cote, j, &FORT_LIGNE, 0.0)?;
        }
        Ok(())
    }

    // ---------- l'en-tête
    /// liste « autre joueur » de FM (mêmes choix), prise `monter` niveaux au-dessus ; texte None : celui de FM
    fn o_changer(&mut self, parent: i64, monter: usize, texte: Option<&str>, pred: impl Fn(&Modele, i64) -> bool) -> Result<()> {
        let quoi = || absent(format!("{ENTETE_FM} : liste des joueurs"));
        let (s, mut de) = self.trouver(ENTETE_FM, "liste des joueurs", pred)?;
        for _ in 0..monter {
            de = s.t.parent_de(de).ok_or_else(quoi)?;
        }
        let r = self.greffer(&s, de, parent, vec![])?;
        let tous = self.o.t.parcours(Some(r));
        for &x in &tous {
            if self.o.t.template_alias(x).is_empty() {
                regle_vide(&mut self.o.t, x);
            }
        }
        self.style(r, css! { "flex-shrink" => 0, "margin-left" => 12, "margin-right" => 12, "margin-bottom" => 0 })?;
        let Some(texte) = texte else { return Ok(()) };
        let mut fait = 0;
        for x in tous {
            if !self.o.t.template_alias(x).is_empty() {
                garder_classes(&mut self.o.t, x, |c| !c.starts_with("padding-"));
            }
            let reglages = self.o.t.elem(x).and_then(|e| e.get("m_SerializedDataOverride")).and_then(Value::as_list).unwrap_or(&[]);
            let rids: Vec<i64> = reglages.iter().filter_map(|o| va(o, &["m_SerializedData", "rid"])?.as_i64()).collect();
            for rid in rids {
                let Some(sd) = self.o.t.reference_mut(rid).and_then(|x| x.get_mut("data")) else { continue };
                if sd.get("TextBinding").is_some() {
                    sd.set("text", Value::from(texte));
                    sd.set("text_UxmlAttributeFlags", Value::Int(1));
                    sd.set("DebugDisplay", Value::from(texte));
                    poser(sd, &["TextBinding", "m_kind"], Value::Int(0));
                    poser(sd, &["TextBinding", "m_direct", "Path", "m_path"], Value::from(""));
                    fait += 1;
                }
            }
        }
        if fait == 1 { Ok(()) } else { Err(quoi()) }
    }

    /// photo | nom + Changer, club / âge / poste, quatre chiffres ; le 2e joueur en miroir
    fn o_cote(&mut self, k: &Outils, parent: i64, j: usize) -> Result<()> {
        let x = &COTES[j];
        let (sens, bout) = [("row", "flex-start"), ("row-reverse", "flex-end")][j];
        let equipe = format!("{}.team", x.nom);
        let maps = [("person", x.nom, TYPE_PERSONNE), ("player", x.nom, TYPE_PERSONNE), ("binding", x.nom, TYPE_PERSONNE), ("team", &equipe, EQUIPE)];
        let rm = self.remap(parent, &maps, fus(souple(), css! { "flex-direction" => sens, "align-items" => "center" }))?;
        let css = css! {
            "width" => PHOTO, "height" => PHOTO, "flex-shrink" => 0, "border-radius" => PHOTO / 2.0, "overflow" => "hidden",
            "align-items" => "center", "justify-content" => "center",
        };
        let cadre = self.boite(rm, css, &[&classe("carte")])?;
        self.o_fond(k, cadre, j, css! { "border-radius" => 9999, "border-width" => 1, "border-color" => LISERE })?;
        // photo, voile de survol et bouton découpés par le disque du dedans : rien ne dépasse sur le cercle
        let css = css! {
            "position" => "absolute", "left" => CERCLE, "top" => CERCLE, "right" => CERCLE, "bottom" => CERCLE, "border-radius" => 9999,
            "background-color" => SOMBRE, "overflow" => "hidden", "align-items" => "center", "justify-content" => "center",
        };
        let dedans = self.boite(cadre, css, &[])?;
        sans_clic(&mut self.o.t, dedans);
        self.q_photo(dedans, PHOTO - 2.0 * CERCLE)?;
        calque(&mut self.o, self.src, dedans, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
        let bouton = ["LeftPlayerPortraitButton", "RightPlayerPortraitButton"][j];
        let (s, b) = self.trouver(ENTETE_FM, "bouton de la photo", |t, r| t.nom(r) == bouton)?;
        let ev = s.t.sd(b).and_then(|d| d.get("Events")).cloned().ok_or_else(|| absent("bouton de la photo"))?;
        bouton_plein(&mut self.o, self.src, dedans, &format!("{PREFIXE_C}Fiche{}", ["G", "D"][j]), ev)?;

        let col = self.colonne(rm, fus(souple(), css! { "align-items" => bout, "margin-left" => 24, "margin-right" => 24 }))?;
        let bord = ["flex-start", "flex-end"][j];
        let lg = self.rangee(col, css! { "align-items" => "center", "justify-content" => bord })?;
        // « i » dans la marge de 24 px à gauche du nom, sans largeur propre : le nom ne bouge pas et garde sa place
        let b = self.boite(lg, css! { "width" => 0, "height" => 16, "flex-shrink" => 0 }, &[])?;
        self.o_info(b, j, css! { "position" => "absolute", "left" => -20, "top" => 0, "margin-right" => 0 })?;
        let classes = ["heading-xxl", "global-text-primary", "content-no-wrap", "content-ellipsis"];
        self.texte_lie("person.Name", lg, &classes, css! { "font-size" => 38, "flex-shrink" => 1, "min-width" => 0 })?;
        let changer = self.tx("Changer", "Change");
        if j == 0 {
            self.o_changer(lg, 0, Some(&changer), |t, r| t.nom(r) == "HasTeam")?;
        } else {
            self.o_changer(lg, 1, Some(&changer), |t, r| {
                t.template_alias(r).starts_with("dropdown-base") && a_classe(t, r, "padding-bottom-global-padding-small")
            })?;
        }

        let lg = self.rangee(col, css! { "align-items" => "center", "margin-top" => 2, "justify-content" => bord })?;
        self.q_logo(lg, 22.0)?;
        self.texte_lie("team.Name", lg, &BLANC_LIGNE, css! { "margin-left" => 8, "flex-shrink" => 1, "min-width" => 0 })?;
        self.texte_fixe(",", lg, &BLANC, css! { "margin-right" => 5 })?;
        self.texte_octets(RAPPORT, "player.Age", lg, &BLANC, css! { "flex-shrink" => 0 })?;
        self.texte_fixe(",", lg, &BLANC, css! { "margin-right" => 5 })?;
        self.texte_lie("person.PositionCombinedString", lg, &BLANC_LIGNE, css! { "flex-shrink" => 1, "min-width" => 0 })?;

        let css = css! {
            "margin-top" => 14, "justify-content" => "space-between", "width" => pct(100.0), "max-width" => 640, "align-self" => bout,
        };
        let lg = self.rangee(col, css)?;
        let mut infos = [
            (self.tx("Valeur", "Value"), "person.TransferValueRange.TransferValueRangeString"),
            (self.tx("Salaire", "Wage"), "person.FullContract.Wage.DisplayValue"),
            (self.tx("Contrat", "Contract"), "person.FullContract.EndDateDescription"),
            (self.tx("Pied", "Foot"), "person.Footedness.PreferredFootShortString"),
        ];
        if j == 1 {
            infos.reverse();
        }
        for (libelle, chemin) in infos {
            let c = self.colonne(lg, css! { "align-items" => bout, "flex-shrink" => 1, "min-width" => 0 })?;
            self.texte_fixe(&libelle, c, &GRIS, vec![])?;
            let classes = ["body-md-strong", "global-text-primary", "content-no-wrap", "content-ellipsis"];
            self.texte_lie(chemin, c, &classes, css! { "margin-top" => 2 })?;
        }
        Ok(())
    }

    fn o_entete(&mut self, k: &Outils, page: i64) -> Result<()> {
        let css = css! {
            "height" => ENTETE, "min-height" => ENTETE_MIN, "flex-shrink" => 1, "padding" => 0, "margin-bottom" => ECART, "overflow" => "hidden",
        };
        let tu = self.tuile(page, css)?;
        for (j, sens) in [GAUCHE_A_DROITE, DROITE_A_GAUCHE].into_iter().enumerate() {
            let css = css! { "top" => 0, "bottom" => 0, "width" => pct(PART_FONDU) };
            let bord = vec![(["left", "right"][j], Value::from(0))];
            self.q_degrade(tu, &format!("{V_CLUB}{j}"), sens, (FONDU, 0.0), fus(css, bord))?;
        }
        let css = css! { "flex-direction" => "row", "align-items" => "center", "padding-left" => 28, "padding-right" => 28 };
        let corps = self.boite(tu, fus(pleine(), css), &[])?;
        self.o_cote(k, corps, 0)?;
        let css = css! {
            "font-size" => 50, "color" => [1.0, 1.0, 1.0, 0.65], "flex-shrink" => 0, "margin-left" => 20, "margin-right" => 20,
        };
        self.texte_fixe("VS", corps, &["heading-xxl"], css)?;
        let droite = self.boite(corps, colonne(), &[])?;
        let css = css! { "flex-direction" => "row", "align-items" => "center" };
        let v = self.hi_si(droite, COTES[1].nom, false, fus(souple(), css))?;
        self.o_cote(k, v, 1)?;
        let css = css! { "align-items" => "flex-end", "justify-content" => "center" };
        let v = self.hi_si(droite, COTES[1].nom, true, fus(souple(), css))?;
        self.o_changer(v, 1, None, |t, r| {
            let haut = |n: usize| (0..n).try_fold(r, |x, _| t.parent_de(x)).map(|x| t.nom(x)).unwrap_or_default();
            t.template_alias(r).starts_with("dropdown-base") && haut(3) == "right-empty" && haut(5) == "RightPlayerSelected"
        })
    }

    // ---------- la pizza
    /// cercle à la couleur du club j, de diamètre = valeur (moins = mieux : l'inverse), centré dans `parent`
    fn o_disque(&mut self, k: &Outils, parent: i64, chemin: &str, maximum: f64, j: usize, moins: bool) -> Result<()> {
        let b = self.boite(parent, centre(), &[])?;
        let clip = copie(&mut self.o.t, &k.mb.echelle, b, None, false, false)?;
        regler_echelle(&mut self.o.t, clip, chemin, D / maximum)?;
        if moins {
            // FM : min + (max - min) x valeur
            let mut args = args_de(&self.o.t, clip, "BindFunction")?;
            for (a, v) in args.iter_mut().filter(|a| a.0 == T_SINGLE).zip([D, D - D / maximum]) {
                a.1 = (v as f32).to_le_bytes().to_vec();
            }
            poser_args(&mut self.o.t, clip, "BindFunction", &args);
        }
        let css = css! {
            "width" => 0, "height" => 0, "min-width" => 0, "min-height" => 0, "flex-shrink" => 0, "max-width" => D, "max-height" => D,
        };
        self.style(clip, css)?;
        self.o_fond(k, clip, j, css! { "border-radius" => 9999, "border-width" => 1, "border-color" => LISERE })
    }

    /// une part de tarte : moitié droite d'un carré tourné, puis moitié gauche d'un second ; rend le cadre où poser les
    /// disques (centré comme la pizza)
    fn o_coin(&mut self, pv: i64, angle: f64, ouverture: f64) -> Result<i64> {
        let c = D + 4.0;
        // arrondi = découpe par masque, la seule qui suit une rotation
        let moitie = |x: f64| css! {
            "position" => "absolute", "left" => x, "top" => 0, "width" => c / 2.0, "height" => c, "overflow" => "hidden", "border-radius" => 1,
        };
        let entier = |x: f64| css! { "position" => "absolute", "left" => x, "top" => 0, "width" => c, "height" => c };
        let a = self.boite(pv, vec![], &[])?;
        regle_ex(&mut self.o.f, &mut self.o.t, a, &carre(c), Some(angle), None)?;
        let d = self.boite(a, moitie(c / 2.0), &[])?;
        let b = self.boite(d, vec![], &[])?;
        regle_ex(&mut self.o.f, &mut self.o.t, b, &entier(-c / 2.0), Some(ouverture), None)?;
        let g = self.boite(b, moitie(0.0), &[])?;
        let cadre = self.boite(g, entier(0.0), &[])?;
        for r in [a, d, b, g, cadre] {
            sans_clic(&mut self.o.t, r);
        }
        Ok(cadre)
    }

    /// côtés des parts et centre, de la couleur de la tuile
    fn o_separations(&mut self, pv: i64, n: usize) -> Result<()> {
        stats90::pizza::separations(&mut self.o.t, &mut self.o.f, pv, D, n, 0.0)?;
        let css = fus(carre(CENTRE), rond(CENTRE / 2.0));
        calque(&mut self.o, self.src, pv, "", css, &[CLASSE_FOND])?;
        Ok(())
    }

    /// la pizza des deux joueurs, un anneau de couleur par thème
    fn o_dessin(&mut self, k: &Outils, parent: i64, themes: &[Theme]) -> Result<()> {
        let stats: Vec<&str> = themes.iter().flat_map(|x| x.2).copied().collect();
        let n = stats.len();
        let pv = copie(&mut self.o.t, &k.mb.variables, parent, None, false, false)?;
        self.style(pv, css! { "width" => GRAPHE.0, "height" => GRAPHE.1 })?;
        let mut vars = Vec::new();
        for b in REPERES {
            let d = D * b;
            let css = css! { "border-width" => 1, "border-color" => [1.0, 1.0, 1.0, 0.12], "border-radius" => d / 2.0 };
            self.boite(pv, fus(carre(d), css), &[])?;
        }
        for (i, cle) in stats.iter().enumerate() {
            let (donnee, libelle, genre, maximum, moins) = stat_c(cle);
            let entier = genre == Entier;
            let chemins = COTES.each_ref().map(|x| format!("{}.{donnee}{FIN}", x.nom));
            let c = [chemins[0].as_str(), chemins[1].as_str()];
            let coin = self.o_coin(pv, i as f64 * 360.0 / n as f64, 360.0 / n as f64)?;
            for j in 0..2 {
                self.o_disque(k, coin, c[j], maximum, j, moins)?;
            }
            let borne = format!("{VAR_MAX}{i}");
            if !moins {
                vars.push(var(&borne, &donnee_max(maximum, entier)));
            }
            // la plus petite des deux parts devant (moins = mieux : celle de la plus grande valeur)
            for (j, op) in (if moins { [SUP_EGAL, INF] } else { [INF_EGAL, SUP] }).into_iter().enumerate() {
                let v = self.o_compare(k, coin, op, c, entier, centre())?;
                self.o_disque(k, v, c[j], maximum, j, moins)?;
                if !moins {
                    let plein = self.o_compare(k, v, SUP_EGAL, [c[j], &borne], entier, centre())?;
                    self.o_disque(k, plein, c[1 - j], maximum, 1 - j, moins)?;
                }
            }
            let libelle = match *cle {
                "prog" => traduit("Passes prog."),
                "perte" => traduit("Ballons perdus"),
                _ => libelle,
            };
            self.o_etiquette(k, pv, (i as f64 + 0.5) * 360.0 / n as f64, &libelle, genre, c, moins)?;
        }
        self.o_separations(pv, n)?;
        let mut debut = 0;
        for (i, (_, genre, cles)) in themes.iter().enumerate() {
            let nom = format!("{VAR_THEME}{i}");
            let part = cles.len() as f64 / n as f64 - 2.0 * ANNEAU.2 / 360.0;
            vars.push(var(&nom, &format!("Int|{}|", (ECHELLE_ARC as f64 * part).round())));
            let g = jauge_pleine(&mut self.o.t, &k.mb.jauge, pv)?;
            let mut args = args_de(&self.o.t, g, "BindFunction")?;
            args.iter_mut().filter(|a| a.0 == T_CHEMIN).for_each(|a| a.1 = chemin_arg(&nom));
            poser_args(&mut self.o.t, g, "BindFunction", &args);
            poser_classes(&mut self.o.t, g, &[&theme_c(*genre)]);
            let angle = debut as f64 * 360.0 / n as f64 + ANNEAU.2;
            regle_ex(&mut self.o.f, &mut self.o.t, g, &carre(ANNEAU.0), Some(angle), None)?;
            debut += cles.len();
        }
        sd_set(&mut self.o.t, pv, "ValueVariables", Value::List(vars));
        sd_set(&mut self.o.t, pv, "ValueVariables_UxmlAttributeFlags", Value::Int(1));
        if self.o.t.sd(pv).is_some_and(|d| d.get("ReferenceVariables").is_some()) {
            sd_set(&mut self.o.t, pv, "ReferenceVariables", Value::List(vec![]));
        }
        Ok(())
    }

    /// nom de la stat et les deux valeurs, au milieu de sa part (`degres`), du côté extérieur
    #[allow(clippy::too_many_arguments)]
    fn o_etiquette(&mut self, k: &Outils, pv: i64, degres: f64, libelle: &str, genre: Genre, chemins: [&str; 2], moins: bool) -> Result<()> {
        let (rx, ry, large, haut, sortie) = ETIQUETTE;
        let (sin, cos) = degres.to_radians().sin_cos();
        let axe = sin.abs() < 0.2; // en haut ou en bas
        let sens = if sin > 0.0 { 1.0 } else { -1.0 };
        let x = GRAPHE.0 / 2.0 + sens * 8.0 + if axe { 0.0 } else { rx * sin };
        let y = GRAPHE.1 / 2.0 - ry * cos - if axe { sortie * cos.signum() } else { 0.0 };
        let css = css! {
            "position" => "absolute", "left" => if sens > 0.0 { x } else { x - large }, "top" => y - haut / 2.0, "width" => large,
            "height" => haut, "flex-direction" => "column", "justify-content" => "center",
            "align-items" => if sens > 0.0 { "flex-start" } else { "flex-end" },
        };
        let b = self.boite(pv, css, &[])?;
        let lg = self.boite(b, css! { "flex-direction" => "row", "align-items" => "center", "flex-shrink" => 0 }, &[])?;
        self.texte_fixe(libelle, lg, &["body-sm", "global-text-primary", "content-no-wrap"], css! { "flex-shrink" => 0 })?;
        if moins {
            self.o_fleche(lg, 4.0)?;
        }
        self.o_paire(k, b, genre, chemins, moins)
    }

    // ---------- le polygone
    /// carré dont la largeur suit l'axe n et la hauteur l'axe n + 1 (tourner, étirer, tourner)
    fn o_repere(&mut self, parent: i64, n: usize, d: f64) -> Result<i64> {
        let cote = COTE * d;
        let a = self.boite(parent, vec![], &[])?;
        regle_ex(&mut self.o.f, &mut self.o.t, a, &carre(2.0 * cote), Some(45.0 * n as f64 - 67.5), None)?;
        let (sin, cos) = 22.5f64.to_radians().sin_cos();
        self.echelle(a, cos * 2f64.sqrt(), sin * 2f64.sqrt())?;
        let b = self.boite(a, vec![], &[])?;
        regle_ex(&mut self.o.f, &mut self.o.t, b, &plein(), Some(-45.0), None)?;
        self.boite(b, css! { "position" => "absolute", "left" => cote, "top" => cote, "width" => cote, "height" => cote }, &[])
    }

    /// bande centrée, tournée vers l'axe n : son haut est au bout de l'axe
    fn o_axe(&mut self, parent: i64, n: usize, large: f64, haut: f64) -> Result<i64> {
        let a = self.boite(parent, vec![], &[])?;
        regle_ex(&mut self.o.f, &mut self.o.t, a, &au_milieu(large, haut), Some(45.0 * n as f64), None)?;
        Ok(a)
    }

    /// toile puis un polygone par joueur (chemin, variable de sa couleur), au centre de `pv` ; d : diamètre ;
    /// `contour` (fiche joueur) : image du trait, posée en clair par-dessus, et axes devant ; sans : points aux sommets
    pub(super) fn o_toile(&mut self, k: &Outils, pv: i64, d: f64, axes: &[&str; 8], joueurs: &[(&str, &str)], contour: Option<i64>) -> Result<()> {
        let coin = || css! { "position" => "absolute", "left" => 0, "top" => 0 };
        let image = |teinte: Css| fus(css! { "background-image-objet" => crate::triangle::fond(k.image) }, teinte);
        for (part, couleur) in [(20.0, GRILLE), (10.0, GRILLE_DEMI)] {
            for n in 0..8 {
                let r = self.o_repere(pv, n, d)?;
                let css = image(css! { "width" => pct(part), "height" => pct(part), "tint" => couleur });
                self.boite(r, fus(coin(), css), &[])?;
            }
        }
        let axes_toile = |p: &mut Self| -> Result<()> {
            for n in 0..8 {
                let a = p.o_axe(pv, n, 1.0, d)?;
                p.boite(a, fus(coin(), css! { "width" => 1, "height" => pct(50.0), "background-color" => GRILLE_AXE }), &[])?;
            }
            Ok(())
        };
        if contour.is_none() {
            axes_toile(self)?;
        }
        for (joueur, club) in joueurs {
            let valeur = |n: usize| (T_CHEMIN.to_vec(), chemin_arg(&format!("{}{FIN}", axe_de(joueur, axes, n))));
            for n in 0..8 {
                let r = self.o_repere(pv, n, d)?;
                let h = self.o_lier(k, r, None, FN_HAUTEUR_POLY, &[valeur(n + 1)], fus(coin(), css! { "width" => pct(100.0) }))?;
                let args = [valeur(n), (T_INT.to_vec(), vec![0; 4]), (T_BOOL.to_vec(), vec![1])];
                let l = self.o_lier(k, h, None, FN_LARGEUR_POLY, &args, fus(coin(), css! { "height" => pct(100.0) }))?;
                self.o_setter(k, l, None, (FN_TEINTE, false), club, fus(plein(), image(vec![])))?;
                if let Some(i) = contour {
                    let css = css! { "background-image-objet" => crate::triangle::fond(i), "tint" => CONTOUR };
                    self.boite(l, fus(plein(), css), &[])?;
                }
            }
            for n in 0..if contour.is_none() { 8 } else { 0 } {
                let a = self.o_axe(pv, n, POINT, COTE * d)?;
                let css = css! { "position" => "absolute", "left" => 0, "right" => 0, "bottom" => pct(50.0) };
                let h = self.o_lier(k, a, None, FN_HAUTEUR_POLY, &[valeur(n)], css)?;
                let css = css! { "position" => "absolute", "left" => 0, "top" => -POINT / 2.0, "width" => POINT, "height" => POINT };
                self.o_setter(k, h, None, (FN_FOND, false), club, fus(css, rond(POINT / 2.0)))?;
            }
        }
        if contour.is_some() {
            axes_toile(self)?; // devant : cache la jointure entre deux triangles
        }
        sans_souris(&mut self.o.t, pv);
        Ok(())
    }

    /// les 8 axes d'attributs des deux joueurs, l'un sur l'autre
    fn o_polygone(&mut self, k: &Outils, parent: i64, axes: &[&str; 8]) -> Result<()> {
        let pv = self.boite(parent, css! { "width" => GRAPHE.0, "height" => GRAPHE.1 }, &[])?;
        let clubs = [0, 1].map(|j| format!("{V_CLUB}{j}"));
        self.o_toile(k, pv, D, axes, &[(COTES[0].nom, &clubs[0]), (COTES[1].nom, &clubs[1])], None)?;
        let donnee = |j: usize, n: usize| axe_de(COTES[j].nom, axes, n);
        for n in 0..8 {
            let (rx, ry, large, haut, _) = ETIQUETTE;
            let (sin, cos) = (45.0 * n as f64).to_radians().sin_cos();
            let sens = if sin.abs() < 0.2 { 0.0 } else { sin.signum() };
            let css = css! {
                "position" => "absolute", "left" => GRAPHE.0 / 2.0 + rx * sin + (sens - 1.0) * large / 2.0,
                "top" => GRAPHE.1 / 2.0 - ry * cos - haut / 2.0, "width" => large, "height" => haut, "flex-direction" => "column",
                "justify-content" => "center",
                "align-items" => if sens == 0.0 { "center" } else if sens > 0.0 { "flex-start" } else { "flex-end" },
            };
            let b = self.boite(pv, css, &[])?;
            let classes = ["body-sm", "global-text-primary", "content-no-wrap"];
            self.texte_lie(&format!("{}.DisplayValue", donnee(0, n)), b, &classes, css! { "flex-shrink" => 0 })?;
            // Entier : liaison directe, FM l'écrit sans virgule (« [%fraction#1] » ne marche pas ici)
            let c = [0, 1].map(|j| format!("{}{FIN}", donnee(j, n)));
            self.o_paire(k, b, Entier, [&c[0], &c[1]], false)?;
        }
        sans_souris(&mut self.o.t, pv);
        Ok(())
    }

    /// boutons Pizza | Polygone : ceux des postes (`modele`), réduits à deux
    fn o_choix_vue(&mut self, modele: i64, parent: i64) -> Result<()> {
        let groupe = self.cherche(Some(modele), "boutons de poste", |t, r| typ(t, r).ends_with("ButtonGroup"))?;
        let g = self.o.t.cloner(groupe, parent, Some(1))?;
        for cle in ["SelectionBinding", "CurrentSelectedIdBinding"] {
            if let Some(sd) = self.o.t.sd_mut(g) {
                poser(sd, &[cle, "m_path"], Value::from(V_VUE));
            }
        }
        let boutons = self.o.t.enfants(g);
        for (i, b) in boutons.into_iter().enumerate() {
            let texte = match i {
                0 => "Pizza".to_string(),
                1 => self.tx("Polygone", "Polygon"),
                _ => {
                    self.o.t.retirer(b);
                    continue;
                }
            };
            let x = self.cherche(Some(b), "texte du bouton", |t, r| typ(t, r).ends_with("SIText"))?;
            for cle in ["text", "DebugDisplay"] {
                sd_set(&mut self.o.t, x, cle, Value::from(texte.as_str()));
            }
        }
        self.style(g, css! { "margin-right" => 14 })
    }

    /// la page et la rangée des boutons de poste (départ sur le poste du 1er joueur) ; en Moneyball, pas de poste
    fn o_postes(&mut self, k: &Outils, parent: i64) -> Result<(i64, Option<i64>)> {
        if k.moneyball {
            return Ok((self.boite(parent, vec![], &[])?, None));
        }
        let g = geo(D, D, D, 0.0, 0.0);
        let c = Ctx { g, sujet: format!("{}.", COTES[0].nom), src: &k.mb, moderne: false, nue: true };
        pizza_postes(&c, &mut self.o.t, &mut self.o.f, parent, None, 0, 1.0, false, Liste::Non)?;
        let support = *self.o.t.enfants(parent).last().ok_or_else(|| absent("postes"))?;
        let &[boutons, plot, genres] = self.o.t.enfants(support).as_slice() else { return Err(absent("postes")) };
        self.o.t.retirer(genres);
        self.o.t.retirer(plot);
        Ok((support, Some(boutons)))
    }

    /// deux grandeurs selon la fenêtre (1080p, plus grand) ; `o_echelles` règle les facteurs, taille par taille
    fn o_poser_pizza(&mut self, k: &Outils, tu: i64, boutons: Option<i64>) -> Result<()> {
        let lg = self.rangee(tu, css! { "align-items" => "center" })?;
        let b = self.boite(lg, css! { "flex-grow" => 1 }, &[])?;
        self.texte_fixe(&traduit("Profil complet"), b, &STYLE_TITRE, vec![])?;
        for (j, marge) in [14.0, 0.0].into_iter().enumerate() {
            self.o_nom_club(k, lg, j, &["body-sm-strong"], marge)?;
        }
        let Some(boutons) = boutons else {
            self.o_ligne_saison(k, tu)?; // hors Moneyball, la saison a sa colonne
            return self.o_deux_grandeurs(k, tu, "Pizza");
        };
        self.o_choix_vue(boutons, lg)?;
        let choix = self.o_aiguillage(tu, V_VUE)?;
        for vue in VUES {
            self.o_deux_grandeurs(k, choix, vue)?;
        }
        Ok(())
    }

    fn o_deux_grandeurs(&mut self, k: &Outils, parent: i64, vue: &str) -> Result<()> {
        let sw = self.o_aiguillage(parent, GRANDE_FENETRE)?;
        let mut premier = None;
        for i in 0..2 {
            let case = self.boite(sw, fus(souple(), css! { "align-items" => "center", "justify-content" => "center" }), &[])?;
            let cadre = self.boite_en(case, css! { "flex-shrink" => 0 }, &[], &format!("{PREFIXE_C}{vue}{i}"), None)?;
            if let Some(dessin) = premier {
                self.o.t.cloner(dessin, cadre, None)?;
                continue;
            }
            let dessin = self.o_aiguillage(cadre, GARDIEN)?;
            for g in 0..2 {
                if vue == VUES[0] { self.o_dessin(k, dessin, PIZZAS[g])? } else { self.o_polygone(k, dessin, &AXES[g])? }
            }
            premier = Some(dessin);
        }
        Ok(())
    }

    fn o_ligne_saison(&mut self, k: &Outils, tu: i64) -> Result<()> {
        let maps = COTES.each_ref().map(|x| format!("{}.SeasonStatsCombinedRow", x.nom));
        let css = css! { "flex-direction" => "row", "align-self" => "stretch", "flex-shrink" => 0, "margin-top" => 4 };
        let rm = self.remap(tu, &[("saison0", &maps[0], SAISON_FM), ("saison1", &maps[1], SAISON_FM)], css)?;
        let titres = [
            self.tx("Note moyenne", "Average rating"),
            self.tx("Matchs", "Appearances"),
            traduit("Minutes"),
            self.tx("Homme du match", "Player of the match"),
            self.tx("Cartons jaunes", "Yellow cards"),
        ];
        for (i, ((genre, donnee), titre)) in LIGNE_SAISON.into_iter().zip(titres).enumerate() {
            let trait_ = if i > 0 { css! { "border-left-width" => 1, "border-left-color" => PISTE } } else { vec![] };
            let css = css! { "flex-direction" => "column", "align-items" => "center" };
            let c = self.boite(rm, fus(fus(souple(), css), trait_), &[])?;
            self.texte_fixe(&titre, c, &GRIS_LIGNE, css! { "max-width" => pct(100.0) })?;
            let chemins = [0, 1].map(|j| match donnee.strip_prefix("saison.") {
                Some(x) => format!("saison{j}.{x}"),
                None => format!("{}.{donnee}", COTES[j].nom),
            });
            self.o_paire(k, c, genre, [&chemins[0], &chemins[1]], donnee.ends_with("YellowCards"))?;
        }
        Ok(())
    }

    /// mode Moneyball : stats face à face, un titre de couleur par thème ; les noms à côté du premier
    fn o_liste(&mut self, k: &Outils, tu: i64, themes: &[Theme]) -> Result<()> {
        for (i, (titre, genre, cles)) in themes.iter().enumerate() {
            let css = css! {
                "flex-direction" => "row", "align-items" => "center", "align-self" => "stretch", "flex-shrink" => 0,
                "margin-top" => if i > 0 { 6 } else { 0 }, "margin-bottom" => 2,
            };
            let lg = self.boite(tu, css, &[])?;
            for (j, bord) in ["flex-start", "flex-end"].into_iter().enumerate() {
                let css = css! { "flex-direction" => "row", "align-items" => "center", "justify-content" => bord };
                let c = self.boite(lg, fus(souple(), css), &[])?;
                if i == 0 {
                    self.o_nom_club(k, c, j, &FORT_LIGNE, 0.0)?;
                }
                if j == 0 {
                    let css = css! {
                        "color" => rgba(GENRES[*genre].1, 1.0), "flex-shrink" => 0, "margin-left" => 8, "margin-right" => 8,
                    };
                    self.texte_fixe(&traduit(titre).to_uppercase(), lg, &FORT, css)?;
                }
            }
            for cle in *cles {
                let (donnee, libelle, genre, maximum, moins) = stat_c(cle);
                let c = COTES.each_ref().map(|x| format!("{}.{donnee}{FIN}", x.nom));
                let c = [c[0].as_str(), c[1].as_str()];
                self.o_duel(k, tu, Duel { genre, libelle: &libelle, maximum, moins, rogne: moins }, c, c)?;
            }
        }
        Ok(())
    }

    fn o_echelles(&mut self, racine: i64, facteurs: [f64; 2], vue: &str) -> Result<()> {
        let (large, haut) = GRAPHE;
        for (i, z) in facteurs.into_iter().enumerate() {
            let cadre = self.du_nom(Some(racine), &format!("{PREFIXE_C}{vue}{i}"))?;
            self.style(cadre, css! { "width" => large * z, "height" => haut * z })?;
            let pizza = *self.o.t.enfants(cadre).first().ok_or_else(|| absent("pizza"))?;
            let css = css! {
                "position" => "absolute", "left" => large * (z - 1.0) / 2.0, "top" => haut * (z - 1.0) / 2.0, "width" => large, "height" => haut,
            };
            regle_ex(&mut self.o.f, &mut self.o.t, pizza, &css, None, Some(z))?;
        }
        Ok(())
    }

    // ---------- le bas
    fn o_rapport(&mut self, tu: i64, j: usize) -> Result<()> {
        let lg = self.rangee(tu, css! { "margin-bottom" => 6 })?;
        let texte = self.tx("Rapport", "Report");
        self.texte_fixe(&texte, lg, &STYLE_TITRE, css! { "margin-right" => 8 })?;
        self.o_nom(lg, j, &STYLE_TITRE, vec![])?;
        let lg = self.w_ligne(tu, vec![])?;
        for (titre, couleur, liste, donnee) in [
            (self.tx("Points forts", "Strengths"), VERT, "pros-list", "ProsList"),
            (self.tx("Points faibles", "Weaknesses"), ROUGE, "const-list", "ConsList"),
        ] {
            let c = self.colonne(lg, fus(pleine(), css! { "margin-right" => 10 }))?;
            self.texte_fixe(&titre, c, &FORT, css! { "color" => couleur, "margin-bottom" => 2, "flex-shrink" => 0 })?;
            let x = self.nomme(RAPPORT_FM, liste, c, vec![])?;
            regle_vide(&mut self.o.t, x);
            self.style(x, pleine())?;
            if let Some(sd) = self.o.t.sd_mut(x) {
                let chemin = format!("{}.{RAPPORT_JOUEUR}.ScoutedProConsList.{donnee}", COTES[j].nom);
                poser(sd, &["Binding", "m_direct", "Path", "m_path"], Value::from(chemin.as_str()));
            }
        }
        Ok(())
    }

    fn o_niveau(&mut self, tu: i64) -> Result<()> {
        let titre = self.tx("Niveau selon le staff", "Ability according to staff");
        self.texte_fixe(&titre, tu, &STYLE_TITRE, css! { "margin-bottom" => 6 })?;
        for (libelle, donnee) in [
            (self.tx("Niveau actuel", "Current ability"), "ScoutedCurrentAbilityInfo"),
            (self.tx("Potentiel", "Potential"), "ScoutedPotentialAbilityInfo"),
        ] {
            let lg = self.w_ligne(tu, css! { "align-items" => "center", "justify-content" => "center" })?;
            for (j, x) in COTES.iter().enumerate() {
                let css = css! { "flex-direction" => "row", "justify-content" => ["flex-end", "flex-start"][j] };
                let c = self.boite(lg, fus(souple(), css), &[])?;
                let rm = self.nomme(RAPPORT_FM, "RightPlayerStarRangeRemapper", c, vec![])?;
                let chemin = format!("{}.{RAPPORT_JOUEUR}.{donnee}.StarRange", x.nom);
                sd_set(&mut self.o.t, rm, "Mappings", Value::List(vec![mapping("starrating", &chemin, ETOILES)]));
                if j == 0 {
                    self.texte_fixe(&libelle, lg, &BLANC, css! { "width" => 150, "text-align" => "middle-center", "flex-shrink" => 0 })?;
                }
            }
        }
        Ok(())
    }

    // ---------- la page
    fn o_page(&mut self, k: &Outils, nom: &str) -> Result<()> {
        let contenu = self.du_nom(None, "OnThePitchComparisonTopBlock")?;
        let cadre = self.o.t.parent_de(contenu).ok_or_else(|| absent(PAGE))?;
        if self.o.t.enfants(cadre).len() != 2 {
            return Err(absent(format!("{PAGE} : parties de la page")));
        }
        self.o.t.retirer(contenu);
        let corps = self.o.t.enfants(cadre)[0];
        let racine = self.hi_racine()?;
        regles_effets(&mut self.o, racine, "")?;
        self.o_regles()?;

        let (page, boutons) = self.o_postes(k, cadre)?;
        self.hi_nommer(page, nom);
        regle_vide(&mut self.o.t, page);
        self.style(page, colonne())?;
        self.o_entete(k, page)?;
        self.o.t.deplacer(corps, page, None)?;
        self.style(corps, css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-height" => CONTENU_MIN })?;
        let r = self.du_nom(Some(corps), "HasData")?;
        garder_classes(&mut self.o.t, r, |c| !c.starts_with("siblock"));
        let r = self.du_nom(Some(corps), "NoData")?;
        garder_classes(&mut self.o.t, r, |c| !c.starts_with("siblock") && !c.starts_with("border-"));
        self.habiller(r, fus(souple(), css! { "margin-bottom" => 0 }))?;

        // rangée des onglets de FM + les postes (Vue d'ensemble seulement)
        let rangee = self.du_nom(Some(corps), "TabButtonsRow")?;
        garder_classes(&mut self.o.t, rangee, |c| !c.starts_with("margin-bottom"));
        self.style(rangee, css! { "margin-bottom" => ECART, "flex-shrink" => 0 })?;
        let droite = self.boite(rangee, css! { "flex-direction" => "row", "align-items" => "center", "flex-shrink" => 0 }, &[])?;
        let v = self.si_entier(droite, "tab", OP_EGAL, 0)?;
        let options = self.du_nom(Some(rangee), "AttributesTabOptions")?;
        self.o.t.deplacer(options, droite, None)?;
        let lg = self.rangee(v, css! { "align-items" => "center" })?;
        let texte = if k.moneyball {
            self.tx("Par 90 minutes, saison en cours", "Per 90 minutes, current season")
        } else {
            self.tx("Attributs du poste", "Position attributes")
        };
        self.texte_fixe(&texte, lg, &GRIS, css! { "margin-right" => 10 })?;
        if let Some(boutons) = boutons {
            self.o.t.deplacer(boutons, lg, None)?;
            regle_vide(&mut self.o.t, boutons);
            self.style(boutons, css! { "flex-direction" => "row", "flex-shrink" => 0 })?;
            boutons_modernes(&mut self.o.t, &mut self.o.f, Some(boutons), CLASSE_BOUTON, ("--uipicker-comparaison-bouton", VERSION_C as f64))?;
        }

        let onglets = self.du_nom(Some(corps), "TabsContent")?;
        let cases = self.o.t.enfants(onglets);
        let noms: Vec<String> = cases.iter().map(|&c| self.o.t.nom(c).to_string()).collect();
        if noms != ["Overview", "Attributes", "Statistics", "PositionsRoles", "Report"] {
            return Err(absent(format!("{PAGE} : les cinq onglets")));
        }
        let css = || fus(souple(), css! { "width" => pct(100.0), "flex-direction" => "column" });
        self.style(onglets, css())?;
        for (i, &c) in cases.iter().enumerate() {
            self.style(c, fus(css(), css! { "overflow" => "hidden" }))?;
            if i > 0 {
                // écrans de FM (et du mode Moneyball) tels quels, dans une tuile
                self.habiller(c, fus(souple(), css! { "margin-bottom" => 0, "padding" => MARGE }))?;
            }
        }
        vider(&mut self.o.t, cases[0]);
        self.o_ensemble(k, cases[0], boutons)?;
        let tailles = self.o_tailles(page, k.moneyball)?;
        self.o_regleur(k, tailles)
    }

    /// deux colonnes, une seule construite : joueur de champ, gardien
    fn o_selon_poste(&mut self, parent: i64) -> Result<[i64; 2]> {
        let sw = self.o_aiguillage(parent, GARDIEN)?;
        self.style(sw, colonne())?;
        Ok([self.boite(sw, colonne(), &[])?, self.boite(sw, colonne(), &[])?])
    }

    fn o_trois(&mut self, parent: i64, colonnes: [f64; 3], css: Css) -> Result<[i64; 3]> {
        let lg = self.boite(parent, fus(css, css! { "flex-direction" => "row", "align-self" => "stretch" }), &[])?;
        let mut tuiles = [0; 3];
        for (i, tu) in tuiles.iter_mut().enumerate() {
            let css = css! {
                "margin-bottom" => 0, "padding" => MARGE, "overflow" => "hidden", "flex-grow" => colonnes[i],
                "margin-left" => if i > 0 { ECART } else { 0.0 },
            };
            *tu = self.tuile(lg, fus(souple(), css))?;
        }
        Ok(tuiles)
    }

    fn o_ensemble(&mut self, k: &Outils, vue: i64, boutons: Option<i64>) -> Result<()> {
        let [gauche, milieu, droite] = self.o_trois(vue, COLONNES, souple())?;
        self.o_poser_pizza(k, milieu, boutons)?;
        if k.moneyball {
            for (tu, listes) in [gauche, droite].into_iter().zip(LISTES) {
                for (col, themes) in self.o_selon_poste(tu)?.into_iter().zip(listes) {
                    self.o_liste(k, col, themes)?;
                }
            }
        } else {
            self.o_attributs(k, gauche)?;
            self.o_saison(k, droite)?;
        }

        let css = css! { "height" => BAS + ECART, "flex-shrink" => 0, "flex-direction" => "column" };
        let v = self.hi_si(vue, GRANDE_FENETRE, false, css)?;
        let [gauche, milieu, droite] = self.o_trois(v, COLONNES_BAS, css! { "height" => BAS, "margin-top" => ECART })?;
        self.o_rapport(gauche, 0)?;
        self.o_niveau(milieu)?;
        self.o_rapport(droite, 1)
    }

    fn o_attributs(&mut self, k: &Outils, tu: i64) -> Result<()> {
        let titre = self.tx("Attributs", "Attributes");
        self.o_tete(k, tu, &titre)?;
        let noms = COTES.each_ref().map(|x| x.nom);
        let sw = self.o_aiguillage(tu, VAR_POSTE)?;
        self.style(sw, colonne())?;
        let titres = [self.tx("Physique", "Physical"), self.tx("Mental", "Mental"), self.tx("Technique", "Technical")];
        for groupes in PAR_POSTE {
            let col = self.boite(sw, colonne(), &[])?;
            for (titre, cles) in titres.iter().zip(groupes) {
                let css = css! { "flex-shrink" => 0, "margin-top" => 2, "text-align" => "middle-center" };
                self.texte_fixe(titre, col, &GRIS_LIGNE, css)?;
                for cle in cles {
                    let &(_, fr, en) = ATTRIBUTS.iter().find(|x| x.0 == *cle).ok_or_else(|| absent(cle))?;
                    let c = noms.map(|x| format!("{x}.Attribute{cle}.AttributeMinValue"));
                    let v = noms.map(|x| format!("{x}.Attribute{cle}.PropertyValue"));
                    let libelle = self.tx(fr, en);
                    let l = Duel { genre: Entier, libelle: &libelle, maximum: 20.0, moins: false, rogne: false };
                    self.o_duel(k, col, l, [&c[0], &c[1]], [&v[0], &v[1]])?;
                }
            }
        }
        Ok(())
    }

    fn o_saison(&mut self, k: &Outils, tu: i64) -> Result<()> {
        let titre = self.tx("Statistiques de la saison", "Season stats");
        self.o_tete(k, tu, &titre)?;
        let noms = COTES.each_ref().map(|x| x.nom);
        let maps = noms.map(|x| format!("{x}.SeasonStatsCombinedRow"));
        let rm = self.remap(tu, &[("saison0", &maps[0], SAISON_FM), ("saison1", &maps[1], SAISON_FM)], colonne())?;
        for (gardien, col) in self.o_selon_poste(rm)?.into_iter().enumerate() {
            let gardien = gardien == 1;
            let par_90: &[Ligne] = if gardien { &PAR_90_GARDIEN } else { &PAR_90 };
            let saison = SAISON.iter().filter(|x| !gardien || !["Goals", "Assists"].contains(&x.1)).map(|x| (x, true));
            for (&(genre, cle, fr, en, maximum), totale) in saison.chain(par_90.iter().map(|x| (x, false))) {
                let c = if totale { ["saison0", "saison1"].map(|x| format!("{x}.{cle}")) } else { noms.map(|x| format!("{x}.{cle}{FIN}")) };
                let c = [c[0].as_str(), c[1].as_str()];
                let libelle = self.tx(fr, en);
                self.o_duel(k, col, Duel { genre, libelle: &libelle, maximum, moins: MOINS_MIEUX.contains(&cle), rogne: false }, c, c)?;
            }
        }
        Ok(())
    }

    /// la même page dans les 3 tailles : plus grande que sa place puis réduite d'autant
    fn o_tailles(&mut self, page: i64, moneyball: bool) -> Result<i64> {
        let parent = self.o.t.parent_de(page).ok_or_else(|| absent(PAGE))?;
        let sw = self.o_aiguillage(parent, MODE_AFFICHAGE)?;
        for (z, facteurs) in ZOOM.into_iter().zip(ECHELLES) {
            let case = self.boite(sw, vec![], &["flex-grow-class"])?;
            let c = self.o.t.cloner(page, case, None)?;
            for vue in &VUES[..if moneyball { 1 } else { 2 }] {
                self.o_echelles(c, facteurs, vue)?;
            }
            if let Some(z) = z {
                self.w_zoomer(c, z)?;
            }
        }
        self.o.t.retirer(page);
        Ok(sw)
    }
}

/// le mode Moneyball a-t-il retouché la comparaison ? (attributs masqués)
fn mode_moneyball(l: &Lecture) -> Result<bool> {
    Ok(l.ouvrir(ENSEMBLE, false)?.is_some_and(|o| crate::ecrans::a_prefixe(&o.t, NOM_COMP)))
}

fn marque(t: &Modele) -> bool {
    crate::ecrans::a_prefixe(t, "UIPickerComparaison-v")
}

fn appliquer(c: &Contexte) -> Result<Pose> {
    let moneyball = mode_moneyball(c.l)?;
    let nom = c.version(PREFIXE_C, VERSION_C) + if moneyball { "-moneyball" } else { "" };
    if crate::ecrans::a_nom(&c.actuel(PAGE)?.t, &nom) {
        return Ok((true, vec!["Comparaison de joueurs moderne : déjà posée".into()], vec![]));
    }
    regler_langue(&c.suffixe, |fr, en| (c.tx)(fr, en));
    let src = c.sources()?;
    let k = Outils::lire(c.l, moneyball, crate::triangle::IMAGE)?;
    let mut p = P::new(c.original(PAGE, &marque)?, &src, c, PREFIXE_C);
    p.remap_de = Some(RAPPORT);
    p.o_page(&k, &nom)?;
    let textures = c.autres.first().and_then(Option::as_ref).ok_or_else(|| absent(crate::triangle::MODELE))?;
    let image = if moneyball { Value::None } else { crate::triangle::valeur(textures, crate::triangle::IMAGE)? };
    let mut ecrits = vec![(p.o.i, crate::triangle::IMAGE, image)];
    ecrits.extend(crate::ecrans::ecrire(p.o, Some(&src))?);
    Ok((true, vec!["Comparaison de joueurs moderne : posée".into()], ecrits))
}

fn retirer_c(c: &Contexte, _classique: bool) -> Result<Pose> {
    let (ok, msgs, mut ecrits) = c.remettre(&[PAGE], &marque)?;
    if let Some(&(i, ..)) = ecrits.first() {
        ecrits.push((i, crate::triangle::IMAGE, Value::None));
    }
    Ok((ok, msgs, ecrits))
}

pub const ECRAN: Ecran =
    Ecran { nom: "ecran_comparaison", parent: None, appliquer, retirer: retirer_c, bundles: &[crate::triangle::MODELE], autres: None };

#[cfg(test)]
mod tests {
    use super::*;

    fn vrai(op: i32, a: i32, b: i32) -> bool {
        match op {
            INF => a < b,
            INF_EGAL => a <= b,
            SUP_EGAL => a >= b,
            _ => a > b,
        }
    }

    /// qui gagne, et la pizza tient dans les colonnes (1920 et 2560 px de large)
    #[test]
    fn attributs_par_poste() {
        for cles in PAR_POSTE.map(|g| g.concat()) {
            assert_eq!(cles.len(), 16);
            assert!(cles.iter().all(|c| ATTRIBUTS.iter().any(|x| x.0 == *c)));
            assert_eq!(cles.iter().collect::<std::collections::HashSet<_>>().len(), cles.len());
        }
    }

    #[test]
    fn comparaison_maximum() {
        assert_eq!(donnee_max(4.0, true), "Int|4|");
        for m in PIZZAS.concat().iter().flat_map(|x| x.2).map(|c| stat_c(c).3) {
            let d = donnee_max(m, false);
            assert!(!d.contains(['.', ',']));
            assert_eq!(d.split('|').nth(1).unwrap().parse::<f64>().unwrap(), m);
        }
    }

    #[test]
    fn comparaison_gagnant_et_place() {
        for (moins, a, b, attendu) in [(false, 17, 13, Some(0)), (false, 14, 16, Some(1)), (false, 15, 15, None), (true, 2, 6, Some(0)), (true, 6, 2, Some(1))] {
            for j in 0..2 {
                assert_eq!(vrai(gagne(j, moins), a, b), attendu == Some(j));
                assert_ne!(vrai(gagne(j, moins), a, b), vrai(contraire(gagne(j, moins)), a, b));
            }
        }
        for (echelle, zoom) in ECHELLES.iter().zip([1.15, 1.10, 1.0]) {
            for (z, largeur) in echelle.iter().zip([1920.0, 2560.0]) {
                let place = (largeur / zoom - 40.0) * COLONNES[1] / COLONNES.iter().sum::<f64>() - ECART - 2.0 * MARGE;
                assert!(GRAPHE.0 * z <= place);
            }
        }
    }
}
