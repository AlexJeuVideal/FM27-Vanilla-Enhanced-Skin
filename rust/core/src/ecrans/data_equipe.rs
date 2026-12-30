//! Page « Data équipe » (essai Python essai_data_equipe v9, validé en jeu) : une entrée « Data » dans le menu de chaque équipe,
//! chez nous et dans tous les clubs. 5 onglets : Vue d'ensemble, Classements, Joueurs, Équipe et ligue, Stat en détail.
//! Clic (règle du joueur) : une stat ou une photo = la stat en détail ; seul le NOM ouvre la fiche, « i » = la bulle.
//!
//! L'écran Console « Tempéraments de l'effectif » (DynamicsSquadMindsetCard, qu'aucun menu PC n'ouvre) est vidé et réécrit ;
//! ses blocs, cités par lui seul, deviennent nos cellules.
//! - Classement = tableau de FM sur team.Players, trié d'office, avec son SharedPersistenceID (sinon FM partage le tri).
//! - Carte de classement = un modèle (LISTE / VEDETTE) : une branche par stat, choisie par CHOIX, que FM garde (« Persistent »).
//! - Nuage = joueurs superposés, chacun poussé par un carré dont le côté suit la stat.
//!
//! Les méthodes `dt_` servent aussi à data_competition.rs ; ce qui change d'une page à l'autre est dans `Page`.

use super::data_competition::{NOTE_SAISON, S_NOTE};
use super::portail::{fixer_stat, mettre, nommer, regle, stats_de, var, ALTERNEE, CHOISIE, GAUCHE_A_DROITE, NOMBRES, NUL, ROUGE, VERT};
use super::prets::RAPPORT;
use super::profil_entraineur::Element;
use super::*;
use crate::hierarchie::{index_de, LISTE_SOURCE, OP_SUP};
use crate::kinito_vues::{ev_copier, ev_liste};
use crate::moneyball::{args_de, poser_args, FN_ECHELLE, T_BOOL, T_CHEMIN, T_SINGLE};
use crate::pouces::comme;
use crate::recruteurs_colonnes as rc;
use crate::staff::{path_arg, text_static, CONTRATS, LISTE_TABLEAU};

pub(super) type T = (&'static str, &'static str);
/// (français, anglais), relevé par traductions_relever.py
pub(super) const fn tx(fr: &'static str, en: &'static str) -> T {
    (fr, en)
}

// ------------------------------------------------------------------------------------------------- réglages
/// l'essai Python était en v9
const VERSION: i64 = 16;
pub(super) const ECART: f64 = 12.0;
const BORD: f64 = 12.0;
/// Grand, Moyen : la page du Petit réduite ; `nuages` est mesuré en jeu pour ces valeurs
const ZOOMS: [f64; 2] = [1.10 / 1.5, 1.08 / 1.2];
pub(super) const LIGNE: f64 = 34.0;
pub(super) const TITRE_HAUT: f64 = 30.0;
/// px, colonnes : nom (classements), nom (onglet Joueurs), stat
const LARGEUR_NOM: f64 = 215.0;
const LARGEUR_JOUEUR: f64 = 300.0;
const LARGEUR_STAT: f64 = 84.0;
/// titre d'une stat en détail
pub(super) const DETAIL_HAUT: f64 = 36.0;
const HERO_HAUT: f64 = 196.0;
const HERO_LARGE: f64 = 410.0;
const HERO_PHOTO: i32 = 120;
pub(super) const HERO_COULEUR: f64 = 0.20;
/// opacité des couleurs de poste et de famille : derrière une photo ; traits, pastilles
const ROND_COULEUR: f64 = 0.45;
pub(super) const TRAIT_COULEUR: f64 = 0.7;
/// sous une petite photo : sinon on voit celle d'à côté au travers (nuages)
const FOND_ROND: [f64; 4] = [0.13, 0.145, 0.18, 1.0];
pub(super) const BANDEAU: f64 = 124.0;
const STADE: f64 = 0.9;
/// par-dessus la photo et la couleur du club : les textes blancs restent lisibles sur un stade blanc ou un club jaune (contraste 5 au moins)
pub(super) const VOILE_BANDEAU: [f64; 4] = [0.04, 0.05, 0.08, 0.52];
const POINT: i32 = 42;
pub(super) const PHOTO: i32 = 26;
const MINUTES_MAX: f64 = 5400.0;
/// bas et haut des axes
const NOTE: (f64, f64) = (6.2, 8.0);
const AGE: (f64, f64) = (15.0, 40.0);
const AGE_FORT: (f64, f64) = (24.0, 29.0);

/// ce qui change entre Data équipe et Data du championnat
pub(super) struct Page {
    pub version: i64,
    /// px du tracé d'un nuage en Grand, Moyen, Petit
    pub nuages: [(f64, f64); 3],
    /// valeur de ONGLET qui ouvre la stat en détail
    pub detail: &'static str,
    /// série de colonnes (FAMILLE) de la stat n° i, retenue quand on l'ouvre
    pub famille: Option<fn(usize) -> usize>,
}

pub(super) const PREFIXE: &str = "UIPickerDataEquipe";
static PAGE: Page = Page {
    version: VERSION,
    nuages: [(690.0, 265.0), (715.0, 310.0), (780.0, 430.0)],
    detail: "const.Four",
    famille: None,
};
/// données de la bulle, sur `binding`, dans l'ordre de FICHE
const DONNEES: [&str; 9] = [
    "Age", "appearances", "minutes.propertyvalue", "averagerating", "goals", "expectedgoals.propertyvalue", "assists",
    "keypasses.propertyvalue", "tacklecompleted.propertyvalue",
];
const FICHE: [T; 9] = [
    tx("Âge", "Age"), tx("Matchs", "Matches"), tx("Minutes", "Minutes"), tx("Note moyenne", "Average rating"), tx("Buts", "Goals"),
    tx("Buts attendus (xG)", "Expected goals (xG)"), tx("Passes décisives", "Assists"), tx("Passes clés", "Key passes"),
    tx("Tacles réussis", "Tackles won"),
];

// ------------------------------------------------------------------------------------------------- morceaux de FM
type Modl = (&'static str, &'static str);
pub(super) const CARTE: &str = "DynamicsSquadMindsetCard";
const HERO: Modl = ("SquadMindsetBonusesBlock_11x7", "0b6a3960ced073049affeca9f83ce190");
const HERO_NOTE: Modl = ("MindsetDistributionBlock_11x7", "dabfecbe8fb41dd4785bcbae16026648");
const P_NOTE: Modl = ("DynamicsMindsetBalanceBonusesBlock_11x7", "7325f6c43081e4745a4b9328a6f651eb");
const P_AGE: Modl = ("MindsetPlayersListCompactTableBlock", "d34dfc106ad669b4ca6dd750cb62f0f9");
const LISTE: Modl = ("MindsetProConBlock", "0ed1c54d600791749936e1ccd34914a6");
const VEDETTE: Modl = ("SquadMindsetBonusesBlock_8x5", "e75d7b440ddb62542a4eded370b642c3");
const JOUEUR: Modl = ("DynamicsMindsetBalanceBonusesBlock_8x5", "b25877d8f4e3b2f43aec745edb2d7a49");
/// modèle de FM cité par rien
const VALEUR: Modl = ("StandardLabelCellCashShort_reg14px-bold", "09f442a0c8c9eec4aa6a94e4c05d70ef");
const FORME: Element = ("MindsetDistributionBlock_8x5", "704d2eb561bcd0244a510249762d6f69", "teamform", 0);
const MODELES: [&str; 10] =
    [CARTE, HERO.0, HERO_NOTE.0, P_NOTE.0, P_AGE.0, LISTE.0, VEDETTE.0, JOUEUR.0, VALEUR.0, FORME.0];
/// portait la page dans les premiers essais : rendu à FM
const ANCIEN: &str = "DynamicsMindsetCardBlock_Large";

pub(super) const CELLULE_TEXTE: Modl = ("StandardLabelCell", "275b95704dc858346bf8acb33d0dd6ac");
pub(super) const CELLULE_NOTE: Modl = ("RegularPlayerRatingCell", "2124be493160c2743ad554ad3a5c92c0");
const CELLULE_DECIMALE: Modl = ("StandardFractionLabelCell", "0c1c2243328797e429d9fdf243ceca1d");
const CELLULE_PART: Modl = ("StandardPercentageLabelCell", "34252c290bcdc974595fec5f05144f89");
const CELLULE_DISTANCE: Modl = ("StandardLabelCellDistanceLong", "35a5e6f72062b7a41b35e9d446618ec1");
const CELLULE_AGE: Modl = ("StandardDataDisplayCell_24px-height", "e6efb32f5ed2d2147964309c13ae1bb0");

const LIGNE_MENU: &str = "MainTabDropdownItem";
const NOM_LIBELLE: &str = "UIPickerLibelleData-v1";
const OP_DIFFERENT: i32 = 5;
/// m_indicatorType de nos entrées de menu (FM : 0 à 2) : la ligne affiche alors « Data »
pub(super) const TYPE_DATA: i64 = 9927;
/// texte de FM « Stats » : affiché si la ligne de menu n'est pas à nous
pub(super) const LIBELLE_MENU: i64 = 39835;
const CRAYON: &str = "ui-concepts-edit_small";
/// tableau dont la barre de défilement ne se voit qu'au survol
const SURVOL: &str = "uipicker-data-survol";
pub(super) const ACTIF: &str = "uipicker-data-actif";
const TOP_LIGUE: &str = "CompetitionSiteTeamStatsTile_Nx8";
/// CompLeagueTeamStatsList : titre de la stat + premières équipes
const LIGUE_LIGNES: &str = "ba388aefb54f33e44b795b804842bb16";
const BUTS_FM: &str = "GoalAnalysisGoalsCompactVerticalBlock";
const T_BUTS: i64 = 1162899058;
/// colonnes d'un tableau données par liste
const FN_LISTE: &str = "07913d3a50d1722459665dca2bf524a3";

// variables de la page
pub(super) const ONGLET: &str = "uipickerdataonglet";
pub(super) const CHOIX: &str = "uipickerdatachoix";
pub(super) const CHOISIR: &str = "uipickerdatachoisir";
const COTE: &str = "uipickerdatacote";
/// rang dans STATS : stat en détail ; stat de la carte où on clique
pub(super) const DETAIL: &str = "uipickerdatadetail";
pub(super) const STAT: &str = "uipickerdatastat";
/// au-delà, un aiguillage de FM ne cache plus la case quittée (VU : stats 64 à 71 empilées)
const CASES_MAX: usize = 64;
/// série de colonnes affichée ; celle de STAT
pub(super) const FAMILLE: &str = "uipickerdatafamille";
pub(super) const FAMILLE_STAT: &str = "uipickerdatafamillestat";
/// constantes 0, 1, 2… (les événements de FM ne copient que des variables)
pub(super) const ENTIER: &str = "uipickerdatan";
const PRET: &str = "uipickerdatavuesprete";

pub(super) const EQUIPE: i64 = 1145176088;
const CLUB: i64 = 1145176067;
const COMPETITION: i64 = 1145176089;

pub(super) const GRIS: [&str; 2] = ["body-sm", "global-text-secondary"];
pub(super) const GRIS_LIGNE: [&str; 4] = ["body-sm", "global-text-secondary", "content-no-wrap", "content-ellipsis"];
pub(super) const TEXTE_FM: [&str; 2] = ["body-md", "global-text-primary"];
pub(super) const SOUS_TITRE: [&str; 2] = ["heading-md", "global-text-primary"];
pub(super) const SOUS_TITRE_LIGNE: [&str; 4] = ["heading-md", "global-text-primary", "content-no-wrap", "content-ellipsis"];
pub(super) const VALEUR_FM: [&str; 2] = ["heading-xsmall-14px", "global-text-primary"];
pub(super) const VALEUR_LIGNE: [&str; 4] = ["heading-xsmall-14px", "global-text-primary", "content-no-wrap", "content-ellipsis"];
pub(super) const NOM: [&str; 2] = ["heading-xl", "global-text-primary"];
const NOM_LIGNE: [&str; 4] = ["heading-xl", "global-text-primary", "content-no-wrap", "content-ellipsis"];
pub(super) const GROS_CHIFFRE: [&str; 2] = ["heading-xxl", "global-text-primary"];
pub(super) const GROS_CHIFFRE_LIGNE: [&str; 4] = ["heading-xxl", "global-text-primary", "content-no-wrap", "content-ellipsis"];
/// petits titres du bandeau : blancs, le gris se perd sur une photo
pub(super) const CLAIR_LIGNE: [&str; 4] = ["body-sm", "global-text-primary", "content-no-wrap", "content-ellipsis"];
const CHIFFRE: i32 = 27;
const COULEUR_BANDEAU: f64 = 0.75;
const ACCENT_LIGNE: [&str; 4] = ["heading-xl", "tifo-text-brand-horizon", "content-no-wrap", "content-ellipsis"];
const NEGATIF_LIGNE: [&str; 4] =
    ["heading-xl", "tifo-text-communication-feedback-negative", "content-no-wrap", "content-ellipsis"];
const ORANGE_LIGNE: [&str; 4] = ["heading-xl", "tifo-text-brand-highlight-orange", "content-no-wrap", "content-ellipsis"];

// ------------------------------------------------------------------------------------------------- postes, stats
macro_rules! poste {
    ($x:literal) => {
        concat!("tactics-visualiser-player-position-type-", $x, "-colour")
    };
}
macro_rules! c {
    ($x:literal) => {
        concat!("chalkboard-stats-", $x)
    };
}
pub(super) use c;

/// (poste au-dessus de ce masque, classe de FM, nom) : tranches de BestSinglePositionMask (1 GB … 16384 BT)
const POSTES: [(i32, &str, T); 6] = [
    (0, poste!("gk"), tx("Gardiens", "Goalkeepers")),
    (1, poste!("defenders"), tx("Défenseurs", "Defenders")),
    (64, poste!("defensive-midfield"), tx("Milieux défensifs", "Defensive midfielders")),
    (128, poste!("midfield"), tx("Milieux", "Midfielders")),
    (1024, poste!("attacking-midfield"), tx("Milieux offensifs", "Attacking midfielders")),
    (8192, poste!("striker"), tx("Attaquants", "Strikers")),
];
/// (nom, couleur de FM) ; une stat donne le rang de sa famille
pub(super) const FAMILLES: [(T, &str); 6] = [
    (tx("Attaque", "Attacking"), poste!("striker")),
    (tx("Création", "Creation"), poste!("attacking-midfield")),
    (tx("Défense", "Defending"), poste!("defenders")),
    (tx("Activité", "Work rate"), poste!("midfield")),
    (tx("Général", "General"), poste!("defensive-midfield")),
    (tx("Gardiens", "Goalkeepers"), poste!("gk")),
];
pub(super) const ATT: usize = 0;
pub(super) const CRE: usize = 1;
pub(super) const DEF: usize = 2;
pub(super) const ACT: usize = 3;
pub(super) const GEN: usize = 4;
pub(super) const GAR: usize = 5;

/// (nom, colonne de FM, famille)
pub(super) type Stat = (T, &'static str, usize);
/// le choix du joueur est gardé par RANG : ajouter à la fin seulement
pub(super) const STATS: [Stat; 95] = [
    (tx("Buts", "Goals"), "goals", ATT),
    (tx("Buts / 90", "Goals / 90"), "stats-goals-per90", ATT),
    (tx("Buts attendus (xG)", "Expected goals (xG)"), "expected-goals", ATT),
    (tx("Buts - xG", "Goals - xG"), "expected-goals-overperformance", ATT),
    (tx("Tirs", "Shots"), c!("shots"), ATT),
    (tx("Tirs cadrés", "Shots on target"), c!("shots-on-target"), ATT),
    (tx("% de tirs cadrés", "Shots on target %"), c!("shots-on-target-ratio"), ATT),
    (tx("Dribbles réussis", "Dribbles made"), c!("dribbles-made"), ATT),
    (tx("Occasions créées", "Chances created"), c!("clear-cut-chances-created"), CRE),
    (tx("Passes décisives", "Assists"), "assists", CRE),
    (tx("Passes décisives / 90", "Assists / 90"), c!("assists-per90"), CRE),
    (tx("Passes D. attendues (xA)", "Expected assists (xA)"), "expected-assists", CRE),
    (tx("Passes clés", "Key passes"), c!("key-passes"), CRE),
    (tx("Passes progressives", "Progressive passes"), c!("progressive-passes"), CRE),
    (tx("Passes réussies", "Passes completed"), c!("passes-completed"), CRE),
    (tx("% de passes réussies", "Pass completion %"), c!("pass-completion-ratio"), CRE),
    (tx("Centres réussis", "Crosses completed"), c!("crosses-completed"), CRE),
    (tx("Tacles réussis", "Tackles won"), c!("tackles-completed"), DEF),
    (tx("% de tacles réussis", "Tackles won %"), c!("tackle-completion-ratio"), DEF),
    (tx("Interceptions", "Interceptions"), c!("interceptions"), DEF),
    (tx("Dégagements", "Clearances"), c!("clearances"), DEF),
    (tx("Contres", "Blocks"), c!("blocks"), DEF),
    (tx("Têtes gagnées", "Headers won"), c!("headers-won"), DEF),
    (tx("% de têtes gagnées", "Headers won %"), c!("headers-won-ratio"), DEF),
    (tx("Ballons récupérés / 90", "Possession won / 90"), c!("possession-won-per90"), DEF),
    (tx("Matchs sans but encaissé", "Clean sheets"), "stats-clean-sheets", DEF),
    (tx("Pressings réussis", "Pressures completed"), c!("pressures-completed"), ACT),
    (tx("Distance", "Distance"), c!("distance-covered"), ACT),
    (tx("Sprints / 90", "Sprints / 90"), c!("sprints-per90"), ACT),
    (tx("Minutes", "Minutes"), "stats-minutes", ACT),
    (tx("Matchs", "Matches"), "apps", ACT),
    (tx("Note moyenne", "Average rating"), "average-rating", GEN),
    (tx("Homme du match", "Player of the match"), "stats-player-of-the-match", GEN),
    (tx("% de victoires", "Win %"), "stats-game-win-ratio", GEN),
    (tx("Cartons jaunes", "Yellow cards"), "yellow-cards", GEN),
    (tx("Âge", "Age"), "age", GEN),
    (tx("Fin de contrat", "Contract expiry"), "context-team-contract-expiry-date", GEN),
    (tx("Salaire", "Wage"), "context-team-wage", GEN),
    (tx("Risque de blessure", "Injury risk"), "injury-risk-level-icon-text", GEN),
    // celles-ci : « Stat en détail » et « Classer par » seulement (voir CARTES)
    (tx("xG / 90", "xG / 90"), "expected-goals-per90", ATT),
    (tx("xG hors penalty", "Non-penalty xG"), "non-penalty-expected-goals", ATT),
    (tx("xG hors penalty / 90", "Non-penalty xG / 90"), "non-penalty-expected-goals-per90", ATT),
    (tx("Tirs / 90", "Shots / 90"), c!("shots-per90"), ATT),
    (tx("Tirs cadrés / 90", "Shots on target / 90"), c!("shots-on-target-per90"), ATT),
    (tx("% de tirs convertis", "Shot conversion %"), c!("converstion-rate"), ATT),
    (tx("xG par tir", "xG per shot"), c!("expected-goals-per-shot"), ATT),
    (tx("Minutes par but", "Minutes per goal"), "stats-minutes-per-goal", ATT),
    (tx("Buts hors de la surface", "Goals from outside the box"), c!("goals-outside-box"), ATT),
    (tx("Dribbles réussis / 90", "Dribbles made / 90"), c!("dribbles-made-per90"), ATT),
    (tx("Penaltys marqués", "Penalties scored"), "stats-penalties-scored", ATT),
    (tx("% de penaltys marqués", "Penalties scored %"), "stats-penalties-scored-ratio", ATT),
    (tx("Hors-jeu", "Offsides"), c!("offsides"), ATT),
    (tx("xA / 90", "xA / 90"), "expected-assists-per90", CRE),
    (tx("Occasions créées / 90", "Chances created / 90"), c!("chances-created-per90"), CRE),
    (tx("Passes clés / 90", "Key passes / 90"), c!("key-passes-per90"), CRE),
    (tx("Passes clés dans le jeu / 90", "Open play key passes / 90"), c!("open-play-key-passes-per90"), CRE),
    (tx("Passes progressives / 90", "Progressive passes / 90"), c!("progressive-passes-per90"), CRE),
    (tx("Passes tentées", "Passes attempted"), c!("passes-attempted"), CRE),
    (tx("Passes réussies / 90", "Passes completed / 90"), c!("passes-completed-per90"), CRE),
    (tx("Centres tentés", "Crosses attempted"), c!("crosses-attempted"), CRE),
    (tx("Centres réussis / 90", "Crosses completed / 90"), c!("crosses-completed-per90"), CRE),
    (tx("% de centres réussis", "Cross completion %"), c!("crosses-completion-ratio"), CRE),
    (tx("Ballons perdus / 90", "Possession lost / 90"), c!("possession-lost-per90"), CRE),
    (tx("Tacles réussis / 90", "Tackles won / 90"), c!("tackles-completed-per90"), DEF),
    (tx("Tacles tentés", "Tackles attempted"), c!("tackles-attempted"), DEF),
    (tx("Tacles décisifs", "Key tackles"), c!("key-tackles"), DEF),
    (tx("Interceptions / 90", "Interceptions / 90"), c!("interceptions-per90"), DEF),
    (tx("Dégagements / 90", "Clearances / 90"), c!("clearances-per90"), DEF),
    (tx("Contres / 90", "Blocks / 90"), c!("blocks-per90"), DEF),
    (tx("Tirs adverses contrés", "Shots blocked"), c!("shots-blocked-defending"), DEF),
    (tx("Duels aériens", "Aerial challenges"), c!("headers-attempted"), DEF),
    (tx("Têtes gagnées / 90", "Headers won / 90"), c!("headers-won-per90"), DEF),
    (tx("Têtes clés / 90", "Key headers / 90"), c!("key-headers-per90"), DEF),
    (tx("Erreurs menant à un but", "Mistakes leading to a goal"), c!("mistakes-leading-to-goal"), DEF),
    (tx("Pressings tentés", "Pressures attempted"), c!("pressures-attempted"), ACT),
    (tx("Pressings réussis / 90", "Pressures completed / 90"), c!("pressures-completed-per90"), ACT),
    (tx("Distance / 90", "Distance / 90"), c!("distance-covered-per90"), ACT),
    (tx("Titularisations", "Starts"), "stats-starting-appearances", GEN),
    (tx("Points par match", "Points per match"), "stats-points-won-per-game", GEN),
    (tx("Fautes commises", "Fouls made"), "stats-fouls-made", GEN),
    (tx("Fautes subies", "Fouls won"), "stats-fouls-against", GEN),
    (tx("Cartons rouges", "Red cards"), "stats-red-cards", GEN),
    (tx("% d'arrêts", "Save %"), c!("save-ratio"), GAR),
    (tx("% d'arrêts attendu", "Expected save %"), c!("expected-save-percentage"), GAR),
    (tx("xG évités", "xG prevented"), c!("expected-goals-prevented"), GAR),
    (tx("xG évités / 90", "xG prevented / 90"), c!("expected-goals-prevented-per90"), GAR),
    (tx("Arrêts / 90", "Saves / 90"), "stats-total-saves-per90", GAR),
    (tx("Buts encaissés", "Goals conceded"), "stats-conceded", GAR),
    (tx("Buts encaissés / 90", "Conceded / 90"), "stats-conceded-per90", GAR),
    (tx("Matchs sans but encaissé / 90", "Clean sheets / 90"), "stats-clean-sheets-per90", GAR),
    (tx("Ballons captés", "Saves held"), c!("saves-held"), GAR),
    (tx("Ballons repoussés", "Saves parried"), c!("saves-parried"), GAR),
    (tx("Arrêts du bout des doigts", "Saves tipped"), c!("saves-tipped"), GAR),
    (tx("Penaltys arrêtés", "Penalties saved"), "stats-penalties-saved", GAR),
    (tx("Penaltys affrontés", "Penalties faced"), "stats-penalties-faced", GAR),
];
/// stats proposées dans les cartes : chaque ligne d'une carte relit un modèle qui a une branche par stat, il doit rester petit
pub(super) const CARTES: usize = 39;
/// en grand, la valeur est un texte brut : pas de /90, %, date, salaire
const PAS_EN_GRAND: [&str; 7] = ["-per90", "-ratio", "distance-covered", "age", "expiry-date", "wage", "icon-text"];
const HEROS: [&str; 6] =
    ["goals", "assists", "average-rating", "stats-player-of-the-match", c!("key-passes"), c!("tackles-completed")];
const PETITS: [&str; 7] = [
    c!("dribbles-made"), c!("pressures-completed"), c!("possession-won-per90"), c!("headers-won"), c!("sprints-per90"),
    "stats-game-win-ratio", "yellow-cards",
];
pub(super) const CLASSEMENTS: [[&str; 6]; 4] = [
    ["stats-goals-per90", "expected-goals", c!("shots-on-target"), c!("shots-on-target-ratio"), c!("dribbles-made"), "goals"],
    [c!("clear-cut-chances-created"), c!("assists-per90"), "expected-assists", c!("key-passes"), c!("progressive-passes"), c!("pass-completion-ratio")],
    [c!("tackles-completed"), c!("interceptions"), c!("clearances"), c!("blocks"), c!("headers-won"), c!("possession-won-per90")],
    [c!("pressures-completed"), c!("distance-covered"), c!("sprints-per90"), "stats-minutes", "stats-game-win-ratio", "yellow-cards"],
];
const FINITION: [&str; 3] = ["goals", "expected-goals", "expected-goals-overperformance"];
/// les stats qui se lisent ensemble : colonnes d'une stat en détail (le premier groupe qui la contient, sinon sa famille)
const GROUPES: [&[&str]; 13] = [
    &["goals", c!("shots"), c!("shots-on-target"), c!("shots-on-target-ratio"), c!("converstion-rate"), "expected-goals", c!("expected-goals-per-shot"), "expected-goals-overperformance", c!("shots-per90"), c!("shots-on-target-per90"), "stats-goals-per90", "expected-goals-per90", "non-penalty-expected-goals", "non-penalty-expected-goals-per90", "stats-minutes-per-goal", c!("goals-outside-box")],
    &["stats-penalties-scored", "stats-penalties-scored-ratio", "goals", "expected-goals", "non-penalty-expected-goals"],
    &[c!("dribbles-made"), c!("dribbles-made-per90"), c!("offsides"), "stats-fouls-against", c!("possession-lost-per90"), c!("sprints-per90"), "goals", "assists", c!("key-passes")],
    &["assists", "expected-assists", c!("key-passes"), c!("clear-cut-chances-created"), c!("assists-per90"), "expected-assists-per90", c!("key-passes-per90"), c!("open-play-key-passes-per90"), c!("chances-created-per90")],
    &[c!("passes-completed"), c!("passes-attempted"), c!("pass-completion-ratio"), c!("progressive-passes"), c!("passes-completed-per90"), c!("progressive-passes-per90"), c!("possession-lost-per90"), c!("key-passes"), "expected-assists"],
    &[c!("crosses-completed"), c!("crosses-attempted"), c!("crosses-completion-ratio"), c!("crosses-completed-per90"), "assists", "expected-assists", c!("key-passes"), c!("dribbles-made")],
    &[c!("tackles-completed"), c!("tackles-attempted"), c!("tackle-completion-ratio"), c!("key-tackles"), c!("tackles-completed-per90"), c!("interceptions"), c!("interceptions-per90"), c!("possession-won-per90"), "stats-fouls-made", "yellow-cards"],
    &[c!("interceptions"), c!("clearances"), c!("blocks"), c!("shots-blocked-defending"), c!("possession-won-per90"), c!("interceptions-per90"), c!("clearances-per90"), c!("blocks-per90"), c!("mistakes-leading-to-goal")],
    &[c!("headers-won"), c!("headers-attempted"), c!("headers-won-ratio"), c!("headers-won-per90"), c!("key-headers-per90"), c!("clearances"), "goals"],
    &[c!("pressures-completed"), c!("pressures-attempted"), c!("pressures-completed-per90"), c!("distance-covered"), c!("distance-covered-per90"), c!("sprints-per90"), c!("possession-won-per90"), "stats-minutes"],
    &[c!("save-ratio"), c!("expected-save-percentage"), c!("expected-goals-prevented"), c!("expected-goals-prevented-per90"), "stats-total-saves-per90", "stats-clean-sheets", "stats-conceded", "stats-conceded-per90", "stats-clean-sheets-per90", c!("saves-held"), c!("saves-parried"), c!("saves-tipped"), "stats-penalties-saved", "stats-penalties-faced"],
    &["yellow-cards", "stats-red-cards", "stats-fouls-made", "stats-fouls-against", c!("offsides"), c!("mistakes-leading-to-goal"), c!("tackles-attempted")],
    &["stats-player-of-the-match", "stats-game-win-ratio", "stats-points-won-per-game", "stats-starting-appearances", "goals", "assists", "stats-clean-sheets"],
];
/// colonnes ajoutées à une stat en détail
const AUTOUR: [&str; 5] = ["age", "position", "apps", "stats-minutes", "average-rating"];
/// les autres : plus grand d'abord
const CROISSANT: [&str; 2] = ["context-team-contract-expiry-date", "position"];
/// (vue de téléphone réécrite, texte de FM, colonnes) ; la vue choisie est gardée par rang : ajouter à la fin seulement.
/// Noms des postes : abrégés de FM, les textes entiers (14500 à 14503) attendent une équipe et affichent « male_team#1 ».
/// Par poste : gabarits StatsBomb (Hudl, 2023) et guide Moneyball de FMScout, avec les stats que FM a
const VUES: [(&str, i64, &[&str]); 11] = [
    // Général
    ("RecruitmentSquadContractsGeneralInfoTable-PhoneLandscape", 17482, &["age", "position", "apps", "stats-minutes", "average-rating", "goals", "assists", "stats-player-of-the-match",
        "stats-game-win-ratio", "yellow-cards", "stats-clean-sheets", "injuries-this-and-last-season", "context-team-wage",
        "context-team-contract-expiry-date"]),
    // Attaque
    ("RecruitmentSquadContractsContractTable-PhoneLandscape", 10030, &["stats-minutes", "goals", "stats-goals-per90", "expected-goals", "expected-goals-overperformance", c!("shots"), c!("shots-on-target"), c!("shots-on-target-ratio"), c!("converstion-rate"), c!("expected-goals-per-shot"), "non-penalty-expected-goals", "stats-minutes-per-goal", c!("goals-outside-box"), "stats-penalties-scored", c!("dribbles-made"), c!("offsides")]),
    // Défense
    ("RecruitmentSquadContractsTransferTable-PhoneLandscape", 10029, &["stats-minutes", c!("tackles-completed"), c!("tackles-attempted"), c!("tackle-completion-ratio"), c!("key-tackles"), c!("interceptions"), c!("clearances"), c!("blocks"), c!("shots-blocked-defending"), c!("possession-won-per90"), c!("pressures-completed"), c!("pressures-completed-per90"), c!("mistakes-leading-to-goal"), "stats-fouls-made", "yellow-cards"]),
    // Gardiens
    ("FirstTeamTableStatsGoalkeeper-PhoneLandscape", 26958, &["average-rating", "stats-minutes", c!("save-ratio"), c!("expected-save-percentage"), c!("expected-goals-prevented"), c!("expected-goals-prevented-per90"), "stats-total-saves-per90", "stats-conceded", "stats-conceded-per90", "stats-clean-sheets", c!("saves-held"), c!("saves-parried"), c!("saves-tipped"), "stats-penalties-saved", "stats-penalties-faced", c!("pass-completion-ratio")]),
    // Défenseurs
    ("FirstTeamTableAttributesDefensive-PhoneLandscape", 26957, &["average-rating", "stats-minutes", c!("tackles-completed-per90"), c!("tackle-completion-ratio"), c!("interceptions-per90"), c!("clearances-per90"), c!("blocks-per90"), c!("headers-won-per90"), c!("headers-won-ratio"), c!("key-tackles"), c!("possession-won-per90"), c!("progressive-passes-per90"), c!("pass-completion-ratio"), c!("crosses-completed-per90"), "expected-assists-per90", c!("mistakes-leading-to-goal")]),
    // Milieux
    ("FirstTeamTableStatsGoalGeneralPlay-PhoneLandscape", 26956, &["average-rating", "stats-minutes", c!("passes-completed-per90"), c!("pass-completion-ratio"), c!("progressive-passes-per90"), c!("key-passes-per90"), c!("chances-created-per90"), "expected-assists-per90", c!("dribbles-made-per90"), c!("tackles-completed-per90"), c!("tackle-completion-ratio"), c!("interceptions-per90"), c!("pressures-completed-per90"), c!("possession-won-per90"), c!("possession-lost-per90"), c!("distance-covered-per90")]),
    // Attaquants
    ("FirstTeamTableAttributesAttacking-PhoneLandscape", 26955, &["average-rating", "stats-minutes", "stats-goals-per90", "non-penalty-expected-goals-per90", "expected-goals-overperformance", c!("shots-per90"), c!("shots-on-target-ratio"), c!("converstion-rate"), c!("expected-goals-per-shot"), "expected-assists-per90", c!("key-passes-per90"), c!("dribbles-made-per90"), c!("headers-won-per90"), c!("pressures-completed-per90"), c!("possession-lost-per90"), "stats-fouls-against"]),
    // Passes
    ("FirstTeamTableStatsxG-PhoneLandscape", 13959, &["stats-minutes", "assists", "expected-assists", c!("key-passes"), c!("open-play-key-passes-per90"), c!("clear-cut-chances-created"), c!("passes-attempted"), c!("passes-completed"), c!("pass-completion-ratio"), c!("progressive-passes"), c!("progressive-passes-per90"), c!("crosses-attempted"), c!("crosses-completed"), c!("crosses-completion-ratio"), c!("possession-lost-per90")]),
    // Jeu aérien
    ("FirstTeamTableStatsGoalAttempts-PhoneLandscape", 13955, &["stats-minutes", c!("headers-won"), c!("headers-attempted"), c!("headers-won-ratio"), c!("headers-won-per90"), c!("key-headers-per90"), c!("clearances"), c!("clearances-per90"), "goals"]),
    // Mouvement
    ("FirstTeamTableAttributesPhysical-PhoneLandscape", 13958, &["stats-minutes", c!("distance-covered"), c!("distance-covered-per90"), c!("sprints-per90"), c!("dribbles-made"), c!("dribbles-made-per90"), c!("pressures-attempted"), c!("pressures-completed"), c!("pressures-completed-per90"), c!("possession-won-per90"), c!("offsides")]),
    // Discipline
    ("FirstTeamTableStatsDiscipline-PhoneLandscape", 18158, &["stats-minutes", "yellow-cards", "stats-red-cards", "stats-fouls-made", "stats-fouls-against", c!("offsides"), c!("mistakes-leading-to-goal")]),
];

fn largeur(stat: &str) -> f64 {
    match stat {
        "position" => 170.0,
        "context-team-wage" | "context-team-contract-expiry-date" | "injuries-this-and-last-season" | c!("distance-covered")
        | "injury-risk-level-icon-text" => 130.0,
        _ => LARGEUR_STAT,
    }
}

/// la cellule de FM de chaque stat ; None : elle attend un objet, pas un nombre
fn format(stat: &str) -> Option<Modl> {
    match stat {
        "stats-goals-per90" | c!("assists-per90") | c!("possession-won-per90") | c!("sprints-per90")
        | "expected-goals" | "expected-assists" | "expected-goals-overperformance" | "non-penalty-expected-goals" | "stats-points-won-per-game"
        | "stats-minutes-per-goal" | c!("expected-goals-prevented") => Some(CELLULE_DECIMALE),
        c!("shots-on-target-ratio") | c!("pass-completion-ratio") | c!("tackle-completion-ratio") | c!("headers-won-ratio")
        | c!("crosses-completion-ratio") | c!("save-ratio") | c!("expected-save-percentage") | "stats-game-win-ratio"
        | "stats-penalties-scored-ratio" => Some(CELLULE_PART),
        c!("distance-covered") => Some(CELLULE_DISTANCE),
        "average-rating" => Some(CELLULE_NOTE),
        "age" => Some(CELLULE_AGE),
        "context-team-contract-expiry-date" | "injury-risk-level-icon-text" => None,
        _ => Some(CELLULE_TEXTE),
    }
}

fn stats_hero() -> Vec<Stat> {
    STATS[..CARTES].iter().filter(|x| !PAS_EN_GRAND.iter().any(|f| x.1.ends_with(f))).copied().collect()
}

pub(super) fn rang(stats: &[Stat], stat: &str) -> usize {
    stats.iter().position(|x| x.1 == stat).expect("stat de la liste")
}

pub(super) fn uniques<'a>(l: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    let mut v: Vec<&str> = Vec::new();
    for x in l {
        if !v.contains(&x) {
            v.push(x);
        }
    }
    v
}

// ------------------------------------------------------------------------------------------------- briques
pub(super) fn pl() -> Css {
    fus(super::histoire::souple(), css! { "align-self" => "stretch", "flex-direction" => "column" })
}

pub(super) fn sp() -> Css {
    super::histoire::souple()
}

pub(super) fn partout() -> Css {
    css! { "position" => "absolute", "left" => 0, "top" => 0, "right" => 0, "bottom" => 0 }
}

pub(super) fn coin() -> Css {
    css! { "position" => "absolute", "left" => 0, "bottom" => 0, "width" => 0, "height" => 0 }
}

pub(super) fn cent() -> Css {
    css! { "width" => pct(100.0), "height" => pct(100.0) }
}

/// une fonction de liaison, avec ou sans enveloppe
pub(super) fn vf(f: &mut Value) -> &mut Value {
    if f.get("m_visualFunction").is_some() { f.get_mut("m_visualFunction").expect("présent") } else { f }
}

/// un tableau de FM : options
pub(super) struct Tab {
    pub css: Css,
    pub haut: f64,
    pub entete: bool,
    /// ScrollerVisibility de FM : 0 auto, 2 jamais
    pub barre: i64,
    /// barre visible seulement au survol
    pub survol: bool,
}

impl Default for Tab {
    fn default() -> Self {
        Tab { css: vec![], haut: LIGNE, entete: false, barre: 2, survol: false }
    }
}

/// un axe : (donnée, bas, haut)
pub(super) type Axe<'a> = (&'a str, f64, f64);
type Graduations = Vec<(f64, String)>;

impl P<'_> {
    pub(super) fn dt_page(&self) -> &'static Page {
        if self.prefixe == PREFIXE { &PAGE } else { &super::data_competition::PAGE }
    }

    pub(super) fn dt_tx(&self, t: T) -> String {
        self.tx(t.0, t.1)
    }

    pub(super) fn dt_fixe(&mut self, t: T, parent: i64, classes: &[&str], css: Css) -> Result<i64> {
        let x = self.dt_tx(t);
        self.texte_fixe(&x, parent, classes, css)
    }

    pub(super) fn dt_sans_clic(&mut self, r: i64) -> i64 {
        sans_clic(&mut self.o.t, r);
        r
    }

    /// aiguillage de FM : l'enfant n° `chemin`, seul construit
    pub(super) fn dt_aiguille(&mut self, parent: i64, chemin: &str, nom: &str) -> Result<i64> {
        let sw = self.aiguillage(Some("LoansPlayersBlock"), parent, "")?;
        nommer(&mut self.o.t, sw, nom);
        if let Some(b) = self.o.t.sd_mut(sw).and_then(|d| d.get_mut("Binding")) {
            lier(b, chemin);
        }
        fixer_classes(&mut self.o.t, sw, &["flex-grow-class"]);
        self.style(sw, pl())?;
        Ok(sw)
    }

    pub(super) fn dt_variables(&mut self, parent: i64, valeurs: &[(&str, String)]) -> Result<i64> {
        let v = self.nomme(TOP_LIGUE, "BindingTypes", parent, vec![])?;
        vider(&mut self.o.t, v);
        nommer(&mut self.o.t, v, "");
        fixer_classes(&mut self.o.t, v, &[]);
        let l = valeurs.iter().map(|(n, x)| crate::staff::variable(n, x)).collect();
        mettre(&mut self.o.t, v, "ValueVariables", Value::List(l));
        self.style(v, pl())?;
        Ok(v)
    }

    /// nos classes : lignes de FM, l'accent du skin (bouton choisi, trait des titres), barre au survol
    pub(super) fn dt_regles(&mut self, racine: i64) -> Result<()> {
        regles_effets(&mut self.o, racine, "")?;
        self.q_regles_fm()?;
        let accent = vec![(FOND_ID, var("--buttons-toggle-active-primary-surface"))];
        regle(&mut self.o, &[(&format!(".{ACTIF}"), false)], accent, None, 0)?;
        for (pseudo, opacite) in [("", 0.0), (":hover", 1.0)] {
            let etapes = [(format!(".{SURVOL}{pseudo}"), false), (".unity-scroller--vertical".to_string(), false)];
            let etapes: Vec<(&str, bool)> = etapes.iter().map(|(s, d)| (s.as_str(), *d)).collect();
            regle(&mut self.o, &etapes, vec![(OPACITE, vec![(2, Value::Float(opacite))])], None, i64::from(!pseudo.is_empty()))?;
        }
        Ok(())
    }

    /// événement : « copier la source dans la variable », une ou plusieurs fois
    pub(super) fn dt_copies(&self, paires: &[(&str, &str)]) -> Value {
        let mut ev = self.p_fiche_joueur();
        let l: Vec<Vec<u8>> = paires.iter().map(|(a, b)| ev_copier(a, b)).collect();
        ev.set("m_bytes", liste_octets(&ev_liste(&l)));
        ev
    }

    /// fond à la couleur du poste du joueur `binding` ; net : une seule couleur peinte (obligatoire en transparence et pour un
    /// bord lisse : sinon celles des postes plus bas restent dessous)
    pub(super) fn dt_postes(&mut self, parent: i64, css: Css, rayon: i32, net: bool) -> Result<()> {
        // pas d'overflow sur un rond : FM découpe au pixel près, sans lissage
        let bord = if rayon > 0 { css! { "border-radius" => rayon } } else { css! { "overflow" => "hidden" } };
        let z = self.boite(parent, fus(fus(partout(), bord), css), &[])?;
        self.dt_sans_clic(z);
        const MASQUE: &str = "binding.BestSinglePositionMask";
        for (i, (masque, classe, _)) in POSTES.into_iter().enumerate() {
            let v = self.si_entier(z, MASQUE, OP_SUP, masque)?;
            let mut v = etendu(&mut self.o, v)?;
            if let Some(suivant) = POSTES.get(i + 1).filter(|_| net) {
                let w = self.si_entier(v, MASQUE, OP_INF_EGAL, suivant.0)?;
                v = etendu(&mut self.o, w)?;
            }
            calque(&mut self.o, self.src, v, "", css! { "border-radius" => rayon }, &[classe])?;
        }
        Ok(())
    }

    /// événement : ouvrir le détail de la stat dont `source` donne le rang
    pub(super) fn dt_vers(&self, source: &str) -> Value {
        let mut paires = vec![(source, DETAIL), (self.dt_page().detail, ONGLET)];
        if self.dt_page().famille.is_some() {
            paires.push((FAMILLE_STAT, FAMILLE));
        }
        self.dt_copies(&paires)
    }

    /// une case par affichage (seule celle du joueur est construite), avec la taille du tracé d'un nuage
    pub(super) fn dt_par_taille(&mut self, parent: i64, css: Css) -> Result<Vec<(i64, (f64, f64))>> {
        let sw = self.dt_aiguille(parent, MODE_AFFICHAGE, "")?;
        self.style(sw, css.clone())?;
        self.dt_page().nuages.iter().map(|t| Ok((self.boite(sw, css.clone(), &[])?, *t))).collect()
    }

    /// zone invisible par-dessus un tableau de FM (ses cellules de texte ne se cliquent pas)
    fn dt_zone_clic(&mut self, parent: i64, clic: Value, css: Css) -> Result<()> {
        let base = css! { "position" => "absolute", "bottom" => 0, "overflow" => "hidden" };
        let b = self.boite(parent, fus(base, css), &[])?;
        self.dt_bouton(b, "Detail", clic)
    }

    /// bouton DERRIÈRE le contenu, construit avant lui : ce qui vient après garde ses propres clics
    pub(super) fn dt_fond_clic(&mut self, parent: i64) -> Result<()> {
        // dans sa boîte « carte » : sans elle, l'éclair du clic reste allumé
        let b = self.boite(parent, partout(), &[&classe("carte")])?;
        let ev = self.dt_vers(STAT);
        bouton_plein(&mut self.o, self.src, b, &format!("{}Fond", self.prefixe), ev)?;
        Ok(())
    }

    /// trait de couleur + titre ; clic : tout le titre est un bouton, avec `aide` ou le crayon de FM (stat au choix)
    pub(super) fn dt_titre(&mut self, parent: i64, texte: T, classe: &str, clic: Option<Value>, css: Css, aide: Option<T>) -> Result<i64> {
        let base = css! { "height" => TITRE_HAUT, "align-items" => "center", "overflow" => "hidden" };
        let lg = self.rangee(parent, fus(base, css))?;
        let mut css = css! { "width" => 4, "height" => 20, "margin-right" => 9, "flex-shrink" => 0 };
        if classe != ACTIF {
            css.extend(css! { "opacity" => TRAIT_COULEUR });
        }
        self.boite(lg, css, &[classe])?;
        self.dt_fixe(texte, lg, &SOUS_TITRE_LIGNE, css! { "flex-shrink" => 1, "min-width" => 0 })?;
        if let Some(clic) = clic {
            self.boite(lg, css! { "flex-grow" => 1 }, &[])?;
            if let Some(aide) = aide {
                self.dt_fixe(aide, lg, &GRIS, css! { "flex-shrink" => 0, "margin-left" => 8, "margin-right" => 4 })?;
            } else {
                let css = css! {
                    "width" => 16, "height" => 16, "flex-shrink" => 0, "margin-left" => 8, "margin-right" => 6, "opacity" => 0.6,
                };
                self.boite(lg, css, &[CRAYON])?;
            }
            self.dt_bouton(lg, "Titre", clic)?;
        }
        Ok(lg)
    }

    pub(super) fn dt_bouton(&mut self, b: i64, nom: &str, clic: Value) -> Result<()> {
        ajouter_classes(&mut self.o.t, b, &[&classe("carte")]);
        calque(&mut self.o, self.src, b, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
        bouton_plein(&mut self.o, self.src, b, &format!("{}{nom}", self.prefixe), clic)?;
        Ok(())
    }

    pub(super) fn dt_carte(&mut self, parent: i64, titre: Option<T>, css: Css) -> Result<i64> {
        let base = fus(sp(), css! { "margin-bottom" => 0, "padding" => 12, "overflow" => "hidden" });
        let tu = self.tuile(parent, fus(base, css))?;
        if let Some(titre) = titre {
            self.dt_titre(tu, titre, ACTIF, None, css! { "margin-bottom" => 4 }, None)?;
        }
        Ok(tu)
    }

    /// `modele` inclus avec ses données, sur toute la place
    pub(super) fn dt_inclure(&mut self, parent: i64, modele: Modl, maps: &[(&str, &str, i64)]) -> Result<()> {
        let rm = self.cellule(parent, modele.0, modele.1, maps, pl())?;
        let c = *self.o.t.enfants(rm).first().ok_or_else(|| absent(modele.0))?;
        self.style(c, pl())
    }

    /// carte de classement : la stat affichée est au choix du joueur, gardée par FM sous `cle` ; lignes 0 : toute la place
    fn dt_reglable(&mut self, parent: i64, cle: &str, stat: &str, css: Css, lignes: i32, vedette: bool) -> Result<()> {
        let n = if vedette { rang(&stats_hero(), stat) } else { rang(&STATS, stat) };
        let base = if vedette { css! { "padding" => 0 } } else { vec![] };
        let tu = self.dt_carte(parent, None, fus(base, css))?;
        let haut = if vedette { HERO_HAUT + 4.0 * LIGNE } else { TITRE_HAUT + f64::from(lignes) * LIGNE };
        let place = if lignes > 0 || vedette { css! { "height" => haut, "flex-shrink" => 0 } } else { pl() };
        let z = self.boite(tu, fus(css! { "align-self" => "stretch", "overflow" => "hidden" }, place), &[])?;
        let choix = format!("Int|{n}|(Persistent,Explicit,{{uipicker-data-equipe}},{{{cle}}})");
        let v = self.dt_variables(z, &[(CHOIX, choix), (CHOISIR, "Int|0|".into())])?;
        self.dt_inclure(v, if vedette { VEDETTE } else { LISTE }, &[("team", "team", EQUIPE)])
    }

    /// n cases souples côte à côte ; rend l'écart à donner à chacune
    pub(super) fn dt_suite(&mut self, parent: i64, n: usize, css: Css) -> Result<(i64, Vec<Css>)> {
        let base = css! { "flex-direction" => "row", "align-self" => "stretch", "min-height" => 0, "min-width" => 0 };
        let lg = self.boite(parent, fus(base, css), &[])?;
        Ok((lg, (0..n).map(|i| if i + 1 < n { css! { "margin-right" => ECART } } else { vec![] }).collect()))
    }

    /// tableau de FM sur `liste`, colonnes de FM ou à nous, trié par `tri` ; fabrique : une autre que celle de l'effectif
    pub(super) fn dt_tableau(
        &mut self, parent: i64, ident: &str, liste: &str, fabrique: Option<&str>, colonnes: &[String], tri: &str, o: Tab,
    ) -> Result<i64> {
        let r = self.copier("PlayerMedalsTableBlock", "tableau", parent, vec![], |t, r| typ(t, r) == "StreamedTable")?;
        let manque = || absent("tableau à colonnes en liste");
        let sd = self.o.t.sd_mut(r).ok_or_else(manque)?;
        let f = vf(sd.get_mut("InitFunction").ok_or_else(manque)?);
        if va(f, &["m_target", "m_guid"]).and_then(Value::as_str) != Some(FN_LISTE) {
            return Err(manque());
        }
        let mut args = arguments_de(f)?;
        let mut noms = vec![colonnes.len() as u8];
        for c in colonnes {
            noms.extend(crate::pouces::chemin_arg(c)); // même forme : 1, longueur, texte
        }
        let premier = args.first_mut().ok_or_else(manque)?;
        *premier = valeur(premier, &noms)?;
        poser_arguments(f, &args);
        let b = sd.get_mut("Binding").ok_or_else(manque)?;
        b.set("m_kind", Value::Int(1));
        poser(b, &["m_direct", "Path", "m_path"], Value::from(liste));
        if let Some(guid) = fabrique {
            poser(sd, &["FactoryAsset", "m_AssetGUID"], Value::from(guid));
        }
        // à lui : sinon FM partage le tri entre tous les tableaux ; sans version : le tri choisi survit à une mise à jour
        let ident = format!("{}-{ident}", self.prefixe);
        for (k, v) in [
            ("name", Value::from(ident.as_str())),
            ("SharedPersistenceID", Value::from(ident.as_str())),
            ("DisableSorting", Value::Int(0)),
            ("ResizeColumnWidthsToFit", Value::Int(1)),
            ("SortedColumn", Value::from(tri)),
            ("FixedElementSize", Value::Float(o.haut)),
            ("VerticalScrollerVisibility", Value::Int(if o.survol { 0 } else { o.barre })),
            ("SetIgnorePickingMode", Value::Int(0)),
        ] {
            mettre(&mut self.o.t, r, k, v);
        }
        let mut classes = if o.entete { vec![] } else { vec!["streamed-table__header-hide"] };
        if o.survol {
            classes.push(SURVOL);
        }
        fixer_classes(&mut self.o.t, r, &classes);
        self.style(r, fus(fus(sp(), css! { "align-self" => "stretch" }), o.css))?;
        Ok(r)
    }

    /// classement des joueurs de l'équipe
    fn dt_classement(&mut self, parent: i64, ident: &str, colonnes: &[&str], tri: &str, o: Tab) -> Result<i64> {
        let noms: Vec<String> = colonnes.iter().map(|c| format!("{COL}{c}")).collect();
        self.dt_tableau(parent, ident, "team.Players", None, &noms, &format!("{COL}{tri}"), o)
    }

    // ---------- bandeau, onglets
    /// une case du bandeau : trait fin, titre, puis ce qu'on y met ; sans fond, le stade reste visible (demande du joueur)
    fn dt_case(&mut self, tu: i64, titre: T, part: f64) -> Result<i64> {
        self.dt_filet(tu)?;
        let css = css! { "justify-content" => "center", "align-self" => "stretch", "padding-left" => 16, "padding-right" => 8 };
        let k = self.colonne(tu, fus(fus(sp(), css), css! { "flex-grow" => part }))?;
        self.dt_fixe(titre, k, &CLAIR_LIGNE, css! { "margin-bottom" => 4, "flex-shrink" => 0 })?;
        Ok(k)
    }

    pub(super) fn dt_filet(&mut self, tu: i64) -> Result<()> {
        self.boite(tu, css! { "width" => 1, "height" => 76, "flex-shrink" => 0, "background-color" => [1.0, 1.0, 1.0, 0.28] }, &[])?;
        Ok(())
    }

    /// voile du bandeau, puis sa rangée
    pub(super) fn dt_sous_voile(&mut self, tu: i64) -> Result<i64> {
        let v = self.boite(tu, fus(partout(), css! { "background-color" => VOILE_BANDEAU }), &[])?;
        self.dt_sans_clic(v);
        self.boite(tu, fus(pl(), css! { "flex-direction" => "row", "align-items" => "center", "padding-left" => 20, "padding-right" => 16 }), &[])
    }

    /// le meilleur du bandeau : grande photo (clic = la stat STAT en détail) | titre, valeur, nom (clic = fiche)
    pub(super) fn dt_meilleur(&mut self, tu: i64, titre: T, chemin: &str, note: bool, part: f64) -> Result<()> {
        self.dt_filet(tu)?;
        let css = css! { "flex-grow" => part, "align-self" => "stretch", "padding-left" => 16, "padding-right" => 8 };
        let k = self.boite(tu, fus(sp(), css), &[])?;
        let joueur = format!("{chemin}.Player");
        let si = self.si(k, &joueur, false)?;
        self.style(si, pl())?;
        let css = css! { "flex-direction" => "row", "align-items" => "center" };
        let rm = self.remap(si, &[("binding", &joueur, TYPE_PERSONNE)], fus(pl(), css))?;
        self.dt_rond(rm, 72, css! { "margin-right" => 12 }, true)?;
        let c = self.colonne(rm, fus(sp(), css! { "justify-content" => "center", "align-items" => "flex-start" }))?;
        self.dt_fixe(titre, c, &CLAIR_LIGNE, css! { "flex-shrink" => 0 })?;
        let valeur = format!("{chemin}.StatValue");
        let v = self.texte_lie(&valeur, c, &NOM_LIGNE, css! { "font-size" => CHIFFRE, "flex-shrink" => 0 })?;
        if note {
            self.dt_en_note(v, &valeur)?;
        }
        self.dt_nom(c, &SOUS_TITRE_LIGNE)
    }

    fn dt_bandeau(&mut self, parent: i64) -> Result<()> {
        let css = css! { "height" => BANDEAU, "margin-bottom" => ECART, "padding" => 0, "overflow" => "hidden", "flex-shrink" => 0 };
        let tu = self.tuile(parent, css)?;
        // stade du club de `team`, celui de la page Club
        let im = crate::club_page_bas::photo_club(self.c.l, &mut self.o.t, &mut self.o.f, tu, Some(0))?.ok_or_else(|| absent("photo du stade"))?;
        self.dt_sans_clic(im);
        self.style(im, css! { "opacity" => STADE })?;
        self.q_couleur_club(tu, "team.ClubForObjectLookupData", GAUCHE_A_DROITE, (COULEUR_BANDEAU, 0.0), css! { "left" => 0 })?;
        let tu = self.dt_sous_voile(tu)?;
        self.q_logo(tu, 92.0)?;
        let css = css! { "margin-left" => 18, "margin-right" => 22, "flex-shrink" => 0, "max-width" => 330, "justify-content" => "center" };
        let c = self.colonne(tu, css)?;
        self.dt_fixe(tx("Data équipe", "Team data"), c, &CLAIR_LIGNE, vec![])?;
        self.texte_lie("team.Name", c, &GROS_CHIFFRE_LIGNE, vec![])?;
        let b = self.boite(c, css! { "height" => 24, "margin-top" => 6, "flex-shrink" => 0 }, &[])?;
        self.y_liste_de(b, "team.RecentFormValuesAllComps", FORME, css! { "flex-direction" => "row", "flex-wrap" => "nowrap" })?;

        let gros = |px: i32| css! { "flex-shrink" => 0, "font-size" => px };
        let k = self.dt_case(tu, tx("Classement", "League position"), 1.1)?;
        self.texte_lie("team.LeaguePositionString", k, &ACCENT_LIGNE, gros(36))?;
        for (titre, chemin, stat) in [
            (tx("Meilleur buteur", "Top scorer"), "team.TopGoalscorerPlayer", "goals"),
            (tx("Meilleure note", "Best rating"), "team.HighestAverageRatingPlayer", "average-rating"),
        ] {
            // STAT pour la photo seulement ; la variable enveloppe la case
            let v = self.dt_variables(tu, &[(STAT, format!("Int|{}|", rang(&STATS, stat)))])?;
            let css = css! { "flex-grow" => 2.4, "flex-direction" => "row", "align-items" => "center" };
            self.style(v, fus(pl(), css))?;
            self.dt_meilleur(v, titre, chemin, stat == "average-rating", 1.0)?;
        }
        let k = self.dt_case(tu, tx("Matchs", "Matches"), 0.8)?;
        self.texte_lie("team.GamesPlayedThisSeason", k, &NOM_LIGNE, gros(CHIFFRE))?;
        let k = self.dt_case(tu, tx("Joueurs", "Players"), 0.8)?;
        self.texte_lie("team.PlayerCount", k, &NOM_LIGNE, gros(CHIFFRE))?;
        let k = self.dt_case(tu, tx("Âge moyen", "Average age"), 1.0)?;
        self.texte_de("FirstTeamTile_4x2", "27 years old", k, &NOM_LIGNE, gros(CHIFFRE - 4))?;
        let k = self.dt_case(tu, tx("Formation", "Formation"), 2.1)?;
        self.texte_lie("team.MostUsedFormation", k, &NOM_LIGNE, gros(CHIFFRE - 5))?;
        let k = self.dt_case(tu, tx("Blessés / à haut risque", "Injured / high risk"), 1.5)?;
        let k = self.rangee(k, css! { "align-items" => "center" })?;
        self.texte_lie("team.CurrentInjuryListCount", k, &NEGATIF_LIGNE, gros(CHIFFRE))?;
        self.texte_fixe("/", k, &SOUS_TITRE, css! { "margin-left" => 8, "margin-right" => 8 })?;
        self.texte_lie("team.HighRiskInjuryListCount", k, &ORANGE_LIGNE, gros(CHIFFRE))?;
        let k = self.dt_case(tu, tx("Masse salariale", "Wage bill"), 2.0)?;
        let k = self.remap(k, &[("club", "team.Club", CLUB)], css! { "flex-shrink" => 0 })?;
        self.texte_lie("club.WagesData.CurrentWageTotalValueWithShortText", k, &NOM_LIGNE, gros(CHIFFRE - 5))?;
        // part du budget : la barre de FM (largeur = pourcentage)
        let css = css! {
            "height" => 7, "align-self" => "stretch", "background-color" => [0.0, 0.0, 0.0, 0.45], "margin-top" => 6,
            "border-radius" => 3, "overflow" => "hidden",
        };
        let fond = self.boite(k, css, &[])?;
        let barre = self.copier("FinancesWagesTilePercentageSection", "barre du budget", fond, vec![], |t, r| {
            typ(t, r) == "SIStyleSetter"
                && args_de(t, r, "BindFunction").is_ok_and(|a| a.iter().any(|a| contient(&a.1, "Club.WagesData.WageBudgetPercentage")))
        })?;
        vider(&mut self.o.t, barre);
        fixer_classes(&mut self.o.t, barre, &[]);
        self.style(barre, css! { "height" => 7, "background-color" => [0.25, 0.81, 0.50, 1.0] })
    }

    /// un bouton par titre ; clic = son rang dans `variable`
    fn dt_boutons(&mut self, lg: i64, titres: &[T], variable: &str, haut: f64, bord: f64) -> Result<()> {
        for (i, titre) in titres.iter().enumerate() {
            let css = css! {
                "padding-left" => bord, "padding-right" => bord, "height" => haut, "margin-right" => 4, "flex-shrink" => 0,
                "justify-content" => "center", "align-items" => "center", "border-radius" => CARTE_ARRONDI, "overflow" => "hidden",
            };
            let b = self.boite(lg, css, &[ALTERNEE])?;
            let v = self.si_entier(b, variable, OP_EGAL, i as i32)?;
            let v = etendu(&mut self.o, v)?;
            calque(&mut self.o, self.src, v, "", vec![], &[ACTIF])?;
            self.dt_fixe(*titre, b, &SOUS_TITRE, vec![])?;
            let ev = self.dt_copies(&[(&format!("const.{}", NOMBRES[i]), variable)]);
            self.dt_bouton(b, &format!("Onglet{i}"), ev)?;
        }
        Ok(())
    }

    pub(super) fn dt_onglets(&mut self, parent: i64, titres: &[T]) -> Result<()> {
        let lg = self.rangee(parent, css! { "margin-bottom" => ECART, "align-items" => "center" })?;
        self.dt_boutons(lg, titres, ONGLET, 38.0, 24.0)?;
        self.boite(lg, css! { "flex-grow" => 1 }, &[])?;
        for (_, classe, nom) in POSTES {
            // légende
            let css = css! {
                "width" => 12, "height" => 12, "border-radius" => 6, "margin-left" => 18, "margin-right" => 6, "flex-shrink" => 0,
                "opacity" => TRAIT_COULEUR,
            };
            self.boite(lg, css, &[classe])?;
            self.dt_fixe(nom, lg, &GRIS, css! { "flex-shrink" => 0 })?;
        }
        Ok(())
    }

    // ---------- onglet 1
    fn dt_ensemble(&mut self, parent: i64) -> Result<()> {
        let css = css! { "height" => HERO_HAUT + 4.0 * LIGNE + 8.0, "flex-shrink" => 0, "margin-bottom" => ECART };
        let (lg, ecarts) = self.dt_suite(parent, HEROS.len(), css)?;
        for (i, (stat, e)) in HEROS.iter().zip(ecarts).enumerate() {
            self.dt_reglable(lg, &format!("vedette{i}"), stat, e, 0, true)?;
        }
        let (lg, _) = self.dt_suite(parent, 3, fus(sp(), css! { "margin-bottom" => ECART }))?;
        let large = || css! { "flex-grow" => 4, "margin-right" => ECART };
        let minutes = || (0..=5000).step_by(1000).map(|m| (f64::from(m) / MINUTES_MAX, m.to_string())).collect::<Graduations>();
        let virgule = self.dt_virgule();
        let notes = [6.4, 6.8, 7.2, 7.6].map(|n: f64| ((n - NOTE.0) / (NOTE.1 - NOTE.0), format!("{n:.1}").replace('.', &virgule)));
        let ages = (18..40).step_by(3).map(|a| ((f64::from(a) - AGE.0) / (AGE.1 - AGE.0), a.to_string())).collect::<Graduations>();
        let tu = self.dt_carte(lg, Some(tx("Note et temps de jeu", "Rating and playing time")), large())?;
        let axes = (tx("Minutes", "Minutes"), tx("Note", "Rating"));
        self.dt_nuage(tu, P_NOTE.1, &minutes(), &notes, axes, None, ("team.Players", "binding"))?;
        // la stat de ce bloc
        let sur = |s: &mut Self, tu: i64, stat: &str| s.dt_variables(tu, &[(STAT, format!("Int|{}|", rang(&STATS, stat)))]);
        let tu = self.dt_carte(lg, Some(tx("Âge et temps de jeu", "Age and playing time")), large())?;
        let v = sur(self, tu, "stats-minutes")?;
        let fort = |x: f64| (x - AGE.0) / (AGE.1 - AGE.0);
        let axes = (tx("Âge", "Age"), tx("Minutes", "Minutes"));
        self.dt_nuage(v, P_AGE.1, &ages, &minutes(), axes, Some((fort(AGE_FORT.0), fort(AGE_FORT.1))), ("team.Players", "binding"))?;
        let titre = tx("Finition : buts, buts attendus, écart", "Finishing: goals, expected goals, difference");
        let tu = self.dt_carte(lg, Some(titre), css! { "flex-grow" => 3 })?;
        let z = sur(self, tu, "goals")?;
        let colonnes: Vec<&str> = std::iter::once("nom").chain(FINITION).collect();
        self.dt_classement(z, "finition", &colonnes, "goals", Tab { entete: true, survol: true, ..Tab::default() })?;
        let part = 100.0 * LARGEUR_STAT / (LARGEUR_NOM + 3.0 * LARGEUR_STAT);
        for (i, stat) in FINITION.iter().rev().enumerate() {
            // de droite à gauche, sous les titres (qui trient)
            let ev = self.dt_vers(&format!("{ENTIER}{}", rang(&STATS, stat)));
            self.dt_zone_clic(z, ev, css! { "right" => pct(i as f64 * part), "width" => pct(part), "top" => 32 })?;
        }
        let css = css! { "height" => TITRE_HAUT + 3.0 * LIGNE + 26.0, "flex-shrink" => 0 };
        let (lg, ecarts) = self.dt_suite(parent, PETITS.len(), css)?;
        for (i, (stat, e)) in PETITS.iter().zip(ecarts).enumerate() {
            self.dt_reglable(lg, &format!("petit{i}"), stat, e, 3, false)?;
        }
        Ok(())
    }

    /// séparateur des décimales écrites par nous
    pub(super) fn dt_virgule(&self) -> String {
        self.tx(",", ".")
    }

    /// axes = (horizontal, vertical) ; joueurs = (liste, paramètre du modèle `guid`)
    pub(super) fn dt_nuage(
        &mut self, tu: i64, guid: &str, x: &[(f64, String)], y: &[(f64, String)], axes: (T, T), bande: Option<(f64, f64)>,
        joueurs: (&str, &str),
    ) -> Result<()> {
        let modele = self.tx(
            "{y} (vertical) selon {x} (horizontal). Survole un joueur pour sa fiche.",
            "{y} (vertical) against {x} (horizontal). Hover a player for their details.",
        );
        let texte = modele.replace("{y}", &self.dt_tx(axes.1)).replace("{x}", &self.dt_tx(axes.0).to_lowercase());
        self.texte_fixe(&texte, tu, &GRIS, css! { "flex-shrink" => 0 })?;
        for (case, taille) in self.dt_par_taille(tu, pl())? {
            self.dt_trace(case, taille, guid, x, y, bande, joueurs)?;
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn dt_trace(
        &mut self, case: i64, (w, h): (f64, f64), guid: &str, x: &[(f64, String)], y: &[(f64, String)], bande: Option<(f64, f64)>,
        joueurs: (&str, &str),
    ) -> Result<()> {
        const TRAIT: [f64; 4] = [1.0, 1.0, 1.0, 0.10];
        let milieu = || css! { "text-align" => "middle-center" };
        self.style(case, css! { "align-items" => "center", "justify-content" => "center" })?;
        let zone = self.boite(case, css! { "width" => w + 64.0, "height" => h + 38.0, "flex-shrink" => 0 }, &[])?;
        let trace = self.boite(zone, css! { "position" => "absolute", "left" => 50, "top" => 10, "width" => w, "height" => h }, &[])?;
        if let Some((a, b)) = bande {
            let css = css! {
                "position" => "absolute", "left" => a * w, "width" => (b - a) * w, "top" => 0, "height" => h,
                "background-color" => [1.0, 1.0, 1.0, 0.06],
            };
            let b = self.boite(trace, css, &[])?;
            self.dt_fixe(tx("Âge fort", "Prime age"), b, &GRIS, milieu())?;
        }
        for (part, texte) in x {
            let css = css! { "position" => "absolute", "left" => part * w, "width" => 1, "top" => 0, "height" => h, "background-color" => TRAIT };
            self.boite(trace, css, &[])?;
            let css = css! { "position" => "absolute", "left" => part * w - 30.0, "width" => 60, "top" => h + 6.0, "height" => 20 };
            let c = self.boite(trace, css, &[])?;
            self.texte_fixe(texte, c, &GRIS, milieu())?;
        }
        for (part, texte) in y {
            let css = css! {
                "position" => "absolute", "left" => 0, "width" => w, "top" => h - part * h, "height" => 1, "background-color" => TRAIT,
            };
            self.boite(trace, css, &[])?;
            let css = css! { "position" => "absolute", "left" => -50, "width" => 44, "top" => h - part * h - 10.0, "height" => 20 };
            let c = self.boite(trace, css, &[])?;
            self.texte_fixe(texte, c, &GRIS, css! { "text-align" => "middle-right" })?;
        }
        // tous les joueurs au même point (coin en bas à gauche), chaque modèle se place seul
        let css = css! { "position" => "absolute", "left" => 0, "bottom" => 0, "width" => 1, "height" => 0 };
        self.dt_liste(trace, "Nuage", css, guid, joueurs)
    }

    /// une liste de FM (liste, paramètre du modèle `guid`)
    pub(super) fn dt_liste(&mut self, parent: i64, nom: &str, css: Css, guid: &str, joueurs: (&str, &str)) -> Result<()> {
        let li = self.nomme(LISTE_SOURCE.0, LISTE_SOURCE.1, parent, vec![])?;
        fixer_classes(&mut self.o.t, li, &[]);
        self.style(li, css)?;
        let sd = self.o.t.sd(li).ok_or_else(|| absent("liste de joueurs"))?;
        let lien = path_arg(sd.get("VisualFuncBinding").unwrap_or(&Value::None), joueurs.0)?;
        let mut modele = sd.get("ItemTemplate").cloned().ok_or_else(|| absent("liste de joueurs"))?;
        modele.set("m_AssetGUID", Value::from(guid));
        for (k, v) in [
            ("name", Value::from(format!("{}{nom}", self.prefixe))),
            ("ItemUssClassName", Value::from("")),
            ("ItemParamName", Value::from(joueurs.1)),
            ("ItemTemplate", modele),
            ("VisualFuncBinding", lien),
        ] {
            mettre(&mut self.o.t, li, k, v);
        }
        Ok(())
    }

    // ---------- onglet 2
    fn dt_classements(&mut self, parent: i64) -> Result<()> {
        for (i, stats) in CLASSEMENTS.iter().enumerate() {
            let bas = if i + 1 < CLASSEMENTS.len() { css! { "margin-bottom" => ECART } } else { vec![] };
            let (lg, ecarts) = self.dt_suite(parent, stats.len(), fus(sp(), bas))?;
            for (j, (stat, e)) in stats.iter().zip(ecarts).enumerate() {
                self.dt_reglable(lg, &format!("classement{i}{j}"), stat, e, 0, false)?;
            }
        }
        Ok(())
    }

    // ---------- onglet 3
    /// les vues de FM : menu des vues (et les perso), colonnes à insérer / déplacer / élargir, tri au clic sur le titre
    fn dt_joueurs(&mut self, parent: i64) -> Result<()> {
        let menus = rc::Sources::lire(self.c.l)?.map_err(|m| absent(m.join(", ")))?;
        let tu = self.dt_carte(parent, None, vec![])?;
        let v = self.dt_variables(tu, &[("viewKey", format!("String|{PREFIXE}|")), (PRET, "Bool|0|".into())])?;
        let vue = mapv(vec![
            ("m_type", mapv(vec![("id", Value::Int(0))])),
            ("m_initToNull", Value::Int(0)),
            ("m_name", Value::from("selectedView")),
        ]);
        mettre(&mut self.o.t, v, "ReferenceVariables", Value::List(vec![vue]));
        let v = self.remap(v, &[("defaultView", "const.Zero", 0)], pl())?;
        let css = css! { "height" => 36, "margin-bottom" => 6, "overflow" => "visible" };
        let tete = self.dt_titre(v, tx("Joueurs", "Players"), ACTIF, None, css, None)?;
        let (s, r0) = self.trouver(CONTRATS, "tableau du staff", |t, r| t.nom(r) == LISTE_TABLEAU)?;
        let (_, m0) = self.trouver(CONTRATS, "menu des vues du staff", |t, r| t.nom(r) == "table-view-dropdown")?;
        let choix = surcharges(&s.t, m0)
            .into_iter()
            .find_map(|rid| va(s.t.reference(rid)?, &["data", "BindChoicesFunction"]).cloned())
            .ok_or_else(|| absent("choix du menu des vues du staff"))?;

        let o = Tab { haut: 36.0, entete: true, barre: 0, ..Tab::default() };
        let r = self.dt_classement(v, "joueurs", &["joueur"], "average-rating", o)?;
        let d = s.t.sd(r0).ok_or_else(|| absent("tableau du staff"))?;
        let de = |k: &str| d.get(k).cloned().ok_or_else(|| absent(format!("tableau du staff : {k}")));
        for (k, v) in [
            ("InitFunction", vers_nous(&de("InitFunction")?)?),
            ("ContextMenuData", de("ContextMenuData")?),
            ("ScrollViewMode", de("ScrollViewMode")?),
            ("HorizontalScrollerVisibility", Value::Int(0)),
            ("AllowColumnReordering", Value::Int(1)),
            ("AllowColumnResizing", Value::Int(1)),
            ("ViewDropdownName", Value::from("ViewDropdown")),
        ] {
            mettre(&mut self.o.t, r, k, v);
        }
        // le menu : dans l'arbre dès le départ (le tableau le trouve), relié quand PRET passe à vrai
        let env = self.o.t.cloner_externe(&menus.tv, menus.visible, tete, None)?;
        rc::vider_nommer(&mut self.o.t, env, &format!("{PREFIXE}Menu"));
        if let Some(b) = self.o.t.sd_mut(env).and_then(|d| d.get_mut("Binding")) {
            b.set("m_kind", Value::Int(1));
            poser(b, &["m_direct", "Path", "m_path"], Value::from(PRET));
        }
        mettre(&mut self.o.t, env, "InvertDirectBinding", Value::Int(0));
        mettre(&mut self.o.t, env, "AlwaysInstantiate", Value::Int(1));
        self.style(env, css! { "width" => 260, "margin-left" => 24, "flex-shrink" => 0 })?;
        let m = self.greffer(&menus.capitaines, menus.menu_cap, env, vec![])?;
        self.o.t.recaler_parent(m);
        fixer_classes(&mut self.o.t, m, &[]);
        let choix = vers_nous(&choix)?;
        let mut faits = 0;
        for rid in surcharges(&self.o.t, m) {
            let Some(d) = self.o.t.reference_mut(rid).and_then(|x| x.get_mut("data")) else { continue };
            if d.get("BindChoicesFunction").is_some() {
                d.set("BindChoicesFunction", choix.clone());
                d.set("BindChoicesFunction_UxmlAttributeFlags", Value::Int(1));
                faits += 1;
            }
        }
        if faits != 1 {
            return Err(absent("choix du menu des vues"));
        }
        let aide = tx("Clic sur un titre : trier. Clic droit : ajouter ou enlever des stats.", "Click a header to sort. Right-click to add or remove stats.");
        self.dt_fixe(aide, tete, &GRIS, css! { "margin-left" => 18 })?;
        let dl = self.o.t.cloner_externe(&menus.td, menus.delai, v, None)?;
        rc::vider_nommer(&mut self.o.t, dl, &format!("{PREFIXE}Delai"));
        self.style(dl, css! { "position" => "absolute", "width" => 0, "height" => 0 })?;
        mettre(&mut self.o.t, dl, "m_duration", Value::Float(rc::DELAI));
        let ev = mapv(vec![("m_bytes", liste_octets(&ev_liste(&[ev_copier("const.True", PRET)])))]);
        mettre(&mut self.o.t, dl, "TransitionEvents", ev);
        Ok(())
    }

    // ---------- onglet 4
    fn dt_ligue(&mut self, parent: i64) -> Result<()> {
        let (s, r) = self.trouver(TOP_LIGUE, "#BindingTypes", |t, r| t.nom(r) == "BindingTypes")?;
        let stats = stats_de(&s.t, r)?;
        let rm = self.remap(parent, &[("comp", "team.Division", COMPETITION)], css! { "flex-shrink" => 0, "align-self" => "stretch" })?;
        for cinq in stats.chunks(5) {
            let (lg, ecarts) = self.dt_suite(rm, 5, css! { "height" => 150, "flex-shrink" => 0, "margin-bottom" => ECART })?;
            for (stat, e) in cinq.iter().zip(ecarts) {
                let tu = self.dt_carte(lg, None, e)?;
                let n = self.nomme(TOP_LIGUE, "BindingTypes", tu, vec![])?;
                nommer(&mut self.o.t, n, "");
                fixer_classes(&mut self.o.t, n, &[]);
                self.style(n, pl())?;
                if let Some(l) = self.o.t.sd_mut(n).and_then(|d| d.get_mut("ValueVariables")).and_then(Value::as_list_mut) {
                    l.truncate(1);
                }
                fixer_stat(&mut self.o.t, n, *stat)?;
                let li = *self.o.t.enfants(n).first().ok_or_else(|| absent("équipes de la ligue"))?;
                regle_vide(&mut self.o.t, li);
                self.style(li, fus(sp(), css! { "align-self" => "stretch" }))?;
                let mut lignes = self.o.t.sd(li).and_then(|d| d.get("RowTemplate")).cloned().ok_or_else(|| absent("équipes de la ligue"))?;
                lignes.set("m_AssetGUID", Value::from(LIGUE_LIGNES));
                for (k, v) in [
                    ("SetIgnorePickingMode", Value::Int(0)),
                    ("pickingMode", Value::Int(0)),
                    ("NumPreviewElements", Value::Int(1)),
                    ("DynamicElements", Value::Int(1)),
                    ("VerticalScrollerVisibility", Value::Int(2)),
                    ("HorizontalScrollerVisibility", Value::Int(2)),
                    ("RowTemplate", lignes),
                ] {
                    mettre(&mut self.o.t, li, k, v);
                }
            }
        }
        let (bas, _) = self.dt_suite(parent, 5, sp())?;
        let large = |n: f64| css! { "flex-grow" => n, "margin-right" => ECART };
        let tu = self.dt_carte(bas, Some(tx("D'où viennent les buts", "Where the goals come from")), large(5.0))?;
        self.dt_buts(tu)?;
        let tu = self.dt_carte(bas, Some(tx("Blessures de la saison", "Injuries this season")), large(3.0))?;
        self.m_bilan(tu)?;
        for (i, stat) in ["context-team-contract-expiry-date", "context-team-wage", "injury-risk-level-icon-text"].iter().enumerate() {
            let css = if i < 2 { large(2.6) } else { css! { "flex-grow" => 2.6 } };
            self.dt_reglable(bas, &format!("ligue{i}"), stat, css, 0, false)?;
        }
        Ok(())
    }

    /// les morceaux de l'analyse des buts de FM, rangés par nous (son bloc se chevauche) : zones et minutes | types
    fn dt_buts(&mut self, tu: i64) -> Result<()> {
        let v = self.dt_variables(tu, &[(COTE, "Int|0|".into())])?;
        let lg = self.rangee(v, css! { "margin-top" => 4, "margin-bottom" => 10 })?;
        self.dt_boutons(lg, &[tx("Buts marqués", "Goals scored"), tx("Buts encaissés", "Goals conceded")], COTE, 32.0, 16.0)?;
        let sw = self.dt_aiguille(v, COTE, "")?;
        for (marques, chemin) in [(1, "team.GoalAnalysisScoring"), (0, "team.GoalAnalysisConceding")] {
            let c = self.boite(sw, pl(), &[])?;
            let c = self.dt_variables(c, &[("isscoring", format!("Bool|{marques}|")), ("leftalignedassisttyperow", "Bool|1|".into())])?;
            let maps = [("goals", chemin, T_BUTS), ("teamrequestingreport", "game.GameCurrentManagerClubTeam", EQUIPE)];
            let c = self.remap(c, &maps, pl())?;
            let c = self.defile(c, None)?;
            let lg = self.rangee(c, vec![])?;
            let g = self.colonne(lg, fus(sp(), css! { "margin-right" => 2.0 * ECART }))?;
            let d = self.colonne(lg, sp())?;
            self.dt_bloc_buts(g, tx("Zones", "Areas"), css! { "height" => 196, "overflow" => "hidden" }, 12, |t, r| {
                mappings(t, r).iter().any(|m| txt(m, "from") == "context")
            })?;
            self.dt_bloc_buts(g, tx("Minutes", "Minutes"), css! { "height" => 96 }, 0, |t, r| t.template_alias(r) == "GoalTimes")?;
            self.dt_bloc_buts(d, tx("Types de but", "Goal types"), css! { "height" => 330 }, 0, |t, r| typ(t, r) == "StreamedObjectList")?;
        }
        Ok(())
    }

    fn dt_bloc_buts(&mut self, ou: i64, titre: T, css: Css, bas: i32, pred: impl Fn(&Modele, i64) -> bool) -> Result<()> {
        let fixe = |bas: i32| css! { "flex-shrink" => 0, "flex-grow" => 0, "align-self" => "stretch", "margin-bottom" => bas };
        self.dt_fixe(titre, ou, &GRIS, css! { "flex-shrink" => 0, "margin-bottom" => 6 })?;
        let b = self.boite(ou, fus(fixe(bas), css), &[])?;
        self.copier(BUTS_FM, titre.0, b, fixe(0), pred)?;
        Ok(())
    }

    // ---------- onglet 5
    /// (nom, famille) rangés par famille ; clic = son rang dans `variable`
    pub(super) fn dt_choix(&mut self, parent: i64, choix: &[(T, usize)], variable: &str, en_plus: &[(&str, &str)]) -> Result<()> {
        for (f, (nom, couleur)) in FAMILLES.into_iter().enumerate() {
            if !choix.iter().any(|x| x.1 == f) {
                continue;
            }
            self.dt_titre(parent, nom, couleur, None, vec![], None)?;
            for (i, x) in choix.iter().enumerate().filter(|(_, x)| x.1 == f) {
                let css = css! {
                    "height" => 28, "justify-content" => "center", "padding-left" => 13, "flex-shrink" => 0, "overflow" => "hidden",
                    "border-radius" => CARTE_ARRONDI,
                };
                let b = self.boite(parent, css, &[])?;
                let v = self.si_entier(b, variable, OP_EGAL, i as i32)?;
                let v = etendu(&mut self.o, v)?;
                calque(&mut self.o, self.src, v, "", vec![], &[CHOISIE])?;
                self.dt_fixe(x.0, b, &TEXTE_FM, vec![])?;
                let source = format!("{ENTIER}{i}");
                let mut paires = vec![(source.as_str(), variable)];
                paires.extend(en_plus);
                let famille = self.dt_page().famille.filter(|_| variable == DETAIL).map(|serie| format!("{ENTIER}{}", serie(i)));
                paires.extend(famille.as_deref().map(|s| (s, FAMILLE)));
                let ev = self.dt_copies(&paires);
                self.dt_bouton(b, &format!("Stat{i}"), ev)?;
            }
        }
        Ok(())
    }

    /// « Classer par » à gauche ; rend la carte de droite
    pub(super) fn dt_detail(&mut self, parent: i64, stats: &[Stat]) -> Result<i64> {
        let (lg, _) = self.dt_suite(parent, 2, sp())?;
        let css = css! { "flex-grow" => 0, "flex-shrink" => 0, "flex-basis" => 270, "margin-right" => ECART };
        let tu = self.dt_carte(lg, Some(tx("Classer par", "Rank by")), css)?;
        let d = self.defile(tu, None)?;
        self.dt_choix(d, &noms_stats(stats), DETAIL, &[])?;
        self.dt_carte(lg, None, vec![])
    }

    /// tableau(case, rang) de la stat choisie, seul construit ; rend leur boîte
    pub(super) fn dt_stats(&mut self, parent: i64, stats: &[Stat], tableau: impl Fn(&mut Self, i64, usize) -> Result<()>) -> Result<i64> {
        let tu = self.boite(parent, pl(), &[])?;
        let [debut, suite] = self.c_compare(tu, DETAIL, OP_SUP, &format!("{ENTIER}{}", CASES_MAX - 1))?;
        let sw = self.dt_aiguille(debut, DETAIL, "")?;
        for (i, x) in stats.iter().enumerate() {
            let c = if i < CASES_MAX {
                self.boite(sw, pl(), &[])?
            } else {
                let [sinon, oui] = self.c_compare(suite, DETAIL, OP_EGAL, &format!("{ENTIER}{i}"))?;
                // superposées : celles qui ne sont pas choisies laissent passer la souris
                let cadre = self.o.t.parent_de(sinon).ok_or_else(|| absent("parent"))?;
                self.dt_sans_clic(cadre);
                self.dt_sans_clic(sinon);
                oui
            };
            self.dt_titre(c, x.0, FAMILLES[x.2].1, None, css! { "height" => DETAIL_HAUT }, None)?;
            tableau(self, c, i)?;
        }
        Ok(tu)
    }

    fn dt_une_stat(&mut self, parent: i64, i: usize) -> Result<()> {
        let (_, stat, famille) = STATS[i];
        let suite: Vec<&str> = match GROUPES.iter().find(|g| g.contains(&stat)) {
            Some(g) => g.to_vec(),
            None => STATS.iter().filter(|x| x.2 == famille).map(|x| x.1).collect(),
        };
        let colonnes = uniques(std::iter::once(stat).chain(AUTOUR).chain(suite));
        let colonnes: Vec<&str> = std::iter::once("joueur").chain(colonnes.into_iter().take(15)).collect();
        let o = Tab { haut: 36.0, entete: true, barre: 0, ..Tab::default() };
        self.dt_classement(parent, &format!("detail-{stat}"), &colonnes, stat, o)?;
        Ok(())
    }

    // ---------- la page
    /// la page du Petit, réduite pour le Grand et le Moyen
    pub(super) fn dt_tailles(&mut self, parent: i64, remplir: impl Fn(&mut Self, i64) -> Result<()>) -> Result<()> {
        let modes = self.dt_aiguille(parent, MODE_AFFICHAGE, &format!("{}Modes", self.prefixe))?;
        let cases = ZOOMS.iter().map(|_| self.boite(modes, vec![], &["flex-grow-class"])).collect::<Result<Vec<_>>>()?;
        let cadre = self.boite(modes, fus(pl(), css! { "padding" => 10 }), &[])?;
        remplir(self, cadre)?;
        for (z, case) in ZOOMS.into_iter().zip(cases) {
            let c = self.o.t.cloner(cadre, case, None)?;
            self.w_zoomer(c, z)?;
        }
        Ok(())
    }

    /// fond d'écran de FM sous `racine` ; rend la boîte de la page, à côté : ce cadre donne sa matière à ses enfants
    pub(super) fn dt_fond(&mut self, racine: i64, css: Css) -> Result<i64> {
        let fond = self.copier("FigmaBaseToolTemplate", "fond d'écran", racine, vec![], |t, r| t.nom(r) == "Card-frame")?;
        vider(&mut self.o.t, fond);
        self.dt_sans_clic(fond);
        self.style(fond, partout())?;
        self.boite(racine, fus(fus(pl(), css! { "overflow" => "hidden" }), css), &["material-reset"])
    }

    fn dt_construire(&mut self) -> Result<()> {
        let t = &self.o.t;
        // la page est toute la carte : le cadre des pages PC garde une bande vide en haut quand on vient d'un autre genre de page
        let e = t.racine().and_then(|r| t.enfants(r).into_iter().find(|&r| typ(t, r) == "BindingRoot")).ok_or_else(|| absent(CARTE))?;
        vider(&mut self.o.t, e);
        fixer_classes(&mut self.o.t, e, &["base-template-grow"]);
        let nom = self.c.version(PREFIXE, VERSION);
        nommer(&mut self.o.t, e, &nom);
        self.dt_regles(e)?;
        let page = self.dt_fond(e, css! { "padding" => BORD })?;
        let n = format!("Int|{}|", rang(&STATS, "average-rating"));
        let entiers: Vec<String> = (0..STATS.len()).map(|i| format!("{ENTIER}{i}")).collect();
        let mut variables = vec![(ONGLET, "Int|0|".to_string()), (DETAIL, n.clone()), (STAT, n)];
        variables.extend(entiers.iter().enumerate().map(|(i, e)| (e.as_str(), format!("Int|{i}|"))));
        let v = self.dt_variables(page, &variables)?;
        self.dt_tailles(v, |s, cadre| {
            s.dt_bandeau(cadre)?;
            s.dt_onglets(cadre, &[
                tx("Vue d'ensemble", "Overview"), tx("Classements", "Rankings"), tx("Joueurs", "Players"),
                tx("Équipe et ligue", "Team and league"), tx("Stat en détail", "Stat in detail"),
            ])?;
            let sw = s.dt_aiguille(cadre, ONGLET, "")?;
            let case = |s: &mut Self| s.boite(sw, pl(), &[]);
            let b = case(s)?;
            s.dt_ensemble(b)?;
            let b = case(s)?;
            s.dt_classements(b)?;
            let b = case(s)?;
            s.dt_joueurs(b)?;
            let b = case(s)?;
            s.dt_ligue(b)?;
            let b = case(s)?;
            let tu = s.dt_detail(b, &STATS)?;
            s.dt_stats(tu, &STATS, Self::dt_une_stat)?;
            Ok(())
        })
    }

    // ---------- nos cellules
    /// modèle vidé : seulement ses données (nom, type, facultative)
    pub(super) fn dt_racine(&mut self, nom: &str, params: &[(&str, i64, bool)]) -> Result<i64> {
        let haut = self.o.t.racine().ok_or_else(|| absent(nom))?;
        vider(&mut self.o.t, haut);
        let e = self.copier("PlayerNameCell", "paramètre binding", haut, vec![], |t, r| typ(t, r) == "BindingExpect")?;
        vider(&mut self.o.t, e);
        let p0 = self.o.t.sd(e).and_then(|d| d.get("Parameters")).and_then(Value::as_list).and_then(|l| l.first()).cloned();
        let p0 = p0.ok_or_else(|| absent("paramètre binding"))?;
        let l = params.iter().map(|(n, i, facultative)| {
            let mut p = p0.clone();
            p.set("name", Value::from(*n));
            p.set("type", mapv(vec![("id", Value::Int(*i))]));
            p.set("m_serialisedType", Value::Int(*i));
            p.set("isOptional", Value::Int(i64::from(*facultative)));
            p
        });
        let l = Value::List(l.collect());
        sd_set(&mut self.o.t, e, "Parameters", l);
        fixer_classes(&mut self.o.t, e, &[]);
        let nom = self.c.version(&format!("{}{nom}", self.prefixe), self.dt_page().version);
        nommer(&mut self.o.t, e, &nom);
        self.dt_regles(e)?;
        Ok(e)
    }

    /// photo du joueur sur un rond à la couleur de son poste ; clic = la stat en détail (jamais sa fiche, règle du joueur)
    pub(super) fn dt_rond(&mut self, parent: i64, cote: i32, css: Css, clic: bool) -> Result<()> {
        let grand = cote > 60;
        let centre = css! { "flex-shrink" => 0, "align-items" => "center", "justify-content" => "center" };
        let b = self.boite(parent, fus(fus(css! { "width" => cote, "height" => cote }, centre.clone()), css), &[])?;
        if !grand {
            let css = css! {
                "position" => "absolute", "left" => 0, "top" => 0, "width" => cote, "height" => cote, "border-radius" => cote / 2,
                "background-color" => FOND_ROND,
            };
            let f = self.boite(b, css, &[])?;
            self.dt_sans_clic(f);
        }
        self.dt_postes(b, css! { "opacity" => if grand { ROND_COULEUR } else { TRAIT_COULEUR } }, cote / 2, true)?;
        // seule la photo est découpée, 1 px en retrait : le bord visible est celui de la couleur, lissé
        let css = css! { "width" => cote - 2, "height" => cote - 2, "border-radius" => cote / 2 - 1, "overflow" => "hidden" };
        let m = self.boite(b, fus(css, centre), &[])?;
        if grand {
            // le cadre de q_portrait garde sa petite taille : la photo de FM elle-même
            let rm = self.remap(m, &[("person", "binding", TYPE_PERSONNE)], css! { "flex-shrink" => 0 })?;
            self.q_photo(rm, f64::from(cote - 2))?;
        } else {
            self.q_portrait(m, f64::from(cote - 2 * (cote / 26).max(2)))?;
        }
        if clic {
            let ev = self.dt_vers(STAT);
            self.dt_bouton(m, "Photo", ev)?;
        }
        Ok(())
    }

    /// le nom, seul à ouvrir la fiche
    pub(super) fn dt_nom(&mut self, parent: i64, classes: &[&str]) -> Result<()> {
        let css = css! {
            "height" => 24, "flex-shrink" => 1, "min-width" => 0, "justify-content" => "center", "overflow" => "hidden",
            "border-radius" => CARTE_ARRONDI,
        };
        let n = self.boite(parent, css, &[])?;
        self.texte_lie("binding.Name", n, classes, css! { "max-width" => pct(100.0) })?;
        let ev = self.p_fiche_joueur();
        self.dt_bouton(n, "Fiche", ev)
    }

    /// le meilleur, sur la couleur de son poste : grande valeur, « i » + nom, postes | photo
    fn dt_hero(&mut self, note: bool) -> Result<()> {
        let e = self.dt_racine(if note { "HeroNote" } else { "Hero" }, &[("binding", TYPE_PERSONNE, false), ("valeur", 0, true)])?;
        self.style(e, css! { "width" => pct(100.0) })?;
        let css = css! {
            "width" => pct(100.0), "height" => HERO_HAUT, "flex-direction" => "row", "align-items" => "center",
            "padding-top" => TITRE_HAUT, "padding-left" => 16, "padding-right" => 16, "overflow" => "hidden",
        };
        let c = self.boite(e, css, &[])?;
        self.dt_postes(c, css! { "opacity" => HERO_COULEUR }, 0, true)?;
        self.dt_fond_clic(c)?;
        let g = self.colonne(c, fus(sp(), css! { "justify-content" => "center" }))?;
        let v = self.texte_lie("valeur", g, &GROS_CHIFFRE, css! { "font-size" => 68, "flex-shrink" => 0 })?;
        if note {
            self.dt_en_note(v, "valeur")?;
        }
        let lg = self.rangee(g, css! { "align-items" => "center" })?;
        self.p_info(lg)?;
        self.dt_nom(lg, &SOUS_TITRE_LIGNE)?;
        self.texte_lie("binding.PositionCombinedString", g, &GRIS_LIGNE, vec![])?;
        self.p_laisser_passer(g);
        self.dt_rond(c, HERO_PHOTO, css! { "margin-left" => 10 }, true)
    }

    /// le format des notes de FM (2 décimales, virgule de la langue)
    pub(super) fn dt_en_note(&mut self, texte: i64, chemin: &str) -> Result<()> {
        let s = self.source(CELLULE_NOTE.0)?;
        const CIBLE: [&str; 3] = ["m_visualFunction", "m_target", "m_guid"];
        let mut b = s
            .t
            .toutes_refs()
            .filter_map(|x| va(x, &["data", "TextBinding"]))
            .find(|b| va(b, &CIBLE).and_then(Value::as_str).is_some_and(|g| !g.is_empty()))
            .cloned()
            .ok_or_else(|| absent("format des notes"))?;
        let f = path_arg(b.get("m_visualFunction").unwrap_or(&Value::None), chemin)?;
        b.set("m_visualFunction", f);
        sd_set(&mut self.o.t, texte, "TextBinding", b);
        Ok(())
    }

    /// 1re colonne de toutes nos listes : trait et rond à la couleur du poste, « i », nom (clic = fiche)
    fn dt_joueur(&mut self) -> Result<()> {
        let e = self.dt_racine("Joueur", &[("binding", TYPE_PERSONNE, false)])?;
        self.style(e, fus(cent(), css! { "flex-direction" => "row", "align-items" => "center" }))?;
        self.dt_trait(e, 22)?;
        self.dt_rond(e, PHOTO, css! { "margin-right" => 7 }, true)?;
        self.p_info(e)?;
        self.dt_nom(e, &["body-md", "global-text-primary", "content-no-wrap", "content-ellipsis"])
    }

    pub(super) fn dt_trait(&mut self, parent: i64, haut: i32) -> Result<()> {
        let b = self.boite(parent, css! { "width" => 4, "height" => haut, "margin-right" => 7, "flex-shrink" => 0 }, &[])?;
        self.dt_postes(b, css! { "opacity" => TRAIT_COULEUR }, 0, true)
    }

    /// un résultat récent (mêmes valeurs que les barres de FM) : 3 victoire, 2 nul, 0 défaite
    fn dt_forme(&mut self) -> Result<()> {
        let e = self.dt_racine("Forme", &[("teamform", 0, false)])?;
        let [v, n, d] = self.q_lettres();
        for (val, lettre, couleur) in [(3, v, VERT), (2, n, NUL), (0, d, ROUGE)] {
            let c = self.si_entier(e, "teamform", OP_EGAL, val)?;
            self.q_pastille(c, &lettre, couleur, css! { "margin-right" => 5 })?;
        }
        Ok(())
    }

    /// la valeur au format de FM (cellule choisie par STAT, rang dans `stats`), cliquable
    pub(super) fn dt_valeur(&mut self, stats: &[Stat]) -> Result<()> {
        let e = self.dt_racine("Valeur", &[("binding", 0, true), (STAT, 0, true)])?;
        self.style(e, fus(cent(), css! { "justify-content" => "center" }))?;
        let sw = self.dt_aiguille(e, STAT, "")?;
        for x in stats {
            let b = self.boite(sw, fus(pl(), css! { "justify-content" => "center" }), &[])?;
            if let Some(m) = format(x.1) {
                self.cellule(b, m.0, m.1, &[("binding", "binding", 0)], vec![])?;
            }
        }
        let ev = self.dt_vers(STAT);
        self.dt_bouton(e, "Valeur", ev)
    }

    /// carte de classement au choix du joueur
    fn dt_carte_liste(&mut self, vedette: bool) -> Result<()> {
        let stats = if vedette { stats_hero() } else { STATS[..CARTES].to_vec() };
        let e = self.dt_racine(if vedette { "Vedette" } else { "Liste" }, &[("team", EQUIPE, false)])?;
        self.style(e, pl())?;
        let sw = self.dt_aiguille(e, CHOISIR, "")?;
        let corps = self.boite(sw, pl(), &[])?;
        let menu = self.boite(sw, fus(pl(), if vedette { css! { "padding" => 12 } } else { vec![] }), &[])?;
        let choix = self.dt_aiguille(corps, CHOIX, "")?;
        for (titre, stat, famille) in stats.iter().copied() {
            let c = self.boite(choix, pl(), &[])?;
            let c = self.dt_variables(c, &[(STAT, format!("Int|{}|", rang(&STATS, stat)))])?;
            let ouvrir = self.dt_copies(&[("const.One", CHOISIR)]);
            let couleur = FAMILLES[famille].1;
            if vedette {
                let css = |h: f64| css! { "height" => h, "align-self" => "stretch", "overflow" => "hidden", "flex-shrink" => 0 };
                let haut = self.boite(c, css(HERO_HAUT), &[])?;
                let col = format!("hero-{stat}");
                self.dt_classement(haut, &format!("meilleur-{stat}"), &[&col], &col, Tab { haut: HERO_HAUT, ..Tab::default() })?;
                let place = css! { "position" => "absolute", "left" => 12, "right" => 12, "top" => 8 };
                self.dt_titre(haut, titre, couleur, Some(ouvrir), place, None)?;
                // la même liste, remontée d'une ligne : 2e à 5e
                let bas = self.boite(c, fus(css(4.0 * LIGNE), css! { "padding-left" => 8, "padding-right" => 8 }), &[])?;
                let o = Tab { css: css! { "margin-top" => -LIGNE }, ..Tab::default() };
                self.dt_classement(bas, &format!("suite-{stat}"), &["nom", stat], stat, o)?;
                // la colonne de droite : FM élargit les deux en proportion
                let part = 100.0 * largeur(stat) / (LARGEUR_NOM + largeur(stat));
                let ev = self.dt_vers(STAT);
                self.dt_zone_clic(bas, ev, css! { "right" => 0, "top" => 0, "width" => pct(part) })?;
            } else {
                self.dt_titre(c, titre, couleur, Some(ouvrir), vec![], None)?;
                // la cellule est cliquable elle-même : une zone de clic par-dessus prendrait la molette
                let col = if format(stat).is_none() { stat.to_string() } else { format!("v-{stat}") };
                self.dt_classement(c, &format!("cartes-{stat}"), &["nom", &col], &col, Tab { survol: true, ..Tab::default() })?;
            }
        }
        self.dt_menu_choix(menu, tx("Quelle stat ?", "Which stat?"), &noms_stats(&stats))
    }

    /// la liste des choix, à la place du classement ou du nuage
    pub(super) fn dt_menu_choix(&mut self, menu: i64, titre: T, choix: &[(T, usize)]) -> Result<()> {
        let fermer = self.dt_copies(&[("const.Zero", CHOISIR)]);
        self.dt_titre(menu, titre, ACTIF, Some(fermer), vec![], Some(tx("retour", "back")))?;
        let d = self.defile(menu, None)?;
        self.dt_choix(d, choix, CHOIX, &[("const.Zero", CHOISIR)])
    }

    /// carré posé au coin bas gauche (ou `cote` : droite), de côté (valeur - bas) x px / (haut - bas)
    pub(super) fn dt_carre(&mut self, parent: i64, (chemin, bas, haut): Axe, px: f64, cote: &'static str) -> Result<i64> {
        let r = self.copier("PassMapsPlayerIcon", "échelle", parent, vec![], |t, r| {
            typ(t, r) == "SIStyleSetter"
                && t.sd(r).and_then(|d| d.get("BindFunction")).is_some_and(|f| {
                    let f = f.get("m_visualFunction").unwrap_or(f);
                    va(f, &["m_target", "m_guid"]).and_then(Value::as_str) == Some(FN_ECHELLE)
                })
        })?;
        vider(&mut self.o.t, r);
        fixer_classes(&mut self.o.t, r, &[]);
        self.dt_sans_clic(r);
        let mut args = args_de(&self.o.t, r, "BindFunction")?;
        let pente = px / (haut - bas);
        let bouts = [0.0 - bas * pente, (1.0 - bas) * pente];
        for (a, v) in args.iter_mut().filter(|a| a.0 == T_SINGLE).zip(bouts) {
            a.1 = (v as f32).to_le_bytes().to_vec();
        }
        for a in &mut args {
            if a.0.starts_with(T_CHEMIN) {
                a.1 = crate::pouces::chemin_arg(chemin);
            } else if a.0 == T_BOOL {
                a.1 = vec![0]; // la taille va à l'élément, pas à ses enfants
            }
        }
        poser_args(&mut self.o.t, r, "BindFunction", &args);
        self.style(r, vec![("position", Value::from("absolute")), ("bottom", Value::from(0)), (cote, Value::from(0))])?;
        Ok(r)
    }

    fn dt_point(&mut self, nom: &str, x: Axe, y: Axe) -> Result<()> {
        let e = self.dt_racine(nom, &[("binding", TYPE_PERSONNE, false)])?;
        self.style(e, coin())?;
        let v = self.si_entier(e, "binding.minutes.propertyvalue", OP_SUP, 0)?; // a joué
        self.style(v, coin())?;
        for (case, taille) in self.dt_par_taille(v, coin())? {
            let c = self.dt_place(case, taille, x, y)?;
            let bulle = self.dt_survol(c, POINT, true)?;
            self.dt_mini_fiche(bulle)?;
        }
        Ok(())
    }

    /// le point du tracé où est le joueur : un carré pour x, puis un pour y à son bord droit
    pub(super) fn dt_place(&mut self, parent: i64, (w, h): (f64, f64), x: Axe, y: Axe) -> Result<i64> {
        let c = self.dt_carre(parent, x, w, "left")?;
        let b = self.boite(c, fus(coin(), css! { "left" => pct(100.0) }), &[])?;
        self.dt_carre(b, y, h, "left")
    }

    /// la photo (ou un point de couleur), sa bulle au survol ; rend la bulle à remplir
    pub(super) fn dt_survol(&mut self, parent: i64, cote: i32, photo: bool) -> Result<i64> {
        let z = self.copier(INFO_JOUEUR.0, "zone de survol", parent, vec![], |t, r| {
            t.classes(r).iter().any(|c| c == "object-preview-hover-hotspot")
        })?;
        let bulle = crate::notes_installations::bulle_du_i(self.c.l, &mut self.o, z)?.ok_or_else(|| absent("bulle au survol"))?;
        for k in self.o.t.enfants(z) {
            if k != bulle {
                self.o.t.retirer(k);
            }
        }
        vider(&mut self.o.t, bulle);
        fixer_classes(&mut self.o.t, z, &["sitext-hover-cursor"]);
        self.style(z, css! { "position" => "absolute", "left" => -cote / 2, "top" => -cote / 2, "width" => cote, "height" => cote })?;
        if photo {
            self.dt_rond(z, cote, vec![], true)?;
        } else {
            self.dt_postes(z, vec![], cote / 2, false)?;
        }
        Ok(bulle)
    }

    fn dt_mini_fiche(&mut self, parent: i64) -> Result<()> {
        let chemins = DONNEES.map(|c| format!("binding.{c}"));
        let lignes: Vec<(T, &str)> = FICHE.into_iter().zip(chemins.iter().map(String::as_str)).collect();
        self.dt_bulle(parent, &lignes)
    }

    /// photo, nom, poste, puis une ligne par (titre, donnée)
    pub(super) fn dt_bulle(&mut self, parent: i64, lignes: &[(T, &str)]) -> Result<()> {
        let blanc = |f: f64| css! { "color" => [1.0, 1.0, 1.0, f] }; // fond sombre dans tous les thèmes
        let css = css! { "width" => 290, "padding" => 14, "border-radius" => 6, "background-color" => [0.05, 0.063, 0.082, 0.97] };
        let f = self.colonne(parent, css)?;
        let lg = self.rangee(f, css! { "align-items" => "center", "margin-bottom" => 10 })?;
        self.dt_rond(lg, 52, css! { "margin-right" => 12 }, false)?;
        let c = self.colonne(lg, sp())?;
        self.texte_lie("binding.Name", c, &SOUS_TITRE_LIGNE, blanc(1.0))?;
        self.texte_lie("binding.PositionCombinedString", c, &GRIS_LIGNE, blanc(0.7))?;
        for &(titre, chemin) in lignes {
            let lg = self.rangee(f, css! { "height" => 22, "align-items" => "center", "justify-content" => "space-between" })?;
            self.dt_fixe(titre, lg, &GRIS, blanc(0.7))?;
            if chemin == NOTE_SAISON {
                self.cellule(lg, S_NOTE.0, S_NOTE.1, &[("binding", chemin, 0)], vec![])?;
                continue;
            }
            let v = self.texte_lie(chemin, lg, &VALEUR_FM, blanc(1.0))?;
            if chemin.contains("averagerating") {
                self.dt_en_note(v, chemin)?;
            }
        }
        Ok(())
    }
}

pub(super) fn noms_stats(stats: &[Stat]) -> Vec<(T, usize)> {
    stats.iter().map(|x| (x.0, x.2)).collect()
}

fn surcharges(t: &Modele, r: i64) -> Vec<i64> {
    let l = t.elem(r).and_then(|e| e.get("m_SerializedDataOverride")).and_then(Value::as_list).unwrap_or(&[]);
    l.iter().filter_map(|s| va(s, &["m_SerializedData", "rid"]).and_then(Value::as_i64)).collect()
}

/// la même fonction, sur notre collection de vues
fn vers_nous(f: &Value) -> Result<Value> {
    let mut f = f.clone();
    let mut args = arguments_de(&f)?;
    for a in args.iter_mut() {
        let (ty, j) = arg_type(a)?;
        if ty.ends_with("AssetReferenceVisualArg") && a.len() >= j + 33 {
            a[j + 1..j + 33].copy_from_slice(COLLECTION.1.as_bytes());
            poser_arguments(&mut f, &args);
            return Ok(f);
        }
    }
    Err(absent("collection de vues du staff"))
}

// ------------------------------------------------------------------------------------------------- objets partagés
pub const BUNDLES: &[&str] = &[
    "ui-tablefactories_assets_all.bundle",
    "ui-globalnavigation_assets_all.bundle",
    "gamemodules_assets_gameworld.bundle",
    "ui-tableviews_assets_all.bundle",
];
const COL: &str = "uipicker-data-";
/// collection de vues qui ne sert qu'au téléphone
const COLLECTION: Modl = ("RecruitmentSquadContractsViewCollection-PhoneLandscape", "640fcf6777eb10247b8650d3af678f58");
/// ses groupes « Insérer colonne »
const COLLECTION_FM: &str = "FirstTeamSquadAndYouthTeamSquadCollection";
const VUE_MODELE: &str = "FirstTeamTableGeneralInfo";
/// textes de FM : « vue personnalisée »
const VUE_PERSO: (i64, i64) = (24666, 24667);
/// entrée Console recopiée ; début du nom des menus d'équipe
const CONSOLE: &str = "Squad Mindsets";
const EQUIPES_MENU: [&str; 4] = ["First Team", "Youth Team ", "Highest Youth", "Second Highest Youth"];
/// pas « UIPicker… » : club_amical remettrait le menu des clubs d'origine ; le 2e : premiers essais
const ENTREES: [&str; 2] = ["Data equipe UIPicker", "UIPicker Data equipe"];

pub(super) fn liste_mut<'a>(tt: &'a mut Value, chemin: &[&str]) -> Result<&'a mut Vec<Value>> {
    va_mut(tt, chemin).and_then(Value::as_list_mut).ok_or_else(|| absent(chemin.join(".")))
}

pub(super) fn objet(a: &Atelier, nom: &str) -> Result<(i64, Value)> {
    let pid = a.par_nom(nom).ok_or_else(|| absent(nom))?;
    Ok((pid, a.lire(pid)?))
}

/// vrai si l'objet a changé
pub(super) fn poser_objet(a: &mut Atelier, pid: i64, avant: &Value, apres: Value) -> bool {
    let change = !apres.egal_py(avant);
    if change {
        a.poser(pid, apres);
    }
    change
}

/// colonne recopiée : nom, largeur (et minimum), sens du premier tri
pub(super) fn colonne_de(modele: &Value, nom: &str, largeur: f64, croissant: bool) -> Value {
    let mut r = modele.clone();
    r.set("m_id", Value::from(nom));
    r.set("m_defaultWidth", Value::Float(largeur));
    r.set("m_minimumWidth", Value::Float(largeur));
    let sens = comme(modele.get("m_sortAscending"), i64::from(croissant));
    r.set("m_sortAscending", sens);
    r
}

pub(super) fn colonnes_de(tt: &Value) -> HashMap<String, Value> {
    let l = tt.get("m_rowData").and_then(Value::as_list).unwrap_or(&[]);
    l.iter().map(|r| (txt(r, "m_id"), r.clone())).collect()
}

/// stats de FM dont on a une copie (« uipicker-data-… »)
fn colonnes_posees() -> Vec<&'static str> {
    uniques(STATS.iter().map(|x| x.1).chain(VUES.iter().flat_map(|v| v.2.iter().copied())))
}

fn colonnes(a: &mut Atelier, retirer: bool) -> Result<bool> {
    let (pid, avant) = objet(a, "PlayerTableFactory")?;
    let mut tt = avant.clone();
    let lignes = liste_mut(&mut tt, &["m_rowData"])?;
    lignes.retain(|r| !txt(r, "m_id").starts_with(COL));
    if !retirer {
        let de = colonnes_de(&avant);
        let modele = |s: &str| de.get(s).ok_or_else(|| absent(format!("colonne {s}")));
        let liens = |r: &Value| r.get("m_valueBindings").and_then(Value::as_list).map(<[Value]>::to_vec).unwrap_or_default();
        let nom = modele("portrait-name")?;
        let joueur = liens(nom).into_iter().find(|b| txt(b, "from") == "binding").ok_or_else(|| absent("colonne portrait-name"))?;
        for (n, l) in [("nom", LARGEUR_NOM), ("joueur", LARGEUR_JOUEUR)] {
            let mut r = colonne_de(nom, &format!("{COL}{n}"), l, true);
            poser(&mut r, &["m_uxmlRef", "m_AssetGUID"], Value::from(JOUEUR.1));
            r.set("m_valueBindings", Value::List(vec![joueur.clone()]));
            lignes.push(r);
        }
        let croissant = |s: &str| CROISSANT.contains(&s);
        for s in colonnes_posees() {
            let mut r = colonne_de(modele(s)?, &format!("{COL}{s}"), largeur(s), croissant(s));
            // FM en laisse en texte brut : 2.716981132, 5.15
            if let Some(m) = format(s).filter(|m| [CELLULE_DECIMALE, CELLULE_PART].contains(m)) {
                poser(&mut r, &["m_uxmlRef", "m_AssetGUID"], Value::from(m.1));
            }
            lignes.push(r);
        }
        for (i, (_, s, _)) in STATS[..CARTES].iter().enumerate().filter(|(_, x)| format(x.1).is_some()) {
            let mut r = colonne_de(modele(s)?, &format!("{COL}v-{s}"), largeur(s), croissant(s));
            poser(&mut r, &["m_uxmlRef", "m_AssetGUID"], Value::from(VALEUR.1));
            let mut l = liens(&r);
            let mut n = l.first().cloned().ok_or_else(|| absent(format!("colonne {s}")))?;
            n.set("from", Value::from(STAT));
            n.set("to", mapv(vec![("m_path", Value::from(format!("{ENTIER}{i}")))]));
            l.push(n);
            r.set("m_valueBindings", Value::List(l));
            lignes.push(r);
        }
        for (_, s, _) in stats_hero() {
            let mut r = colonne_de(modele(s)?, &format!("{COL}hero-{s}"), HERO_LARGE, false);
            poser(&mut r, &["m_uxmlRef", "m_AssetGUID"], Value::from(if s == "average-rating" { HERO_NOTE.1 } else { HERO.1 }));
            let mut n = liens(&r).first().cloned().ok_or_else(|| absent(format!("colonne {s}")))?;
            n.set("from", Value::from("valeur"));
            r.set("m_valueBindings", Value::List(vec![joueur.clone(), n]));
            lignes.push(r);
        }
    }
    Ok(poser_objet(a, pid, &avant, tt))
}

pub(super) fn rid(v: &Value) -> i64 {
    v.get("rid").and_then(Value::as_i64).unwrap_or(-1)
}

pub(super) fn entree(r: &Value) -> String {
    r.get("data").map(|d| txt(d, "debug_name")).unwrap_or_default()
}

/// une entrée dans le menu de chaque équipe, avec l'équipe et les conditions de ce menu
fn menu(a: &mut Atelier, nom: &str, console: &Value, retirer: bool) -> Result<bool> {
    let (pid, avant) = objet(a, nom)?;
    let mut tt = avant.clone();
    let refs = liste_mut(&mut tt, &["references", "RefIds"])?;
    let nos: Vec<i64> = refs.iter().filter(|r| ENTREES.iter().any(|e| entree(r).starts_with(e))).map(rid).collect();
    refs.retain(|r| !nos.contains(&rid(r)));
    let mut libre = refs.iter().map(rid).max().unwrap_or(0) + 1;
    let mut neuves = Vec::new();
    for s in liste_mut(&mut tt, &["m_submenus"])? {
        let nom = txt(s, "debug_name");
        let v = s.get("PropertyValue").cloned().unwrap_or(Value::None);
        let Some(enfants) = s.get_mut("ChildList").and_then(Value::as_list_mut) else { continue };
        enfants.retain(|c| !nos.contains(&rid(c)));
        if retirer || !EQUIPES_MENU.iter().any(|e| nom.starts_with(e)) {
            continue;
        }
        let mut n = console.clone();
        n.set("rid", Value::Int(libre));
        let d = n.get_mut("data").ok_or_else(|| absent("entrée Console"))?;
        d.set("debug_name", Value::from(format!("{} v{VERSION}", ENTREES[0])));
        let p = d.get_mut("PropertyValue").ok_or_else(|| absent("entrée Console"))?;
        p.set("m_displayValue", mapv(vec![("GameID", Value::Int(LIBELLE_MENU))]));
        p.set("m_indicatorType", Value::Int(TYPE_DATA));
        for k in ["m_validForHumanJobState", "m_conditionGates", "m_conditionArgs", "m_objectUniqueIDBindingPath"] {
            p.set(k, v.get(k).cloned().ok_or_else(|| absent(format!("menu {nom} : {k}")))?);
        }
        p.set("m_validForProductType", Value::Int(1));
        let arguments = va(&v, &["m_openEvent", "m_argumentBindings"]).and_then(Value::as_list).unwrap_or(&[]);
        let equipe = arguments.iter().filter(|a| txt(a, "name") == "team").cloned().collect();
        poser(p, &["m_openEvent", "m_argumentBindings"], Value::List(equipe));
        neuves.push(n);
        enfants.insert(enfants.len().min(1), mapv(vec![("rid", Value::Int(libre))]));
        libre += 1;
    }
    if !retirer && neuves.is_empty() {
        return Err(absent(format!("menu {nom} : équipes")));
    }
    liste_mut(&mut tt, &["references", "RefIds"])?.extend(neuves);
    Ok(poser_objet(a, pid, &avant, tt))
}

/// « Insérer colonne » sans les entrées à Requirement (Efficacité tactique, éditeur) : copiées dans une autre collection,
/// elles font planter l'écran Tactiques
fn sans_condition(tt: &mut Value) -> Result<()> {
    let liee = |e: &Value| va(e, &["Requirement", "m_PathID"]).and_then(Value::as_i64).is_some_and(|p| p != 0);
    let refs = liste_mut(tt, &["references", "RefIds"])?;
    let otes: Vec<i64> = refs.iter().filter(|r| r.get("data").is_some_and(liee)).map(rid).collect();
    refs.retain(|r| !otes.contains(&rid(r)));
    let menu_propre = |e: &mut Value| {
        if let Some(l) = e.get_mut("ChildList").and_then(Value::as_list_mut) {
            l.retain(|c| !otes.contains(&rid(c)));
        }
    };
    refs.iter_mut().filter_map(|r| r.get_mut("data")).for_each(menu_propre);
    let haut = liste_mut(tt, &["m_contextMenuData"])?;
    haut.retain(|e| !liee(e));
    haut.iter_mut().for_each(menu_propre);
    Ok(())
}

/// « Insérer colonne » : nos colonnes quand elles existent, sinon FM ne voit pas qu'une stat est déjà dans la vue
fn nos_colonnes(tt: &mut Value) -> Result<()> {
    let a_nous = colonnes_posees();
    for r in liste_mut(tt, &["references", "RefIds"])? {
        let Some(d) = r.get_mut("data") else { continue };
        let id = txt(d, "PropertyValue");
        if a_nous.contains(&id.as_str()) {
            d.set("PropertyValue", Value::from(format!("{COL}{id}")));
        }
    }
    Ok(())
}

/// collection de vues du téléphone, réécrite : nos 3 vues, vues perso, « Insérer colonne » de l'effectif
fn vues(a: &mut Atelier, orig: &Atelier, retirer: bool) -> Result<bool> {
    let origine = |nom: &str| objet(orig, nom);
    let (pid, mut tt) = origine(COLLECTION.0)?;
    let mut objets = VUES.iter().map(|v| origine(v.0)).collect::<Result<Vec<_>>>()?;
    if !retirer {
        let fm = origine(COLLECTION_FM)?.1;
        for k in ["m_contextMenuData", "references"] {
            tt.set(k, fm.get(k).cloned().ok_or_else(|| absent(COLLECTION_FM))?);
        }
        sans_condition(&mut tt)?;
        nos_colonnes(&mut tt)?;
        let texte = |n: i64| mapv(vec![("GameID", Value::Int(n))]);
        tt.set("m_customViewDisplayName", texte(VUE_PERSO.0));
        tt.set("m_customViewNamePrefix", texte(VUE_PERSO.1));
        let rangs = tt.get("m_tableViewSettings").and_then(Value::as_list).unwrap_or(&[]).to_vec();
        let modele = origine(VUE_MODELE)?.1;
        let colonne = va(&modele, &["m_tableView", "m_tableConfig"])
            .and_then(Value::as_list)
            .and_then(|l| l.iter().find(|c| txt(c, "m_columnID") == "age"))
            .cloned()
            .ok_or_else(|| absent(VUE_MODELE))?;
        let mut reglages = Vec::new();
        for ((pid, vt), (nom, numero, cols)) in objets.iter_mut().zip(VUES) {
            let r = rangs.iter().find(|e| va(e, &["PropertyValue", "m_PathID"]).and_then(Value::as_i64) == Some(*pid));
            // vue d'une autre collection : la ligne de réglage de la première
            let mut r = r.or(rangs.first()).cloned().ok_or_else(|| absent(nom))?;
            poser(&mut r, &["PropertyValue", "m_PathID"], Value::Int(*pid));
            r.set("DisplayValue", texte(numero));
            reglages.push(r);
            poser(vt, &["m_tableView", "m_viewName"], texte(numero));
            let mut cfg: Vec<Value> = std::iter::once("joueur")
                .chain(cols.iter().copied())
                .map(|c| {
                    let mut k = colonne.clone();
                    k.set("m_columnID", Value::from(format!("{COL}{c}")));
                    let l = if c == "joueur" { LARGEUR_JOUEUR } else { largeur(c) };
                    poser(&mut k, &["m_columnMetadata", "m_widthOverride"], Value::Float(l));
                    k
                })
                .collect();
            crate::colonnes_reglables::minimums_petits(&mut cfg);
            poser(vt, &["m_tableView", "m_tableConfig"], Value::List(cfg));
        }
        tt.set("m_tableViewSettings", Value::List(reglages));
    }
    let mut change = false;
    for (pid, apres) in std::iter::once((pid, tt)).chain(objets) {
        let avant = a.lire(pid)?;
        change |= poser_objet(a, pid, &avant, apres);
    }
    Ok(change)
}

pub fn autres(a: &mut [Atelier], o: &[Option<Atelier>], retirer: bool, _classique: bool) -> Result<Vec<String>> {
    let console = objet(&a[1], "SquadSubtabs")?.1;
    let console = va(&console, &["references", "RefIds"]).and_then(Value::as_list).unwrap_or(&[]).iter().find(|r| entree(r) == CONSOLE);
    if console.is_none() && !retirer {
        return Err(absent("menu : entrée Console"));
    }
    let console = console.cloned().unwrap_or(Value::None);
    let mut faits = Vec::new();
    let mut fait = |quoi: &str, change: bool| {
        if change {
            faits.push(format!("Data équipe : {quoi}"));
        }
    };
    fait("colonnes", colonnes(&mut a[0], retirer)?);
    fait("menu de l'effectif", menu(&mut a[1], "SquadSubtabs", &console, retirer)?);
    fait("menu des clubs", menu(&mut a[2], "ClubEntitySubtabs", &console, retirer)?);
    fait("vues", vues(&mut a[3], o[3].as_ref().ok_or_else(|| absent("vues d'origine"))?, retirer)?);
    Ok(faits)
}

// ------------------------------------------------------------------------------------------------- pose
/// « Data » au lieu de « Stats » sur nos entrées de menu ; partagé par les deux pages : posé tant que l'une est là
pub(super) fn libelle(c: &Contexte, src: Option<&Sources>) -> Result<Vec<Ecrit>> {
    let pose = |t: &Modele| a_nom(t, NOM_LIBELLE);
    let actuel = c.actuel(LIGNE_MENU)?;
    if src.is_some() == pose(&actuel.t) {
        return Ok(vec![]);
    }
    let mut o = c.original(LIGNE_MENU, &pose)?;
    if let Some(src) = src {
        let texte = premier(&o.t, None, |r| o.t.nom(r) == "NavEntry").ok_or_else(|| absent("texte de la ligne de menu"))?;
        let parent = o.t.parent_de(texte).ok_or_else(|| absent("texte de la ligne de menu"))?;
        let place = index_de(&o.t, parent, texte);
        // l'interrupteur de FM choisit par rang : une seule boîte, à la même place
        let b = vide(&mut o, src, parent, NOM_LIBELLE)?;
        o.t.deplacer(b, parent, Some(place))?;
        let fm = visible_entier(&mut o, src, b, "subtab.Type", OP_DIFFERENT, TYPE_DATA as i32, "")?;
        let nous = visible_entier(&mut o, src, b, "subtab.Type", OP_EGAL, TYPE_DATA as i32, "")?;
        let x = text_static(&mut o.t, texte, nous, "Data", None)?;
        sd_set(&mut o.t, x, "name", Value::from(""));
        o.t.deplacer(texte, fm, None)?;
    }
    ecrire(o, None)
}

fn marque(t: &Modele) -> bool {
    a_prefixe(t, PREFIXE)
}

/// un assembleur par modèle, sur l'original
pub(super) fn page<'a>(
    c: &'a Contexte<'a>, src: &'a Sources, modele: &str, prefixe: &'static str, faire: impl FnOnce(&mut P<'a>) -> Result<()>,
) -> Result<Vec<Ecrit>> {
    let mut p = P::new(c.original(modele, &|t| a_prefixe(t, prefixe))?, src, c, prefixe);
    p.remap_de = Some(RAPPORT);
    faire(&mut p)?;
    ecrire(p.o, Some(src))
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let src = c.sources()?;
    let mut e = page(c, &src, CARTE, PREFIXE, |p| p.dt_construire())?;
    e.extend(page(c, &src, HERO.0, PREFIXE, |p| p.dt_hero(false))?);
    e.extend(page(c, &src, HERO_NOTE.0, PREFIXE, |p| p.dt_hero(true))?);
    e.extend(page(c, &src, JOUEUR.0, PREFIXE, |p| p.dt_joueur())?);
    e.extend(page(c, &src, FORME.0, PREFIXE, |p| p.dt_forme())?);
    e.extend(page(c, &src, VALEUR.0, PREFIXE, |p| p.dt_valeur(&STATS[..CARTES]))?);
    e.extend(page(c, &src, LISTE.0, PREFIXE, |p| p.dt_carte_liste(false))?);
    e.extend(page(c, &src, VEDETTE.0, PREFIXE, |p| p.dt_carte_liste(true))?);
    let minutes = ("binding.minutes.propertyvalue", 0.0, MINUTES_MAX);
    e.extend(page(c, &src, P_NOTE.0, PREFIXE, |p| p.dt_point("PointNote", minutes, ("binding.averagerating", NOTE.0, NOTE.1)))?);
    e.extend(page(c, &src, P_AGE.0, PREFIXE, |p| p.dt_point("PointAge", ("binding.Age", AGE.0, AGE.1), minutes))?);
    e.extend(c.remettre(&[ANCIEN], &marque)?.2);
    e.extend(libelle(c, Some(&src))?);
    Ok((true, vec![format!("page Data équipe : {} modèles", MODELES.len())], e))
}

pub fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    let (ok, msgs, mut e) = c.remettre(&[&MODELES[..], &[ANCIEN]].concat(), &marque)?;
    if !a_prefixe(&c.actuel(super::data_competition::CARTE)?.t, super::data_competition::PREFIXE) {
        e.extend(libelle(c, None)?);
    }
    Ok((ok, msgs, e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listes_de_stats() {
        let ids: Vec<&str> = STATS.iter().map(|x| x.1).collect();
        assert_eq!(uniques(ids.iter().copied()).len(), ids.len(), "stat en double");
        for g in GROUPES {
            assert!(g.iter().all(|s| ids.contains(s)), "groupe : {g:?}");
        }
        for v in VUES {
            assert_eq!(uniques(v.2.iter().copied()).len(), v.2.len(), "colonne en double : {}", v.0);
        }
        let noms: Vec<&str> = VUES.iter().map(|v| v.0).collect();
        assert_eq!(uniques(noms).len(), VUES.len(), "vue en double");
    }
}
