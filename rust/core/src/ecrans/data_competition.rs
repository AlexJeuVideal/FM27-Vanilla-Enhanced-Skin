//! Page « Data du championnat » (essai Python essai_data_competition v6, validé en jeu) : une entrée « Data » dans
//! Compétition > Stats. 6 onglets : Vue d'ensemble, Classements, Joueurs (VUES), Nuages (deux, au choix parmi DUOS), Stat en détail, Équipes.
//! Clic (règle du joueur) : une stat, une tuile ou une photo = tous les joueurs classés sur cette stat ; seul le NOM ouvre la
//! fiche. Briques `dt_` : data_equipe.rs.
//!
//! Le panneau de téléphone CompetitionSitePlayerStatsDetailsCard, qu'aucun écran PC n'ouvre, est réécrit et reçoit `comp` ; nos
//! cellules prennent des modèles de FM que rien ne cite (MODELES).
//! - Joueurs = comp.PlayerStats.Players : FM choisit la liste par la variable `type` (numéros : technique\numeros_stats.md).
//! - Stats de LA compétition : seulement la valeur de la liste (`statvalue`) et ses deux annexes, choisies par FM ; toute la page
//!   s'en sert. `binding.player` (joueur entier) = ses totaux TOUTES compétitions : identité, âge et poste seulement.
//! - Toutes les stats d'un joueur dans LA compétition : `player.SeasonStatsList` a une ligne par compétition ; on n'affiche que celle
//!   dont le `Competition.UniqueId` est celui de la page (C_RANG).
//! - Les `…SortOrder` sont ces nombres multipliés par 100 (VU en jeu : note 7,90 = 790). Barres, couleurs et nuages les lisent.
//! - Barres = carrés dont le côté suit la stat (échelle fixe), dans une bande de BARRE px.

use super::data_equipe::*;
use super::portail::{nommer, ALTERNEE, CHOISIE, GAUCHE_A_DROITE};
use super::*;
use crate::hierarchie::{OP_EGAL, OP_SUP};
use crate::moneyball::{args_de, poser_args, T_CHEMIN};

// ------------------------------------------------------------------------------------------------- réglages
/// l'essai Python était en v6
const VERSION: i64 = 19;
/// un `…SortOrder` vaut la stat multipliée par
const FOIS: f64 = 100.0;
/// variable : rang du nuage dans DUOS
pub(super) const DUO: &str = "uipicker-datac-duo";
const V: &str = "ligne.StatValueSortOrder";
const A1: &str = "ligne.ContextStatValue1SortOrder";
const A2: &str = "ligne.ContextStatValue2SortOrder";
/// px : grand tableau, équipes
const LIGNE_GEANTE: f64 = 33.0;
/// hauteur de ce qui pousse un tiret hors de sa case : large, au cas où FM tasse la liste (comme le rang de la fiche)
const POUSSE: f64 = 4.0 * LIGNE_GEANTE;
const LIGNE_EQUIPE: f64 = 29.0;
/// px, hauteur du 1er, du 2e, du 3e
const PODIUM: [f64; 3] = [232.0, 196.0, 196.0];
/// px, dans une petite tuile : le 1er, puis les 2e et 3e
const TUILE: (f64, f64) = (56.0, 26.0);
const BARRE: i32 = 18;
/// (valeur au bout de la barre, px) : buts + passes décisives ; écart buts - xG, de chaque côté
const DECISIF: (f64, f64) = (50.0, 225.0);
const ECART_XG: (f64, f64) = (10.0, 120.0);
/// px : la plus courte barre, pour que son chiffre se lise
const BARRE_MIN: i32 = 18;
/// un voile bleu de plus à chaque palier
const MURS: [i32; 12] = [5, 10, 15, 20, 25, 30, 40, 50, 60, 80, 100, 130];
/// px : place d'une pastille de note
const NOTE_PLACE: (f64, f64) = (60.0, 24.0);
/// px : côté au plus d'un palier de couleur
const PALIER: i32 = 130;
/// px, grand tableau : poste, âge, stat du classement, puis chaque stat
const POSTE_LARGE: f64 = 120.0;
const AGE_LARGE: f64 = 50.0;
const RANG_LARGE: f64 = 150.0;
/// la ligne entière ; FM l'élargit à la place disponible, les colonnes se partagent le reste
const SAISON_LARGE: f64 = 1300.0;
const TITRES_SAISON: f64 = 28.0;
/// au plus : l'échelle des nuages est celle d'un championnat, au-dessus celle d'une coupe (moins de matchs)
const EQUIPES_LIGUE: i32 = 30;
/// lignes par colonne de « Meilleures notes »
const NOTES: f64 = 13.0;
/// px, dans un nuage
const PHOTO_NUAGE: i32 = 38;
const POINT: i32 = 14;
const NOM_LARGE: f64 = 215.0;
const ORANGE_LIGNE: [f64; 4] = [0.93, 0.56, 0.08, 0.18];
const BARRE_VERTE: [f64; 4] = [0.16, 0.66, 0.42, 0.75];
const BARRE_ROUGE: [f64; 4] = [0.84, 0.26, 0.25, 0.75];
/// une tuile de « Les meilleurs », puis la carte
const BLOC: f64 = 30.0 + TUILE.0 + 2.0 * TUILE.1 + 6.0;
const MEILLEURS: f64 = TITRE_HAUT + 4.0 + 2.0 * (BLOC + 8.0) + 24.0;

pub(super) const PREFIXE: &str = "UIPickerDataComp";
pub(super) static PAGE: Page = Page {
    version: VERSION,
    nuages: [(1025.0, 860.0), (1045.0, 900.0), (1130.0, 1000.0)],
    detail: "const.Four",
    famille: Some(serie),
};

// ------------------------------------------------------------------------------------------------- morceaux de FM
pub(super) const CARTE: &str = "CompetitionSitePlayerStatsDetailsCard";
/// BindTwoIntPropertyComparisonToSwitch
const FN_EGAUX: &str = "0ab972d3f1b7a954295e2ae05b133c98";
const PANNEAU_GUID: &str = "6583f361b834b144cb7eaff2b12b58df";
const JOUEURS_FM: (&str, &str) = ("CompetitionSitePlayerStatsTableFactory", "cc12d70f0dd1a614795e4d4a75f4bd69");
const EQUIPES_FM: (&str, &str) = ("CompetitionSiteTeamStatsTableFactory", "db978bbaf574b264e96d280acb81a038");
const T_LISTE: i64 = 1668313964;
const T_LIGNE: i64 = 879638394;
const T_EQUIPES: i64 = 1129534540;
const T_VALEUR: i64 = 1513318467;
const T_FILTRE: i64 = 1718185076;
/// la ligne de stats d'un joueur dans une compétition
const T_SAISON: i64 = 2036487033;
const COMPETITION: i64 = 1145176089;

/// (modèle de FM cité nulle part, son guid)
type Modl = (&'static str, &'static str);
const JOUEUR: Modl = ("ClubHistoryRecordsAllTimeSelectionBlock", "aaddbdd8dd3290940a93155f7298bc3c");
const C_TEXTE: Modl = ("CompetitionClubsListRow", "7d7dc8b3b978e304b8536445e807ec18");
const C_MUR: Modl = ("PlayerContractTileRow", "d8e67f8798c7b5443953d5a66de1fce0");
const C_NOTE: Modl = ("HierarchyPicWithTitleAndNumber", "efd1e3b995768f344a44c4b36b252027");
const C_PODIUM: Modl = ("ManagerPrinciples", "8eb5aadce44949f4c88cbece312fdd5d");
const C_TUILE: Modl = ("NationAndRankingRowSorted", "517fcc698c8a96e42a2e455bb9beafb4");
const C_DECISIF: Modl = ("NationCellSummaryFixWidth", "319cf996437ccc74ca8549df538498ca");
const C_ECART: Modl = ("NationalShortlistCell", "b9b71075ab7e02c4b8678c898c51c81b");
const C_EQUIPE: Modl = ("PrincipleInformationBlock_4x2", "b4b9824b9c85af84782566cdc22a5040");
const C_NUAGE: Modl = ("TeamReportTeamAnalyticsCard", "52f5304b982f13f47be02534a1b6627e");
const C_LISTE: Modl = ("PersonNameRow", "3d62e852f8eda98499366f705414f03e");
const C_GROS: Modl = ("NationInfoDerbiesRow", "a635db6da415649469d6ad326d02da4a");
const C_SAISON: Modl = ("PlayerPortraitNamePriceCell", "34fc410c8f9e9744887fe535a1fe6792");
const C_NOTE_SAISON: Modl = ("PivotalMomentPlayerNameRow", "da7e5c367fba5e446b50730c906673fc");
/// un joueur dans un nuage : la ligne de la liste, puis sa ligne de saison
const C_POINT: Modl = ("SmallNationFlagAndTextTableCell", "8c26227fe1f93394cb8783146a8dda33");
/// la bulle à part : FM relit tout le modèle d'un point pour chaque joueur, il doit rester petit
const C_BULLE: Modl = ("TeamReportAnalystObservationsCard", "6dd212623d2630b4abb7c1237eb59fb2");
const C_POINT_SAISON: Modl = ("ProgressBarTextCell", "3c5effa5205e51845a50decb364cef30");
/// les colonnes du grand tableau, un modèle par série (SAISON) : une ligne ne lit que le sien
const C_RANGS: [Modl; 10] = [
    ("YouthReportSitePerformanceCard", "ed8a0e8c1aac7b24aaac90de8dde3ea5"),
    ("YouthReportSiteLoansCard", "7fe6c86053061444ab03a20b4229f368"),
    ("YouthReportSiteUnder18Card", "5e22523beb2204345908f467792cf018"),
    ("TeamReportPastMeetingsCard", "8989a346d8168874382cb34efae0eabd"),
    ("TeamReportScoutObservationsCard", "c5f166cb5c029d64c859308c39e793c4"),
    ("TeamReportTacticalSetupCard", "95b002a46c4d971459dfcbc4381582b7"),
    ("NationSiteCompetitionsCard", "cfd3f8c98357a9046bee41740597a1c2"),
    ("ClubSitePlayersCard", "6e8745144c71cc84589d041213751c90"),
    ("ClubSiteTransfersCard", "a6e5616669ea55045af559782ba1b9d7"),
    ("NationInfoRivalsRow", "9897780a7d2b9fb4680746884d4d6f5a"),
];
/// le grand tableau, le même pour Joueurs et Stat en détail
const C_TABLEAU: Modl = ("NationSiteAboutTheNationCard", "c12db2751739a3f4fb6df5f3419e07a9");
/// leurs titres
const C_TITRES: Modl = ("NationSiteNewsCard", "27b6ef8cdae1c78448d0d46074f90259");
const CELLULES: [Modl; 19] =
    [JOUEUR, C_TEXTE, C_MUR, C_NOTE, C_PODIUM, C_TUILE, C_DECISIF, C_ECART, C_EQUIPE, C_NUAGE, C_LISTE, C_GROS, C_SAISON, C_NOTE_SAISON, C_POINT, C_POINT_SAISON, C_BULLE, C_TITRES, C_TABLEAU];
/// portaient nos cellules avant, rendus à FM : MatchDugout… (affichés pendant les matchs)
const ANCIENS: [&str; 11] = [
    // jusqu'à la v10
    "MatchDugoutEvent_MatchAnalysis_4x4", "MatchDugoutEvent_MatchMomentum_4x8", "MatchDugoutEvent_Substitution_4x4",
    "MatchDugoutEvent_PassMap_4x8", "MatchDugoutEvent_Substitution_4x2", "MatchDugoutEvent_MatchMomentum_4x4",
    "MatchDugoutEvent_PassMap_4x2", "MatchDugoutEvent_xGStory_4x4", "MatchDugoutEvent_xGStory_4x8",
    "MatchDugoutEvent_ScoreUpdate_4x8", "MatchDugoutEvent_ShotChart_4x2",
];

// ------------------------------------------------------------------------------------------------- stats
/// celles de Data équipe que FM compte par compétition
/// absentes de l'écran de l'équipe ; à la fin : le choix du joueur est gardé par rang
const ICI: [Stat; 2] = [(tx("Arrêts", "Saves"), "arrets", GAR), (tx("Fautes / 90", "Fouls / 90"), "fautes-90", DEF)];

fn stats() -> Vec<Stat> {
    let ici = |x: &Stat| if x.1 == "stats-game-win-ratio" { (NOM_VICTOIRES, x.1, x.2) } else { *x };
    STATS.iter().filter(|x| numero(x.1).is_ok()).map(ici).chain(ICI).collect()
}

/// celles des cartes ; mêmes rangs que `stats`
fn stats_cartes() -> Vec<Stat> {
    let mut l = stats();
    l.retain(|x| STATS[..CARTES].iter().any(|y| y.1 == x.1));
    l
}

/// numéro de la stat dans la compétition ; « % de victoires » n'y existe pas : matchs gagnés (NOM_VICTOIRES)
fn numero(stat: &str) -> Result<i64> {
    Ok(match stat {
        "goals" => 2,
        "arrets" => 103,
        "fautes-90" => 86,
        "stats-goals-per90" => 72,
        "expected-goals" => LISTE_XG,
        "expected-goals-overperformance" => LISTE_TUEURS,
        c!("shots") => 46,
        c!("shots-on-target") => 47,
        c!("shots-on-target-ratio") => 16,
        c!("dribbles-made") => LISTE_DRIBBLES,
        c!("clear-cut-chances-created") => 54,
        "assists" => 5,
        c!("assists-per90") => 73,
        "expected-assists" => 69,
        c!("key-passes") => 23,
        c!("progressive-passes") => 126,
        c!("passes-completed") => 101,
        c!("pass-completion-ratio") => 13,
        c!("crosses-completed") => 102,
        c!("tackles-completed") => 63,
        c!("tackle-completion-ratio") => 91,
        c!("interceptions") => 26,
        c!("clearances") => 70,
        c!("blocks") => 64,
        c!("headers-won") => 52,
        c!("headers-won-ratio") => 30,
        c!("possession-won-per90") => 93,
        "stats-clean-sheets" => 20,
        c!("pressures-completed") => 129,
        c!("distance-covered") => 17,
        c!("sprints-per90") => 132,
        "stats-minutes" => 56,
        "apps" => 1,
        "average-rating" => 27,
        "stats-player-of-the-match" => 12,
        "stats-game-win-ratio" => 8,
        "yellow-cards" => 10,
        "expected-goals-per90" => 74,
        "non-penalty-expected-goals" => 109,
        "non-penalty-expected-goals-per90" => 110,
        c!("shots-per90") => 76,
        c!("shots-on-target-per90") => 77,
        c!("converstion-rate") => 55,
        c!("expected-goals-per-shot") => 78,
        "stats-minutes-per-goal" => 19,
        c!("dribbles-made-per90") => 15,
        "stats-penalties-scored" => 4,
        "stats-penalties-scored-ratio" => 130,
        c!("offsides") => 21,
        "expected-assists-per90" => 75,
        c!("chances-created-per90") => 113,
        c!("key-passes-per90") => 81,
        c!("open-play-key-passes-per90") => 133,
        c!("progressive-passes-per90") => 134,
        c!("passes-attempted") => 79,
        c!("passes-completed-per90") => 124,
        c!("crosses-attempted") => 82,
        c!("crosses-completed-per90") => 123,
        c!("crosses-completion-ratio") => 22,
        c!("possession-lost-per90") => 88,
        c!("tackles-completed-per90") => 14,
        c!("tackles-attempted") => 89,
        c!("key-tackles") => 24,
        c!("interceptions-per90") => 92,
        c!("clearances-per90") => 96,
        c!("blocks-per90") => 94,
        c!("shots-blocked-defending") => 53,
        c!("headers-attempted") => 51,
        c!("headers-won-per90") => 95,
        c!("key-headers-per90") => 112,
        c!("mistakes-leading-to-goal") => 29,
        c!("pressures-attempted") => 128,
        c!("distance-covered-per90") => 18,
        "stats-starting-appearances" => 45,
        "stats-fouls-made" => 84,
        "stats-fouls-against" => 85,
        "stats-red-cards" => 11,
        c!("save-ratio") => 71,
        c!("expected-save-percentage") => 105,
        c!("expected-goals-prevented") => 106,
        c!("expected-goals-prevented-per90") => 118,
        "stats-total-saves-per90" => 100,
        "stats-conceded" => 3,
        "stats-conceded-per90" => 35,
        "stats-clean-sheets-per90" => 119,
        c!("saves-held") => 48,
        c!("saves-parried") => 49,
        c!("saves-tipped") => 50,
        "stats-penalties-saved" => 57,
        "stats-penalties-faced" => 59,
        _ => return Err(absent(format!("numéro de la stat {stat}"))),
    })
}

/// annexes : matchs, buts
const LISTE_XG: i64 = 68;
/// annexes : passes décisives, buts
const LISTE_DRIBBLES: i64 = 62;
/// buts - xG : que les joueurs au-dessus de leurs xG, puis que ceux en dessous (valeurs négatives)
const LISTE_TUEURS: i64 = 107;
const LISTE_CROQUEURS: i64 = 108;
const NOM_VICTOIRES: T = tx("Matchs gagnés", "Matches won");

/// colonnes du grand tableau : titre, stat du tri, donnée de la ligne de saison, cellule de FM (sinon le nombre tel quel)
type Saison = (T, &'static str, &'static str, Option<Modl>);
const S_MATCHS: Modl = ("PlayerAppearancesSeasonStatsCell", "d62f567a6989e5b47b17bf15679d4873");
pub(super) const S_NOTE: Modl = ("SmallPlayerRatingCell", "ea1fd3f918a96a048b7b079b5550bdaa");
const S_VIRGULE: Modl = ("SmallStandardFractionLabelCell", "5443f0ef7a4d327428c39efe8bf09161");
const S_POURCENT: Modl = ("StandardDataDisplayPercentageCellCentered", "007f6f2806638e24398f1e35f376f66c");
const S_CADRES: Modl = ("SmallDataDisplayPercentageCell", "9d300f0a7503ddb448209b9532f680cd");
macro_rules! d {
    ($x:literal) => {
        concat!("binding.SeasonStats.SeasonStatsSelectedCompetitionsData.", $x)
    };
}
/// une série par famille (FAMILLES), puis celles de VUES. « d! » : écran FM PlayerSeasonStatsMoreDetailsBlock, plus complet que la ligne de saison ; stat vide : pas de classement
const SAISON: [[Saison; 17]; 10] = [
    // Attaque
    [
        (tx("Matchs", "Apps"), "apps", "saison", Some(S_MATCHS)),
        (tx("Note", "Rating"), "average-rating", "saison.AverageRating", Some(S_NOTE)),
        (tx("Buts", "Goals"), "goals", "saison.goals", None),
        (tx("xG", "xG"), "expected-goals", "saison.expectedgoals", Some(S_VIRGULE)),
        (tx("xG / 90", "xG / 90"), "expected-goals-per90", d!("ExpectedGoalsPer90"), Some(S_VIRGULE)),
        (tx("Min / but", "Mins / goal"), "stats-minutes-per-goal", d!("MinutesPerGoal"), Some(S_VIRGULE)),
        (tx("Tirs", "Shots"), c!("shots"), d!("OverallShots"), None),
        (tx("Cadrés", "On target"), c!("shots-on-target"), d!("ShotsOnTarget"), None),
        (tx("Cadrés / 90", "On tgt / 90"), c!("shots-on-target-per90"), d!("ShotsOnTargetPer90"), Some(S_VIRGULE)),
        (tx("% cadrés", "On tgt %"), c!("shots-on-target-ratio"), "saison.shotsontargetpercentage", Some(S_CADRES)),
        (tx("Dribbles", "Dribbles"), c!("dribbles-made"), "saison.dribblesmade", None),
        (tx("Drib. / 90", "Drib. / 90"), c!("dribbles-made-per90"), d!("DribblesMadePer90"), Some(S_VIRGULE)),
        (tx("Passes D.", "Assists"), "assists", "saison.assists", None),
        (tx("Penaltys", "Penalties"), "stats-penalties-scored", "saison.penaltiesscored", None),
        (tx("Hors-jeu", "Offsides"), c!("offsides"), d!("Offsides"), None),
        (tx("Fautes sub.", "Fouls won"), "stats-fouls-against", d!("FoulsAgainst"), None),
        (tx("H. match", "PoM"), "stats-player-of-the-match", "saison.PlayerOfTheMatchAwards", None),
    ],
    // Création
    [
        (tx("Matchs", "Apps"), "apps", "saison", Some(S_MATCHS)),
        (tx("Note", "Rating"), "average-rating", "saison.AverageRating", Some(S_NOTE)),
        (tx("Passes D.", "Assists"), "assists", "saison.assists", None),
        (tx("Min / PD", "Mins / ast"), "", d!("MinutesPerAssist"), Some(S_VIRGULE)),
        (tx("xA", "xA"), "expected-assists", "saison.expectedassists", Some(S_VIRGULE)),
        (tx("xA / 90", "xA / 90"), "expected-assists-per90", d!("ExpectedAssistsPer90"), Some(S_VIRGULE)),
        (tx("Passes clés", "Key passes"), c!("key-passes"), d!("KeyPasses"), None),
        (tx("Occasions", "Chances"), c!("clear-cut-chances-created"), d!("ChancesCreated"), None),
        (tx("Passes", "Passes"), c!("passes-attempted"), d!("PassAttempts"), None),
        (tx("Réussies", "Completed"), c!("passes-completed"), d!("PassCompleted"), None),
        (tx("Réus. / 90", "Comp. / 90"), c!("passes-completed-per90"), d!("PassCompletedPer90"), Some(S_VIRGULE)),
        (tx("% passes", "Pass %"), c!("pass-completion-ratio"), "saison.passcompletionpercentage", Some(S_POURCENT)),
        (tx("Prog. / 90", "Prog. / 90"), c!("progressive-passes-per90"), d!("ProgressivePassesPer90"), Some(S_VIRGULE)),
        (tx("Centres", "Crosses"), c!("crosses-completed"), "saison.crossescompleted", None),
        (tx("Tentés", "Attempted"), c!("crosses-attempted"), d!("CrossAttempts"), None),
        (tx("% centres", "Cross %"), c!("crosses-completion-ratio"), d!("CrossCompletionPercentage"), Some(S_POURCENT)),
        (tx("Perdus / 90", "Lost / 90"), c!("possession-lost-per90"), d!("PossessionLostPer90"), Some(S_VIRGULE)),
    ],
    // Défense
    [
        (tx("Matchs", "Apps"), "apps", "saison", Some(S_MATCHS)),
        (tx("Note", "Rating"), "average-rating", "saison.AverageRating", Some(S_NOTE)),
        (tx("Tacles", "Tackles"), c!("tackles-completed"), "saison.tacklecompleted", None),
        (tx("Tentés", "Attempted"), c!("tackles-attempted"), d!("TackleAttempts"), None),
        (tx("% tacles", "Tackle %"), c!("tackle-completion-ratio"), "saison.tacklecompletionpercentage", Some(S_POURCENT)),
        (tx("Décisifs", "Key tackles"), c!("key-tackles"), d!("KeyTackles"), None),
        (tx("Intercep.", "Intercep."), c!("interceptions"), d!("Interceptions"), None),
        (tx("Dégag.", "Clear."), c!("clearances"), "saison.clearances", None),
        (tx("Contrés", "Blocked"), c!("shots-blocked-defending"), d!("ShotsBlockedDefending"), None),
        (tx("Récup. / 90", "Won / 90"), c!("possession-won-per90"), d!("PossessionWonPer90"), Some(S_VIRGULE)),
        (tx("Têtes", "Headers"), c!("headers-won"), "saison.headercompleted", None),
        (tx("Duels aér.", "Aerials"), c!("headers-attempted"), d!("HeaderAttempts"), None),
        (tx("% têtes", "Header %"), c!("headers-won-ratio"), "saison.headercompletionpercentage", Some(S_POURCENT)),
        (tx("T. clés / 90", "Key h. / 90"), c!("key-headers-per90"), d!("KeyHeadersPer90"), Some(S_VIRGULE)),
        (tx("Erreurs", "Mistakes"), c!("mistakes-leading-to-goal"), d!("GoalMistakes"), None),
        (tx("Fautes", "Fouls"), "stats-fouls-made", d!("FoulsMade"), None),
        (tx("Jaunes", "Yellows"), "yellow-cards", "saison.yellowcards", None),
    ],
    // Activité
    [
        (tx("Matchs", "Apps"), "apps", "saison", Some(S_MATCHS)),
        (tx("Note", "Rating"), "average-rating", "saison.AverageRating", Some(S_NOTE)),
        (tx("Dist. / 90", "Dist. / 90"), c!("distance-covered-per90"), d!("DistanceRanPer90"), Some(S_VIRGULE)),
        (tx("Sprints / 90", "Sprints / 90"), c!("sprints-per90"), d!("SprintsPer90"), Some(S_VIRGULE)),
        (tx("Récup. / 90", "Won / 90"), c!("possession-won-per90"), d!("PossessionWonPer90"), Some(S_VIRGULE)),
        (tx("Perdus / 90", "Lost / 90"), c!("possession-lost-per90"), d!("PossessionLostPer90"), Some(S_VIRGULE)),
        (tx("Tacles", "Tackles"), c!("tackles-completed"), "saison.tacklecompleted", None),
        (tx("Intercep.", "Intercep."), c!("interceptions"), d!("Interceptions"), None),
        (tx("Dribbles", "Dribbles"), c!("dribbles-made"), "saison.dribblesmade", None),
        (tx("Drib. / 90", "Drib. / 90"), c!("dribbles-made-per90"), d!("DribblesMadePer90"), Some(S_VIRGULE)),
        (tx("Prog. / 90", "Prog. / 90"), c!("progressive-passes-per90"), d!("ProgressivePassesPer90"), Some(S_VIRGULE)),
        (tx("Réus. / 90", "Comp. / 90"), c!("passes-completed-per90"), d!("PassCompletedPer90"), Some(S_VIRGULE)),
        (tx("Fautes", "Fouls"), "stats-fouls-made", d!("FoulsMade"), None),
        (tx("Buts", "Goals"), "goals", "saison.goals", None),
        (tx("Passes D.", "Assists"), "assists", "saison.assists", None),
        (tx("Titul.", "Starts"), "stats-starting-appearances", "saison.startingappearances", None),
        (tx("H. match", "PoM"), "stats-player-of-the-match", "saison.PlayerOfTheMatchAwards", None),
    ],
    // Général
    [
        (tx("Matchs", "Apps"), "apps", "saison", Some(S_MATCHS)),
        (tx("Note", "Rating"), "average-rating", "saison.AverageRating", Some(S_NOTE)),
        (tx("Titul.", "Starts"), "stats-starting-appearances", "saison.startingappearances", None),
        (tx("Victoires", "Wins"), "stats-game-win-ratio", d!("GamesWon"), None),
        (tx("H. match", "PoM"), "stats-player-of-the-match", "saison.PlayerOfTheMatchAwards", None),
        (tx("Buts", "Goals"), "goals", "saison.goals", None),
        (tx("Passes D.", "Assists"), "assists", "saison.assists", None),
        (tx("xG", "xG"), "expected-goals", "saison.expectedgoals", Some(S_VIRGULE)),
        (tx("xA", "xA"), "expected-assists", "saison.expectedassists", Some(S_VIRGULE)),
        (tx("Passes clés", "Key passes"), c!("key-passes"), d!("KeyPasses"), None),
        (tx("Tirs", "Shots"), c!("shots"), d!("OverallShots"), None),
        (tx("Dribbles", "Dribbles"), c!("dribbles-made"), "saison.dribblesmade", None),
        (tx("Tacles", "Tackles"), c!("tackles-completed"), "saison.tacklecompleted", None),
        (tx("Intercep.", "Intercep."), c!("interceptions"), d!("Interceptions"), None),
        (tx("Fautes", "Fouls"), "stats-fouls-made", d!("FoulsMade"), None),
        (tx("Jaunes", "Yellows"), "yellow-cards", "saison.yellowcards", None),
        (tx("Rouges", "Reds"), "stats-red-cards", "saison.redcards", None),
    ],
    // Gardiens
    [
        (tx("Matchs", "Apps"), "apps", "saison", Some(S_MATCHS)),
        (tx("Note", "Rating"), "average-rating", "saison.AverageRating", Some(S_NOTE)),
        (tx("Encaissés", "Conceded"), "stats-conceded", "saison.conceded", None),
        (tx("Enc. / 90", "Conc. / 90"), "stats-conceded-per90", d!("ConcededPer90"), Some(S_VIRGULE)),
        (tx("Sans but", "Clean sh."), "stats-clean-sheets", "saison.cleansheets", None),
        (tx("Arrêts", "Saves"), "arrets", d!("TotalSaves"), None),
        (tx("Arrêts / 90", "Saves / 90"), "stats-total-saves-per90", d!("TotalSavesPer90"), Some(S_VIRGULE)),
        (tx("Passes / 90", "Passes / 90"), c!("passes-completed-per90"), d!("PassCompletedPer90"), Some(S_VIRGULE)),
        (tx("Captés", "Held"), c!("saves-held"), "saison.savesheld", None),
        (tx("Repoussés", "Parried"), c!("saves-parried"), "saison.savesparried", None),
        (tx("Doigts", "Tipped"), c!("saves-tipped"), "saison.savestipped", None),
        (tx("xG évités", "xG prev."), c!("expected-goals-prevented-per90"), d!("ExpectedGoalsPreventedPer90"), Some(S_VIRGULE)),
        (tx("Pén. arr.", "Pens saved"), "stats-penalties-saved", "saison.penaltiessaved", None),
        (tx("Pén. aff.", "Pens faced"), "stats-penalties-faced", "saison.PenaltiesFaced", None),
        (tx("% passes", "Pass %"), c!("pass-completion-ratio"), "saison.passcompletionpercentage", Some(S_POURCENT)),
        (tx("Victoires", "Wins"), "stats-game-win-ratio", d!("GamesWon"), None),
        (tx("Erreurs", "Mistakes"), c!("mistakes-leading-to-goal"), d!("GoalMistakes"), None),
    ],
    // Jeu aérien
    [
        (tx("Matchs", "Apps"), "apps", "saison", Some(S_MATCHS)),
        (tx("Note", "Rating"), "average-rating", "saison.AverageRating", Some(S_NOTE)),
        (tx("Têtes", "Headers"), c!("headers-won"), "saison.headercompleted", None),
        (tx("Duels aér.", "Aerials"), c!("headers-attempted"), d!("HeaderAttempts"), None),
        (tx("% têtes", "Header %"), c!("headers-won-ratio"), "saison.headercompletionpercentage", Some(S_POURCENT)),
        (tx("T. clés / 90", "Key h. / 90"), c!("key-headers-per90"), d!("KeyHeadersPer90"), Some(S_VIRGULE)),
        (tx("Dégag.", "Clear."), c!("clearances"), "saison.clearances", None),
        (tx("Contrés", "Blocked"), c!("shots-blocked-defending"), d!("ShotsBlockedDefending"), None),
        (tx("Récup. / 90", "Won / 90"), c!("possession-won-per90"), d!("PossessionWonPer90"), Some(S_VIRGULE)),
        (tx("Intercep.", "Intercep."), c!("interceptions"), d!("Interceptions"), None),
        (tx("Tacles", "Tackles"), c!("tackles-completed"), "saison.tacklecompleted", None),
        (tx("Décisifs", "Key tackles"), c!("key-tackles"), d!("KeyTackles"), None),
        (tx("Buts", "Goals"), "goals", "saison.goals", None),
        (tx("xG", "xG"), "expected-goals", "saison.expectedgoals", Some(S_VIRGULE)),
        (tx("Tirs", "Shots"), c!("shots"), d!("OverallShots"), None),
        (tx("Erreurs", "Mistakes"), c!("mistakes-leading-to-goal"), d!("GoalMistakes"), None),
        (tx("H. match", "PoM"), "stats-player-of-the-match", "saison.PlayerOfTheMatchAwards", None),
    ],
    // Discipline
    [
        (tx("Matchs", "Apps"), "apps", "saison", Some(S_MATCHS)),
        (tx("Note", "Rating"), "average-rating", "saison.AverageRating", Some(S_NOTE)),
        (tx("Fautes", "Fouls"), "stats-fouls-made", d!("FoulsMade"), None),
        (tx("Fautes / 90", "Fouls / 90"), "fautes-90", d!("FoulsPer90"), Some(S_VIRGULE)),
        (tx("Fautes sub.", "Fouls won"), "stats-fouls-against", d!("FoulsAgainst"), None),
        (tx("Jaunes", "Yellows"), "yellow-cards", "saison.yellowcards", None),
        (tx("Rouges", "Reds"), "stats-red-cards", "saison.redcards", None),
        (tx("Hors-jeu", "Offsides"), c!("offsides"), d!("Offsides"), None),
        (tx("Erreurs", "Mistakes"), c!("mistakes-leading-to-goal"), d!("GoalMistakes"), None),
        (tx("Penaltys", "Penalties"), "stats-penalties-scored", "saison.penaltiesscored", None),
        (tx("Tacles", "Tackles"), c!("tackles-completed"), "saison.tacklecompleted", None),
        (tx("Tentés", "Attempted"), c!("tackles-attempted"), d!("TackleAttempts"), None),
        (tx("% tacles", "Tackle %"), c!("tackle-completion-ratio"), "saison.tacklecompletionpercentage", Some(S_POURCENT)),
        (tx("Intercep.", "Intercep."), c!("interceptions"), d!("Interceptions"), None),
        (tx("Perdus / 90", "Lost / 90"), c!("possession-lost-per90"), d!("PossessionLostPer90"), Some(S_VIRGULE)),
        (tx("Titul.", "Starts"), "stats-starting-appearances", "saison.startingappearances", None),
        (tx("Victoires", "Wins"), "stats-game-win-ratio", d!("GamesWon"), None),
    ],
    // Défenseurs
    [
        (tx("Matchs", "Apps"), "apps", "saison", Some(S_MATCHS)),
        (tx("Note", "Rating"), "average-rating", "saison.AverageRating", Some(S_NOTE)),
        (tx("Tacles", "Tackles"), c!("tackles-completed"), "saison.tacklecompleted", None),
        (tx("Tentés", "Attempted"), c!("tackles-attempted"), d!("TackleAttempts"), None),
        (tx("% tacles", "Tackle %"), c!("tackle-completion-ratio"), "saison.tacklecompletionpercentage", Some(S_POURCENT)),
        (tx("Décisifs", "Key tackles"), c!("key-tackles"), d!("KeyTackles"), None),
        (tx("Intercep.", "Intercep."), c!("interceptions"), d!("Interceptions"), None),
        (tx("Dégag.", "Clear."), c!("clearances"), "saison.clearances", None),
        (tx("Contrés", "Blocked"), c!("shots-blocked-defending"), d!("ShotsBlockedDefending"), None),
        (tx("Récup. / 90", "Won / 90"), c!("possession-won-per90"), d!("PossessionWonPer90"), Some(S_VIRGULE)),
        (tx("Têtes", "Headers"), c!("headers-won"), "saison.headercompleted", None),
        (tx("% têtes", "Header %"), c!("headers-won-ratio"), "saison.headercompletionpercentage", Some(S_POURCENT)),
        (tx("% passes", "Pass %"), c!("pass-completion-ratio"), "saison.passcompletionpercentage", Some(S_POURCENT)),
        (tx("Prog. / 90", "Prog. / 90"), c!("progressive-passes-per90"), d!("ProgressivePassesPer90"), Some(S_VIRGULE)),
        (tx("Dist. / 90", "Dist. / 90"), c!("distance-covered-per90"), d!("DistanceRanPer90"), Some(S_VIRGULE)),
        (tx("Erreurs", "Mistakes"), c!("mistakes-leading-to-goal"), d!("GoalMistakes"), None),
        (tx("Fautes", "Fouls"), "stats-fouls-made", d!("FoulsMade"), None),
    ],
    // Milieux
    [
        (tx("Matchs", "Apps"), "apps", "saison", Some(S_MATCHS)),
        (tx("Note", "Rating"), "average-rating", "saison.AverageRating", Some(S_NOTE)),
        (tx("Réussies", "Completed"), c!("passes-completed"), d!("PassCompleted"), None),
        (tx("Réus. / 90", "Comp. / 90"), c!("passes-completed-per90"), d!("PassCompletedPer90"), Some(S_VIRGULE)),
        (tx("% passes", "Pass %"), c!("pass-completion-ratio"), "saison.passcompletionpercentage", Some(S_POURCENT)),
        (tx("Prog. / 90", "Prog. / 90"), c!("progressive-passes-per90"), d!("ProgressivePassesPer90"), Some(S_VIRGULE)),
        (tx("Passes clés", "Key passes"), c!("key-passes"), d!("KeyPasses"), None),
        (tx("Occasions", "Chances"), c!("clear-cut-chances-created"), d!("ChancesCreated"), None),
        (tx("Passes D.", "Assists"), "assists", "saison.assists", None),
        (tx("xA", "xA"), "expected-assists", "saison.expectedassists", Some(S_VIRGULE)),
        (tx("Dribbles", "Dribbles"), c!("dribbles-made"), "saison.dribblesmade", None),
        (tx("Tacles", "Tackles"), c!("tackles-completed"), "saison.tacklecompleted", None),
        (tx("Intercep.", "Intercep."), c!("interceptions"), d!("Interceptions"), None),
        (tx("Récup. / 90", "Won / 90"), c!("possession-won-per90"), d!("PossessionWonPer90"), Some(S_VIRGULE)),
        (tx("Perdus / 90", "Lost / 90"), c!("possession-lost-per90"), d!("PossessionLostPer90"), Some(S_VIRGULE)),
        (tx("Dist. / 90", "Dist. / 90"), c!("distance-covered-per90"), d!("DistanceRanPer90"), Some(S_VIRGULE)),
        (tx("Buts", "Goals"), "goals", "saison.goals", None),
    ],
];
const AERIEN: usize = 6;
const DISCIPLINE: usize = 7;
/// onglet Joueurs : nom, série de SAISON, stat du premier tri
const VUES: [(T, usize, &str); 10] = [
    (tx("Général", "General"), GEN, "average-rating"),
    (tx("Attaque", "Attack"), ATT, "goals"),
    (tx("Création", "Creation"), CRE, c!("key-passes")),
    (tx("Défense", "Defence"), DEF, c!("tackles-completed")),
    (tx("Jeu aérien", "Aerial"), AERIEN, c!("headers-won")),
    (tx("Activité", "Work rate"), ACT, c!("distance-covered")),
    (tx("Discipline", "Discipline"), DISCIPLINE, "yellow-cards"),
    (tx("Gardiens", "Goalkeepers"), GAR, "arrets"),
    (tx("Défenseurs", "Defenders"), 8, c!("interceptions")),
    (tx("Milieux", "Midfielders"), 9, c!("passes-completed")),
];

/// colonnes de la stat n° i
fn serie(i: usize) -> usize {
    let (_, stat, famille) = stats()[i];
    match stat {
        "stats-fouls-made" | "stats-fouls-against" | "fautes-90" | "yellow-cards" | "stats-red-cards" => DISCIPLINE,
        _ if stat.contains("headers") => AERIEN,
        _ => famille,
    }
}

const TUILES: [&str; 10] = [
    c!("dribbles-made"), c!("key-passes"), c!("clear-cut-chances-created"), c!("tackles-completed"), c!("interceptions"),
    c!("shots"), c!("progressive-passes"), c!("headers-won"), c!("pressures-completed"), "stats-player-of-the-match",
];
const DEFENSE: [&str; 4] = [c!("tackles-completed"), c!("interceptions"), c!("clearances"), c!("headers-won")];
/// les stats de la tuile de FM (CompetitionSiteTeamStatsTile_Nx8)
const EQUIPES: [i64; 10] = [15, 28, 24, 53, 41, 51, 50, 30, 32, 16];

/// un axe : donnée de la ligne de la liste ou de la ligne de saison, nom, (bas, haut, pas) d'un championnat puis d'une coupe
type AxeDuo = (&'static str, T, [Echelle; 2]);
type Echelle = (f64, f64, f64);
struct Duo {
    titre: T,
    famille: usize,
    /// stat dont on prend la liste
    stat: &'static str,
    y: AxeDuo,
    x: AxeDuo,
    /// photo, bulle : au-dessus de cette valeur de y ; championnat, puis coupe
    photo: [f64; 2],
    bulle: [f64; 2],
}
const T_BUTS: T = tx("Buts", "Goals");
const T_PASSES: T = tx("Passes décisives", "Assists");
const E_BUTS: [Echelle; 2] = [(0.0, 40.0, 5.0), (0.0, 16.0, 2.0)];
const E_PASSES: [Echelle; 2] = [(0.0, 24.0, 4.0), (0.0, 14.0, 2.0)];
const TACLES: AxeDuo =
    ("saison.tacklecompleted", tx("Tacles réussis", "Tackles completed"), [(0.0, 140.0, 20.0), (0.0, 40.0, 5.0)]);
const X_MATCHS: AxeDuo = (A2, tx("Matchs", "Matches"), [(0.0, 40.0, 5.0), (0.0, 18.0, 2.0)]);
/// Le choix du joueur est gardé par RANG : ajouter à la fin seulement
const DUOS: [Duo; 10] = [
    Duo { titre: tx("Finition : buts et buts attendus", "Finishing: goals and expected goals"), famille: ATT, stat: "expected-goals",
        y: (A2, T_BUTS, E_BUTS), x: (V, tx("Buts attendus (xG)", "Expected goals (xG)"), [(0.0, 35.0, 5.0), (0.0, 14.0, 2.0)]),
        photo: [10.0, 5.0], bulle: [2.0, 1.0] },
    Duo { titre: tx("Création : passes clés et passes décisives", "Creation: key passes and assists"), famille: CRE,
        stat: c!("key-passes"), y: (A1, T_PASSES, E_PASSES),
        x: (V, tx("Passes clés", "Key passes"), [(0.0, 160.0, 20.0), (0.0, 70.0, 10.0)]), photo: [6.0, 3.0], bulle: [2.0, 1.0] },
    Duo { titre: tx("Volume de tir : tirs et buts", "Shot volume: shots and goals"), famille: ATT, stat: c!("shots"),
        y: (A2, T_BUTS, E_BUTS), x: (V, tx("Tirs", "Shots"), [(0.0, 200.0, 25.0), (0.0, 70.0, 10.0)]),
        photo: [10.0, 5.0], bulle: [2.0, 1.0] },
    Duo { titre: tx("Dribbleurs : dribbles et passes clés", "Dribblers: dribbles and key passes"), famille: ATT, stat: c!("key-passes"),
        y: (V, tx("Passes clés", "Key passes"), [(0.0, 160.0, 20.0), (0.0, 70.0, 10.0)]),
        x: ("saison.dribblesmade", tx("Dribbles réussis", "Dribbles made"), [(0.0, 300.0, 50.0), (0.0, 140.0, 20.0)]),
        photo: [60.0, 30.0], bulle: [20.0, 12.0] },
    Duo { titre: tx("Passeurs : passes décisives attendues et réelles", "Passers: expected and actual assists"), famille: CRE,
        stat: "expected-assists", y: (A2, T_PASSES, E_PASSES),
        x: (V, tx("Passes D. attendues (xA)", "Expected assists (xA)"), [(0.0, 18.0, 3.0), (0.0, 9.0, 1.0)]),
        photo: [6.0, 3.0], bulle: [2.0, 1.0] },
    Duo { titre: tx("Construction : passes progressives et passes décisives", "Build-up: progressive passes and assists"), famille: CRE,
        stat: c!("progressive-passes"), y: (A1, T_PASSES, E_PASSES),
        x: (V, tx("Passes progressives", "Progressive passes"), [(0.0, 350.0, 50.0), (0.0, 140.0, 20.0)]),
        photo: [6.0, 3.0], bulle: [2.0, 1.0] },
    Duo { titre: tx("Récupération : tacles et interceptions", "Ball winning: tackles and interceptions"), famille: DEF,
        stat: c!("interceptions"), y: (V, tx("Interceptions", "Interceptions"), [(0.0, 160.0, 20.0), (0.0, 70.0, 10.0)]),
        x: TACLES, photo: [70.0, 38.0], bulle: [30.0, 15.0] },
    Duo { titre: tx("Dans les airs : dégagements et têtes gagnées", "In the air: clearances and headers won"), famille: DEF,
        stat: c!("headers-won"), y: (V, tx("Têtes gagnées", "Headers won"), [(0.0, 180.0, 20.0), (0.0, 70.0, 10.0)]),
        x: ("saison.clearances", tx("Dégagements", "Clearances"), [(0.0, 160.0, 20.0), (0.0, 45.0, 5.0)]),
        photo: [80.0, 38.0], bulle: [30.0, 15.0] },
    Duo { titre: tx("Activité : pressings et tacles", "Work rate: pressures and tackles"), famille: ACT, stat: c!("pressures-completed"),
        y: TACLES, x: (V, tx("Pressings réussis", "Pressures completed"), [(0.0, 80.0, 10.0), (0.0, 45.0, 5.0)]),
        photo: [50.0, 20.0], bulle: [25.0, 10.0] },
    Duo { titre: tx("Régularité : matchs et note moyenne", "Consistency: matches and average rating"), famille: GEN,
        stat: "average-rating", y: (V, tx("Note", "Rating"), [(6.2, 8.2, 0.4), (6.2, 8.2, 0.4)]), x: X_MATCHS,
        photo: [7.25, 7.25], bulle: [6.9, 6.9] },
];

/// le texte affiché d'une donnée
fn affichee(chemin: &'static str) -> &'static str {
    match chemin {
        A1 => "ligne.contextstatvalue1",
        A2 => "ligne.contextstatvalue2",
        V => "ligne.statvalue",
        _ => chemin,
    }
}

fn fois(chemin: &str) -> f64 {
    if chemin.ends_with("SortOrder") { FOIS } else { 1.0 }
}

/// montrée dans la pastille de FM : le texte seul n'a pas le même arrondi (7,11 pour 7,12)
pub(super) const NOTE_SAISON: &str = "saison.AverageRating";
/// la bulle d'un joueur, après les deux axes
const BULLE: [(T, &str); 7] = [
    (tx("Note", "Rating"), NOTE_SAISON),
    (T_BUTS, "saison.goals"),
    (T_PASSES, "saison.assists"),
    (tx("Dribbles réussis", "Dribbles made"), "saison.dribblesmade"),
    (tx("Tacles réussis", "Tackles completed"), "saison.tacklecompleted"),
    (tx("Têtes gagnées", "Headers won"), "saison.headercompleted"),
    (tx("Dégagements", "Clearances"), "saison.clearances"),
];

/// hauteur donnée : la place de base des cartes est 0, elles s'écrasaient
fn fixe(haut: f64) -> Css {
    css! { "flex-grow" => 0, "flex-shrink" => 0, "flex-basis" => haut, "height" => haut }
}

fn cale() -> Css {
    fus(cent(), css! { "justify-content" => "center", "align-items" => "center" })
}

/// (place sur l'axe, texte), sans les deux bouts
fn graduations((bas, haut, pas): Echelle, virgule: &str) -> Vec<(f64, String)> {
    let n = ((haut - bas) / pas + 0.999) as i32;
    let valeurs = (1..n).map(|k| ((bas + f64::from(k) * pas) * 10.0).round() / 10.0);
    valeurs.map(|v| ((v - bas) / (haut - bas), v.to_string().replace('.', virgule))).collect()
}

impl P<'_> {
    // ---------- listes
    fn c_rang(&self, stat: &str) -> usize {
        rang(&stats(), stat)
    }

    /// dedans, FM donne la liste n° `type_`, et un clic sur une stat ouvre le détail de la stat n° i
    fn c_liste(&mut self, parent: i64, i: usize, liste: &str, type_: i64) -> Result<i64> {
        let v = self.dt_variables(parent, &[("type", format!("Int|{type_}|")), (STAT, format!("Int|{i}|")), (FAMILLE_STAT, format!("Int|{}|", serie(i)))])?;
        self.remap(v, &[("playerstatslist", liste, T_LISTE)], pl())
    }

    fn c_stat(&mut self, parent: i64, stat: &str) -> Result<i64> {
        self.c_liste(parent, self.c_rang(stat), "comp.PlayerStats", numero(stat)?)
    }

    /// tableau de FM sur la liste de stats où il est posé
    fn c_tableau(&mut self, parent: i64, ident: &str, colonnes: &[&str], tri: &str, o: Tab) -> Result<i64> {
        let noms: Vec<String> = colonnes.iter().map(|c| format!("{COL}{c}")).collect();
        self.dt_tableau(parent, ident, "playerstatslist.Players", Some(JOUEURS_FM.1), &noms, &format!("{COL}{tri}"), o)
    }

    fn c_muet(&mut self, texte: T, parent: i64, classes: &[&str], css: Css) -> Result<()> {
        let x = self.dt_fixe(texte, parent, classes, css)?;
        self.dt_sans_clic(x);
        Ok(())
    }

    // ---------- bandeau
    fn c_bandeau(&mut self, parent: i64) -> Result<()> {
        let css = css! { "height" => BANDEAU, "margin-bottom" => ECART, "padding" => 0, "overflow" => "hidden", "flex-shrink" => 0 };
        let tu = self.tuile(parent, css)?;
        let css = css! { "left" => 0, "top" => 0, "bottom" => 0, "width" => pct(100.0) };
        self.q_degrade(tu, "comp.SecondaryColor", GAUCHE_A_DROITE, (0.9, 0.25), css)?;
        let lg = self.dt_sous_voile(tu)?;
        let im = self.copier("CompetitionLogo", "logo de la compétition", lg, vec![], |t, r| t.nom(r) == "CompImage")?;
        vider(&mut self.o.t, im);
        fixer_classes(&mut self.o.t, im, &[]);
        nommer(&mut self.o.t, im, "");
        self.dt_sans_clic(im);
        self.style(im, css! { "width" => 92, "height" => 92, "flex-shrink" => 0, "margin-right" => 20 })?;
        let c = self.colonne(lg, fus(sp(), css! { "flex-grow" => 1.4, "justify-content" => "center", "padding-right" => 12 }))?;
        self.dt_fixe(tx("Data de la compétition", "Competition data"), c, &CLAIR_LIGNE, css! { "flex-shrink" => 0 })?;
        self.texte_lie("comp.Name", c, &GROS_CHIFFRE_LIGNE, css! { "flex-shrink" => 0 })?;
        let r = self.rangee(c, css! { "align-items" => "center", "margin-top" => 4 })?;
        self.texte_lie("comp.NumberOfTeams", r, &SOUS_TITRE, css! { "margin-right" => 6 })?;
        self.dt_fixe(tx("équipes", "teams"), r, &CLAIR_LIGNE, vec![])?;
        // numéros de FM pour comp.PlayerTopStats
        let premiers = [
            (tx("Meilleur buteur", "Top scorer"), "goals", 2),
            (tx("Meilleur passeur", "Most assists"), "assists", 5),
            (tx("Meilleure note", "Best rating"), "average-rating", 27),
        ];
        for (titre, stat, type_) in premiers {
            let k = self.boite(lg, fus(sp(), css! { "align-self" => "stretch" }), &[])?;
            let v = self.c_liste(k, self.c_rang(stat), "comp.PlayerStats", type_)?;
            self.style(v, fus(pl(), css! { "flex-direction" => "row", "align-items" => "center" }))?;
            self.dt_meilleur(v, titre, "comp.PlayerTopStats", false, 1.0)?;
        }
        Ok(())
    }

    // ---------- onglet 1
    fn c_ensemble(&mut self, parent: i64) -> Result<()> {
        let (lg, _) = self.dt_suite(parent, 3, sp())?;
        let tu = self.dt_carte(lg, None, css! { "flex-grow" => 64, "margin-right" => ECART })?;
        self.c_buteurs(tu)?;
        let css = css! { "flex-grow" => 117, "margin-right" => ECART, "align-self" => "stretch" };
        let c = self.colonne(lg, fus(sp(), css))?;
        let css = fus(fixe(MEILLEURS), css! { "margin-bottom" => ECART });
        let tu = self.dt_carte(c, Some(tx("Les meilleurs, stat par stat", "The best, stat by stat")), css)?;
        self.c_meilleurs(tu)?;
        let (bas, _) = self.dt_suite(c, 2, sp())?;
        let tu = self.dt_carte(bas, None, css! { "margin-right" => ECART })?;
        self.c_decisifs(tu)?;
        let tu = self.dt_carte(bas, None, vec![])?;
        self.c_tueurs(tu)?;
        let c = self.colonne(lg, fus(sp(), css! { "flex-grow" => 68, "align-self" => "stretch" }))?;
        let titre = tx("Les murs de la compétition", "The competition's walls");
        let tu = self.dt_carte(c, Some(titre), css! { "margin-bottom" => ECART })?;
        self.c_murs(tu)?;
        let tu = self.dt_carte(c, None, fixe(TITRE_HAUT + NOTES * LIGNE + 28.0))?;
        self.c_notes(tu)
    }

    /// quatre petits classements : FM ne donne pas ces stats ensemble pour une seule compétition
    fn c_murs(&mut self, tu: i64) -> Result<()> {
        for (d, deux) in DEFENSE.chunks(2).enumerate() {
            let (lg, ecarts) = self.dt_suite(tu, 2, fus(sp(), css! { "margin-top" => 8 * d as i32 }))?;
            for (stat, e) in deux.iter().zip(ecarts) {
                let css = css! { "overflow" => "hidden", "align-self" => "stretch" };
                let b = self.boite(lg, fus(fus(sp(), css), e), &[])?;
                let v = self.c_stat(b, stat)?;
                self.dt_fond_clic(v)?;
                let titre = stats()[self.c_rang(stat)].0;
                self.c_muet(titre, v, &GRIS_LIGNE, css! { "height" => 20, "margin-left" => 4, "flex-shrink" => 0 })?;
                self.c_tableau(v, &format!("ici-mur-{stat}"), &["nom", "mur"], "mur", Tab { survol: true, ..Tab::default() })?;
            }
        }
        Ok(())
    }

    /// titre d'une carte ; clic = la stat en détail
    fn c_titre(&mut self, v: i64, titre: T, famille: usize, aide: T) -> Result<i64> {
        self.dt_titre(v, titre, FAMILLES[famille].1, Some(self.dt_vers(STAT)), vec![], Some(aide))
    }

    fn c_buteurs(&mut self, tu: i64) -> Result<()> {
        // la liste 2 (buts) n'a pas les xG : le tableau lit la 68, triée sur les buts
        let v = self.c_stat(tu, "goals")?;
        self.c_titre(v, tx("Meilleurs buteurs", "Top scorers"), ATT, VOIR_TOUT)?;
        let css = css! {
            "height" => PODIUM[0], "flex-shrink" => 0, "align-items" => "flex-end", "margin-top" => 6, "margin-bottom" => 8,
        };
        let (lg, ecarts) = self.dt_suite(v, 3, css)?;
        for (place, e) in [1usize, 0, 2].into_iter().zip(ecarts) {
            let haut = PODIUM[place];
            let css = css! { "height" => haut, "overflow" => "hidden", "border-radius" => CARTE_ARRONDI };
            let b = self.boite(lg, fus(fus(sp(), css), e), &[])?;
            // la liste entière, remontée jusqu'au 2e ou au 3e
            let o = Tab { haut, css: css! { "margin-top" => -haut * place as f64 }, ..Tab::default() };
            self.c_tableau(b, &format!("ici-podium{}", place + 1), &["podium"], "podium", o)?;
            let n = self.boite(b, css! { "position" => "absolute", "left" => 12, "top" => 8 }, &[])?;
            self.dt_sans_clic(n);
            let x = self.texte_fixe(&(place + 1).to_string(), n, &SOUS_TITRE, vec![])?;
            self.dt_sans_clic(x);
        }
        let v = self.c_liste(v, self.c_rang("goals"), "comp.PlayerStats", LISTE_XG)?;
        let o = Tab { entete: true, survol: true, ..Tab::default() };
        self.c_tableau(v, "ici-buteurs", &["nom", "buteurs-buts", "buteurs-xg", "buteurs-matchs"], "buteurs-buts", o)?;
        Ok(())
    }

    fn c_meilleurs(&mut self, tu: i64) -> Result<()> {
        for (d, rangee) in TUILES.chunks(TUILES.len() / 2).enumerate() {
            let css = css! { "flex-shrink" => 0, "margin-top" => 8 * d as i32, "height" => BLOC };
            let (lg, _) = self.dt_suite(tu, rangee.len(), css)?;
            for (j, stat) in rangee.iter().enumerate() {
                let (titre, _, famille) = stats()[self.c_rang(stat)];
                let ecart = if j + 1 < rangee.len() { css! { "margin-right" => 8 } } else { vec![] };
                let css = fus(sp(), css! { "overflow" => "hidden", "border-radius" => CARTE_ARRONDI });
                let b = self.boite(lg, fus(css, ecart), &[])?;
                calque(&mut self.o, self.src, b, "", css! { "opacity" => HERO_COULEUR }, &[FAMILLES[famille].1])?;
                let css = css! {
                    "position" => "absolute", "left" => 0, "top" => 0, "bottom" => 0, "width" => 3, "opacity" => TRAIT_COULEUR,
                };
                let trait_ = self.boite(b, css, &[FAMILLES[famille].1])?;
                self.dt_sans_clic(trait_);
                let v = self.c_stat(b, stat)?;
                self.dt_fond_clic(v)?;
                self.c_muet(titre, v, &GRIS_LIGNE, css! { "height" => 20, "margin-top" => 7, "margin-left" => 12, "flex-shrink" => 0 })?;
                let css = |h: f64| css! { "height" => h, "flex-shrink" => 0, "overflow" => "hidden", "align-self" => "stretch" };
                let haut = self.boite(v, css(TUILE.0), &[])?;
                self.c_tableau(haut, &format!("ici-tuile-{stat}"), &["tuile", "gros"], "gros", Tab { haut: TUILE.0, ..Tab::default() })?;
                let bas = self.boite(v, fus(css(2.0 * TUILE.1), css! { "padding-left" => 8, "padding-right" => 8 }), &[])?;
                let o = Tab { haut: TUILE.1, css: css! { "margin-top" => -TUILE.1 }, ..Tab::default() };
                self.c_tableau(bas, &format!("ici-suite-{stat}"), &["nom", "valeur"], "valeur", o)?;
            }
        }
        Ok(())
    }

    fn c_decisifs(&mut self, tu: i64) -> Result<()> {
        let v = self.c_liste(tu, self.c_rang("assists"), "comp.PlayerStats", LISTE_DRIBBLES)?;
        let tete = self.c_titre(v, tx("Joueurs décisifs", "Decisive players"), CRE, VOIR_TOUT)?;
        for (texte, famille) in [(tx("buts", "goals"), ATT), (tx("passes décisives", "assists"), CRE)] {
            let css = css! {
                "width" => 10, "height" => 10, "border-radius" => 5, "margin-left" => 12, "margin-right" => 5, "flex-shrink" => 0,
                "opacity" => TRAIT_COULEUR,
            };
            let b = self.boite(tete, css, &[FAMILLES[famille].1])?;
            self.dt_sans_clic(b);
            self.c_muet(texte, tete, &GRIS, css! { "flex-shrink" => 0 })?;
        }
        self.c_tableau(v, "ici-decisifs", &["nom", "decisif", "passes"], "passes", Tab { survol: true, ..Tab::default() })?;
        Ok(())
    }

    fn c_tueurs(&mut self, tu: i64) -> Result<()> {
        let v = self.c_stat(tu, "expected-goals-overperformance")?;
        let aide = tx("buts marqués - buts attendus", "goals scored - expected goals");
        self.c_titre(v, tx("Tueurs et croqueurs", "Clinical and wasteful finishers"), ATT, aide)?;
        self.c_tableau(v, "ici-tueurs", &["nom", "ecart-haut"], "ecart-haut", Tab { survol: true, ..Tab::default() })?;
        let css = css! {
            "height" => 1, "margin-top" => 8, "margin-bottom" => 8, "flex-shrink" => 0, "align-self" => "stretch",
            "background-color" => [1.0, 1.0, 1.0, 0.15],
        };
        self.boite(v, css, &[])?;
        let v = self.c_liste(v, self.c_rang("expected-goals-overperformance"), "comp.PlayerStats", LISTE_CROQUEURS)?;
        self.c_tableau(v, "ici-croqueurs", &["nom", "ecart-bas"], "ecart-bas", Tab { survol: true, ..Tab::default() })?;
        Ok(())
    }

    fn c_notes(&mut self, tu: i64) -> Result<()> {
        let v = self.c_stat(tu, "average-rating")?;
        self.c_titre(v, tx("Meilleures notes", "Best ratings"), GEN, VOIR_TOUT)?;
        let (lg, ecarts) = self.dt_suite(v, 2, css! { "height" => NOTES * LIGNE, "flex-shrink" => 0 })?;
        for (i, e) in ecarts.into_iter().enumerate() {
            let css = css! { "overflow" => "hidden", "align-self" => "stretch" };
            let b = self.boite(lg, fus(fus(sp(), css), e), &[])?;
            let o = Tab { css: css! { "margin-top" => -(i as f64) * NOTES * LIGNE }, ..Tab::default() };
            self.c_tableau(b, &format!("ici-notes{i}"), &["nom", "note"], "note", o)?;
        }
        Ok(())
    }

    // ---------- onglets 2 et 4
    /// une carte au choix du joueur, gardé par FM sous `cle`
    fn c_reglable(&mut self, lg: i64, css: Css, cle: &str, n: usize, modele: Modl) -> Result<()> {
        let tu = self.dt_carte(lg, None, css)?;
        let z = self.boite(tu, fus(pl(), css! { "overflow" => "hidden" }), &[])?;
        let choix = format!("Int|{n}|(Persistent,Explicit,{{uipicker-data-competition}},{{{cle}}})");
        let v = self.dt_variables(z, &[(CHOIX, choix), (CHOISIR, "Int|0|".into())])?;
        self.dt_inclure(v, modele, &[("comp", "comp", COMPETITION)])
    }

    /// la grille de Data équipe
    fn c_classements(&mut self, parent: i64) -> Result<()> {
        for (i, stats) in CLASSEMENTS.iter().enumerate() {
            let bas = if i + 1 < CLASSEMENTS.len() { css! { "margin-bottom" => ECART } } else { vec![] };
            let (lg, ecarts) = self.dt_suite(parent, stats.len(), fus(sp(), bas))?;
            for (j, (stat, e)) in stats.iter().zip(ecarts).enumerate() {
                self.c_reglable(lg, e, &format!("classement{i}{j}"), self.c_rang(stat), C_LISTE)?;
            }
        }
        Ok(())
    }

    fn c_nuages(&mut self, parent: i64) -> Result<()> {
        let (lg, ecarts) = self.dt_suite(parent, 2, sp())?;
        for (i, e) in ecarts.into_iter().enumerate() {
            self.c_reglable(lg, e, &format!("nuage{i}"), i, C_NUAGE)?;
        }
        Ok(())
    }

    /// modèle d'une carte au choix ; rend (branches des choix, place du menu)
    fn c_carte(&mut self, nom: &str) -> Result<(i64, i64)> {
        let e = self.dt_racine(nom, &[("comp", COMPETITION, false)])?;
        self.style(e, pl())?;
        let sw = self.dt_aiguille(e, CHOISIR, "")?;
        let corps = self.boite(sw, pl(), &[])?;
        let menu = self.boite(sw, pl(), &[])?;
        Ok((self.dt_aiguille(corps, CHOIX, "")?, menu))
    }

    fn c_carte_liste(&mut self) -> Result<()> {
        let (choix, menu) = self.c_carte("Liste")?;
        for (titre, stat, famille) in stats_cartes() {
            let b = self.boite(choix, pl(), &[])?;
            let v = self.c_stat(b, stat)?;
            let ouvrir = self.dt_copies(&[("const.One", CHOISIR)]);
            self.dt_titre(v, titre, FAMILLES[famille].1, Some(ouvrir), vec![], None)?;
            self.c_tableau(v, &format!("ici-liste-{stat}"), &["nom", "valeur-large"], "valeur-large", Tab { survol: true, ..Tab::default() })?;
        }
        self.dt_menu_choix(menu, tx("Quelle stat ?", "Which stat?"), &noms_stats(&stats_cartes()))
    }

    fn c_carte_nuage(&mut self) -> Result<()> {
        let (choix, menu) = self.c_carte("Nuage")?;
        let virgule = self.dt_virgule();
        for (i, d) in DUOS.iter().enumerate() {
            let b = self.boite(choix, pl(), &[])?;
            let v = self.c_stat(b, d.stat)?;
            let ouvrir = self.dt_copies(&[("const.One", CHOISIR)]);
            self.dt_titre(v, d.titre, FAMILLES[d.famille].1, Some(ouvrir), vec![], None)?;
            let v = self.dt_variables(v, &[(DUO, format!("Int|{i}|"))])?;
            let v = self.boite(v, pl(), &[])?;
            for (e, z) in self.c_echelles(v)?.into_iter().enumerate() {
                self.style(z, pl())?;
                let (x, y) = (graduations(d.x.2[e], &virgule), graduations(d.y.2[e], &virgule));
                self.dt_nuage(z, C_POINT.1, &x, &y, (d.x.1, d.y.1), None, ("playerstatslist.Players", "ligne"))?;
            }
        }
        let noms: Vec<(T, usize)> = DUOS.iter().map(|d| (d.titre, d.famille)).collect();
        self.dt_menu_choix(menu, tx("Quel nuage ?", "Which scatter plot?"), &noms)
    }

    // ---------- onglets 3 et 5
    /// les vues : un clic choisit les colonnes et le premier tri
    fn c_joueurs(&mut self, parent: i64) -> Result<()> {
        let tu = self.dt_carte(parent, None, vec![])?;
        let lg = self.rangee(tu, css! { "height" => 34, "margin-bottom" => 8, "align-items" => "center", "flex-shrink" => 0 })?;
        for (titre, serie, stat) in VUES {
            let css = css! {
                "height" => 30, "margin-right" => 4, "padding-left" => 16, "padding-right" => 16, "flex-shrink" => 0,
                "justify-content" => "center", "align-items" => "center", "border-radius" => CARTE_ARRONDI, "overflow" => "hidden",
            };
            let b = self.boite(lg, css, &[ALTERNEE])?;
            let v = self.si_entier(b, FAMILLE, OP_EGAL, serie as i32)?;
            let v = etendu(&mut self.o, v)?;
            calque(&mut self.o, self.src, v, "", vec![], &[ACTIF])?;
            self.dt_fixe(titre, b, &TEXTE_FM, vec![])?;
            let (rang, serie) = (format!("{ENTIER}{}", self.c_rang(stat)), format!("{ENTIER}{serie}"));
            let ev = self.dt_copies(&[(&rang, DETAIL), (&serie, FAMILLE)]);
            self.dt_bouton(b, "Vue", ev)?;
        }
        self.dt_inclure(tu, C_TABLEAU, &[("comp", "comp", COMPETITION)])
    }

    fn c_detail(&mut self, parent: i64) -> Result<()> {
        let tu = self.dt_detail(parent, &stats())?;
        self.dt_inclure(tu, C_TABLEAU, &[("comp", "comp", COMPETITION)])
    }

    /// la page Stats de FM (sa liste filtrée, son filtre) ; FM choisit les deux annexes
    fn c_grand_tableau(&mut self) -> Result<()> {
        let e = self.dt_racine("Tableau", &[("comp", COMPETITION, false)])?;
        self.style(e, pl())?;
        let rm = self.remap(e, &[("filter", "comp.PlayerStatsFilter", T_FILTRE), ("gender", "comp.Gender", 0)], pl())?;
        let droite = self.dt_stats(rm, &stats(), Self::c_une_stat)?;
        // une seule fois, par-dessus la stat choisie : répétés pour chaque stat, ils doublaient le poids de la page
        let css = css! {
            "position" => "absolute", "right" => 0, "top" => 0, "height" => DETAIL_HAUT, "align-items" => "center",
        };
        let outils = self.rangee(droite, css)?;
        let aide = tx("Cette compétition seulement. Clic sur un titre : trier.", "This competition only. Click a header to sort.");
        self.c_muet(aide, outils, &GRIS_LIGNE, css! { "margin-right" => 16 })?;
        self.copier("CompetitionPlayerStatsBlock", "filtre des stats", outils, css! { "flex-shrink" => 0 }, |t, r| {
            typ(t, r) == "SIFloatingPopupWidget"
        })?;
        let css = css! {
            "position" => "absolute", "left" => NOM_LARGE + POSTE_LARGE + AGE_LARGE + RANG_LARGE, "right" => 8, "top" => DETAIL_HAUT,
            "height" => TITRES_SAISON,
        };
        let z = self.boite(droite, css, &[])?;
        self.dt_inclure(z, C_TITRES, &[("comp", "comp", COMPETITION)])
    }

    fn c_une_stat(&mut self, parent: i64, i: usize) -> Result<()> {
        let x = stats()[i];
        let v = self.c_liste(parent, i, "comp.PlayerStatsFiltered", numero(x.1)?)?;
        let lg = self.rangee(v, css! { "height" => TITRES_SAISON, "flex-shrink" => 0, "align-items" => "center", "overflow" => "hidden" })?;
        let nous = [(tx("Nom", "Name"), NOM_LARGE), (tx("Poste", "Position"), POSTE_LARGE), (tx("Âge", "Age"), AGE_LARGE), (x.0, RANG_LARGE)];
        for (k, (titre, large)) in nous.into_iter().enumerate() {
            let css = css! { "width" => large, "flex-shrink" => 0, "padding-left" => 4, "overflow" => "hidden" };
            let c = self.boite(lg, css, &[])?;
            self.dt_fixe(titre, c, if k == 3 { &VALEUR_LIGNE } else { &GRIS_LIGNE }, vec![])?;
        }
        self.c_tableau(v, &format!("ici-saison-{}", x.1), &["saison"], "saison", Tab { haut: LIGNE_GEANTE, barre: 0, ..Tab::default() })?;
        Ok(())
    }

    /// titres des colonnes, aux largeurs de c_saison ; un clic classe par cette stat sans changer de colonnes, celle choisie est marquée
    fn c_titres(&mut self) -> Result<()> {
        let e = self.dt_racine("Titres", &[("comp", COMPETITION, false)])?;
        self.style(e, pl())?;
        let familles = self.dt_aiguille(e, FAMILLE, "")?;
        for colonnes in SAISON {
            let b = self.boite(familles, pl(), &[])?;
            let lg = self.rangee(b, css! { "height" => TITRES_SAISON, "align-items" => "center", "overflow" => "hidden" })?;
            for (titre, stat, ..) in colonnes {
                let css = css! { "height" => 24, "border-radius" => 4, "overflow" => "hidden" };
                let c = self.boite(lg, fus(fus(cale(), sp()), css), &[])?;
                if stat.is_empty() {
                    self.dt_fixe(titre, c, &GRIS_LIGNE, vec![])?;
                    continue;
                }
                let v = self.si_entier(c, DETAIL, OP_EGAL, self.c_rang(stat) as i32)?;
                let v = etendu(&mut self.o, v)?;
                calque(&mut self.o, self.src, v, "", vec![], &[CHOISIE])?;
                self.dt_fixe(titre, c, &GRIS_LIGNE, vec![])?;
                let ev = self.dt_copies(&[(&format!("{ENTIER}{}", self.c_rang(stat)), DETAIL)]);
                self.dt_bouton(c, "Trier", ev)?;
            }
        }
        Ok(())
    }

    // ---------- onglet 5
    fn c_equipes(&mut self, parent: i64) -> Result<()> {
        for (d, cinq) in EQUIPES.chunks(5).enumerate() {
            let bas = if d == 0 { ECART } else { 0.0 };
            let (lg, ecarts) = self.dt_suite(parent, 5, fus(sp(), css! { "margin-bottom" => bas }))?;
            for (n, e) in cinq.iter().zip(ecarts) {
                let tu = self.dt_carte(lg, None, e)?;
                let v = self.dt_variables(tu, &[("type", format!("Int|{n}|"))])?;
                let v = self.remap(v, &[("teamstatslist", "comp.TeamStats", T_EQUIPES)], pl())?;
                let css = css! { "height" => TITRE_HAUT, "align-items" => "center", "overflow" => "hidden", "flex-shrink" => 0 };
                let lt = self.rangee(v, css)?;
                self.boite(lt, css! { "width" => 4, "height" => 20, "margin-right" => 9, "flex-shrink" => 0 }, &[ACTIF])?;
                let css = css! { "flex-shrink" => 1, "min-width" => 0 };
                self.texte_lie("comp.teamstats.StatValueHeaderLong", lt, &SOUS_TITRE_LIGNE, css)?;
                let ev = self.c_page_equipes()?;
                self.dt_bouton(lt, "Equipes", ev)?;
                let valeur = format!("{COL}valeur");
                let cols = ["position".to_string(), "team".to_string(), valeur.clone()];
                let o = Tab { haut: LIGNE_EQUIPE, barre: 0, ..Tab::default() };
                self.dt_tableau(v, &format!("equipes{n}"), "comp.TeamStats.Teams", Some(EQUIPES_FM.1), &cols, &valeur, o)?;
            }
        }
        Ok(())
    }

    /// l'événement de FM : sa page Stats d'équipe, ouverte sur la stat `type`
    fn c_page_equipes(&self) -> Result<Value> {
        let s = self.source("CompLeagueTeamStatsList")?;
        let ev = s
            .t
            .toutes_refs()
            .filter_map(|x| va(x, &["data", "Events"]))
            .find(|e| e.get("m_bytes").and_then(octets).is_some_and(|b| contient(&b, "startingType")))
            .cloned();
        ev.ok_or_else(|| absent("page Stats d'équipe"))
    }

    // ---------- la page
    fn c_construire(&mut self) -> Result<()> {
        let t = &self.o.t;
        let racine = t.racine().and_then(|r| t.enfants(r).into_iter().find(|&r| typ(t, r) == "ComponentElement"));
        let racine = racine.ok_or_else(|| absent(CARTE))?;
        for k in self.o.t.enfants(racine) {
            if !self.o.t.template_alias(k).is_empty() {
                self.o.t.retirer(k);
            }
        }
        let morceaux = self.o.t.sd(racine).and_then(|d| d.get("m_components")).and_then(Value::as_list).unwrap_or(&[]).to_vec();
        let mut faits = 0;
        for m in &morceaux {
            let params = self.o.t.reference_mut(rid(m)).and_then(|x| va_mut(x, &["data", "Parameters"])).and_then(Value::as_list_mut);
            for p in params.into_iter().flatten() {
                p.set("name", Value::from("comp"));
                p.set("type", mapv(vec![("id", Value::Int(COMPETITION))]));
                p.set("m_serialisedType", Value::Int(COMPETITION));
                faits += 1;
            }
        }
        if faits != 1 {
            return Err(absent(format!("{CARTE} : paramètres")));
        }
        let nom = self.c.version(PREFIXE, VERSION);
        nommer(&mut self.o.t, racine, &nom);
        self.dt_regles(racine)?;
        let page = self.dt_fond(racine, vec![])?;
        let entiers: Vec<String> = (0..stats().len()).map(|i| format!("{ENTIER}{i}")).collect();
        let mut variables: Vec<(&str, String)> = [ONGLET, DETAIL, STAT, FAMILLE, FAMILLE_STAT].iter().map(|v| (*v, "Int|0|".to_string())).collect();
        variables.extend([("stage", "Int|-1|".to_string()), ("nextseason", "Bool|0|".to_string())]);
        variables.extend(entiers.iter().enumerate().map(|(i, e)| (e.as_str(), format!("Int|{i}|"))));
        let v = self.dt_variables(page, &variables)?;
        self.dt_tailles(v, |s, cadre| {
            s.c_bandeau(cadre)?;
            s.dt_onglets(cadre, &[
                tx("Vue d'ensemble", "Overview"), tx("Classements", "Rankings"), tx("Joueurs", "Players"),
                tx("Nuages", "Scatter plots"), tx("Stat en détail", "Stat in detail"), tx("Équipes", "Teams"),
            ])?;
            let sw = s.dt_aiguille(cadre, ONGLET, "")?;
            for onglet in [Self::c_ensemble, Self::c_classements, Self::c_joueurs, Self::c_nuages, Self::c_detail, Self::c_equipes] {
                let b = s.boite(sw, pl(), &[])?;
                onglet(s, b)?;
            }
            Ok(())
        })
    }

    // ---------- nos cellules
    /// trait et photo à la couleur du poste, « i », nom (clic = fiche), logo du club ; ligne orange = club du joueur
    fn c_joueur(&mut self) -> Result<()> {
        let e = self.dt_racine("Joueur", &[("binding", TYPE_PERSONNE, false), ("team", EQUIPE, true)])?;
        self.style(e, fus(cent(), css! { "flex-direction" => "row", "align-items" => "center" }))?;
        let v = self.si(e, "team.IsHuman", false)?;
        let v = etendu(&mut self.o, v)?;
        calque(&mut self.o, self.src, v, "", css! { "background-color" => ORANGE_LIGNE }, &[])?;
        self.dt_fond_clic(e)?;
        self.dt_trait(e, 20)?;
        self.dt_rond(e, PHOTO - 2, css! { "margin-right" => 7 }, true)?;
        self.p_info(e)?;
        self.dt_nom(e, &TEXTE_LIGNE)?;
        let g = self.boite(e, css! { "flex-grow" => 1 }, &[])?;
        let b = self.boite(e, css! { "flex-shrink" => 0, "margin-left" => 6, "margin-right" => 6 }, &[])?;
        self.q_logo(b, 22.0)?;
        self.p_laisser_passer(g);
        self.p_laisser_passer(b);
        Ok(())
    }

    /// la cellule de FM, cliquable : détail de sa stat (STAT est donnée par la colonne)
    fn c_valeur(&mut self, nom: &str, modele: Modl) -> Result<()> {
        let e = self.dt_racine(nom, &[("binding", 0, true), (STAT, 0, true), (FAMILLE_STAT, 0, true)])?;
        self.style(e, cale())?;
        self.cellule(e, modele.0, modele.1, &[("binding", "binding", 0)], vec![])?;
        let ev = self.dt_vers(STAT);
        self.dt_bouton(e, "Valeur", ev)
    }

    fn c_podium(&mut self) -> Result<()> {
        // la ligne entière : une valeur simple à côté du joueur restait vide en jeu
        let e = self.dt_racine("Podium", &[("ligne", T_LIGNE, false)])?;
        self.style(e, cent())?;
        let e = self.remap(e, &[("binding", "ligne.player", TYPE_PERSONNE), ("team", "ligne.team", EQUIPE)], cale())?;
        self.dt_postes(e, css! { "opacity" => HERO_COULEUR }, 0, true)?;
        self.dt_fond_clic(e)?;
        self.dt_rond(e, 92, css! { "margin-top" => 6 }, true)?;
        let x = self.texte_lie("ligne.statvalue", e, &GROS_CHIFFRE, css! { "flex-shrink" => 0 })?;
        self.dt_sans_clic(x);
        let css = css! {
            "align-items" => "center", "justify-content" => "center", "max-width" => pct(100.0), "padding-left" => 6, "padding-right" => 6,
        };
        let lg = self.rangee(e, css)?;
        self.dt_sans_clic(lg);
        self.p_info(lg)?;
        self.dt_nom(lg, &SOUS_TITRE_LIGNE)?;
        let b = self.boite(e, css! { "position" => "absolute", "right" => 10, "top" => 8 }, &[])?;
        self.q_logo(b, 30.0)?;
        self.p_laisser_passer(b);
        Ok(())
    }

    fn c_tuile(&mut self) -> Result<()> {
        let e = self.dt_racine("Tuile", &[("binding", TYPE_PERSONNE, false)])?;
        self.style(e, fus(cent(), css! { "flex-direction" => "row", "align-items" => "center", "padding-left" => 12 }))?;
        self.dt_fond_clic(e)?;
        self.dt_rond(e, 42, css! { "margin-right" => 8 }, true)?;
        self.p_info(e)?;
        self.dt_nom(e, &TEXTE_LIGNE)
    }

    /// le chiffre du premier : une colonne à part, une 2e donnée dans la cellule du joueur restait vide en jeu
    fn c_gros(&mut self) -> Result<()> {
        let e = self.dt_racine("Gros", &[("binding", 0, true)])?;
        self.style(e, fus(cale(), css! { "align-items" => "flex-end", "padding-right" => 10 }))?;
        self.dt_fond_clic(e)?;
        let x = self.texte_lie("binding", e, &GROS_CHIFFRE_LIGNE, css! { "font-size" => 26 })?;
        self.dt_sans_clic(x);
        Ok(())
    }

    fn c_bande(&mut self, parent: i64, large: f64) -> Result<i64> {
        let css = css! { "height" => BARRE, "overflow" => "hidden", "flex-shrink" => 0, "width" => large };
        let z = self.boite(parent, css, &[])?;
        Ok(self.dt_sans_clic(z))
    }

    /// la partie visible du carré : une bande de BARRE px, avec sa valeur ou d'une couleur donnée
    fn c_barre(&mut self, carre: i64, fond: Css, valeur: Option<(&str, usize)>) -> Result<()> {
        let css = css! {
            "position" => "absolute", "left" => 0, "right" => 0, "bottom" => 0, "height" => BARRE, "overflow" => "hidden",
            "align-items" => "center", "justify-content" => "center",
        };
        let b = self.boite(carre, fus(css, fond), &[])?;
        self.dt_sans_clic(b);
        if let Some((chemin, famille)) = valeur {
            // en calque : l'opacité pâlirait aussi la valeur
            let css = css! { "opacity" => TRAIT_COULEUR, "border-radius" => 0 };
            calque(&mut self.o, self.src, b, "", css, &[FAMILLES[famille].1])?;
            let x = self.texte_lie(chemin, b, &VALEUR_LIGNE, css! { "font-size" => 12, "color" => [1.0, 1.0, 1.0, 1.0] })?;
            self.dt_sans_clic(x);
        }
        Ok(())
    }

    /// buts puis passes décisives, bout à bout
    fn c_decisif(&mut self) -> Result<()> {
        let (bout, large) = DECISIF;
        let e = self.dt_racine("Decisif", &[("ligne", T_LIGNE, false)])?;
        self.style(e, fus(cent(), css! { "justify-content" => "center" }))?;
        self.dt_fond_clic(e)?;
        let z = self.c_bande(e, large)?;
        let a = self.dt_carre(z, (A2, 0.0, bout * FOIS), large, "left")?;
        self.style(a, css! { "min-width" => BARRE_MIN })?;
        self.c_barre(a, vec![], Some(("ligne.contextstatvalue2", ATT)))?;
        let suite = self.boite(a, fus(coin(), css! { "left" => pct(100.0) }), &[])?;
        self.dt_sans_clic(suite);
        let b = self.dt_carre(suite, (A1, 0.0, bout * FOIS), large, "left")?;
        self.style(b, css! { "min-width" => BARRE_MIN })?;
        self.c_barre(b, vec![], Some(("ligne.contextstatvalue1", CRE)))
    }

    /// buts - xG : barre verte à droite de l'axe, rouge à gauche
    fn c_ecart(&mut self) -> Result<()> {
        let (bout, large) = ECART_XG;
        let e = self.dt_racine("Ecart", &[("ligne", T_LIGNE, false)])?;
        self.style(e, fus(cent(), css! { "flex-direction" => "row", "align-items" => "center" }))?;
        self.dt_fond_clic(e)?;
        let gauche = self.c_bande(e, large)?;
        let c = self.dt_carre(gauche, (V, 0.0, -bout * FOIS), large, "right")?;
        self.c_barre(c, css! { "background-color" => BARRE_ROUGE }, None)?;
        let css = css! { "width" => 1, "height" => BARRE + 6, "background-color" => [1.0, 1.0, 1.0, 0.35], "flex-shrink" => 0 };
        let axe = self.boite(e, css, &[])?;
        self.dt_sans_clic(axe);
        let droite = self.c_bande(e, large)?;
        let c = self.dt_carre(droite, (V, 0.0, bout * FOIS), large, "left")?;
        self.c_barre(c, css! { "background-color" => BARRE_VERTE }, None)?;
        let (m, g) = CELLULE_TEXTE;
        let v = self.cellule(e, m, g, &[("binding", "ligne.statvalue", 0)], css! { "width" => 60, "margin-left" => 8 })?;
        self.dt_sans_clic(v);
        Ok(())
    }

    /// recouvre `parent` quand la donnée atteint `seuil` : un carré qui passe d'un coup de 0 à plus grand que lui (`ecart` : ce qui
    /// sépare le seuil de la valeur juste en dessous)
    fn c_palier(&mut self, parent: i64, seuil: f64, ecart: f64, css: Css, classes: &[&str]) -> Result<()> {
        let c = self.dt_carre(parent, (V, seuil - ecart, seuil), f64::from(PALIER), "left")?;
        self.style(c, css! { "max-width" => PALIER, "max-height" => PALIER })?;
        // la couleur dans un enfant : FM arrondit le carré lui-même, plus il est grand plus il s'efface
        self.boite(c, fus(fus(partout(), css! { "border-radius" => 0 }), css), classes)?;
        Ok(())
    }

    /// une valeur d'un mur du championnat, plus bleue à chaque palier
    fn c_mur(&mut self) -> Result<()> {
        let e = self.dt_racine("Mur", &[("ligne", T_LIGNE, false)])?;
        self.style(e, cale())?;
        let css = css! { "position" => "absolute", "left" => 1, "right" => 1, "top" => 1, "bottom" => 1, "overflow" => "hidden" };
        let fond = self.boite(e, css, &[])?;
        self.dt_sans_clic(fond);
        for palier in MURS {
            self.c_palier(fond, f64::from(palier) * FOIS, 0.9 * FOIS, css! { "opacity" => 0.10 }, &[FAMILLES[DEF].1])?;
        }
        self.texte_lie("ligne.statvalue", e, &VALEUR_LIGNE, vec![])?;
        let ev = self.dt_vers(STAT);
        self.dt_bouton(e, "Mur", ev)
    }

    /// la pastille de FM, sur la note de la ligne de saison (la liste ne donne que le texte ou 790) ; dessous, le texte de la liste
    fn c_note(&mut self) -> Result<()> {
        let e = self.dt_racine("Note", &[("ligne", T_LIGNE, false)])?;
        self.style(e, cale())?;
        let css = css! { "width" => NOTE_PLACE.0, "height" => NOTE_PLACE.1, "flex-grow" => 0, "flex-shrink" => 0 };
        let p = self.boite(e, fus(cale(), css), &[])?;
        // joueur parti du club : FM vide sa ligne de saison ; notre pastille, plus étroite que celle de FM qui la recouvre sinon
        // shortcut: gris sous 7, les couleurs de FM pour les très mauvaises notes manquent ; à ajouter si la carte montre autre chose que les meilleurs
        for (seuil, fond, bord) in [
            (0, [0.37, 0.37, 0.37, 1.0], [0.56, 0.56, 0.58, 1.0]),
            (699, [0.34, 0.443, 0.0, 1.0], [0.6, 0.67, 0.384, 1.0]),
            (799, [0.05, 0.44, 0.01, 1.0], [0.45, 0.68, 0.43, 1.0]),
        ] {
            let v = self.c_si(p, V, OP_SUP, seuil)?;
            let css = css! {
                "position" => "absolute", "left" => (NOTE_PLACE.0 - 44.0) / 2.0, "top" => (NOTE_PLACE.1 - 16.0) / 2.0, "width" => 44, "height" => 16,
                "border-radius" => 8, "border-width" => 1, "background-color" => fond, "border-color" => bord,
            };
            self.boite(v, css, &[])?;
        }
        self.texte_lie("ligne.statvalue", p, &VALEUR_LIGNE, css! { "font-size" => 12 })?;
        self.c_saisons(p, C_NOTE_SAISON)?;
        let ev = self.dt_vers(STAT);
        self.dt_bouton(e, "Note", ev)
    }

    fn c_note_saison(&mut self) -> Result<()> {
        let oui = self.c_ligne_saison("NoteSaison", Value::from(NOTE_PLACE.0), NOTE_PLACE.1)?;
        self.style(oui, css! { "align-items" => "center", "justify-content" => "center" })?;
        self.cellule(oui, S_NOTE.0, S_NOTE.1, &[("binding", "saison.AverageRating", 0)], vec![])?;
        Ok(())
    }

    /// les lignes de saison du joueur de `ligne`, toutes au même endroit : seule celle de la compétition affiche quelque chose
    fn c_saisons(&mut self, parent: i64, modele: Modl) -> Result<()> {
        let css = css! { "position" => "absolute", "left" => 0, "top" => 0, "width" => 1, "height" => 0 };
        self.dt_liste(parent, "Saisons", css, modele.1, ("ligne.player.SeasonStatsList", "saison"))
    }

    /// racine d'un modèle de c_saisons ; rend la boîte montrée pour la compétition de la page
    fn c_ligne_saison(&mut self, nom: &str, large: Value, haut: f64) -> Result<i64> {
        let e = self.dt_racine(nom, &[("saison", T_SAISON, false)])?;
        self.style(e, css! { "position" => "absolute", "left" => 0, "top" => 0, "width" => large, "height" => haut })?;
        Ok(self.c_compare(e, "saison.Competition.UniqueId", OP_EGAL, "comp.UniqueId")?[1])
    }

    /// les cases des deux échelles d'un nuage : championnat, coupe ; seule la bonne est construite
    fn c_echelles(&mut self, parent: i64) -> Result<[i64; 2]> {
        self.c_compare(parent, "comp.NumberOfTeams", OP_SUP, &format!("{ENTIER}{EQUIPES_LIGUE}"))
    }

    /// [sinon, vrai] : les deux cases d'une comparaison de deux nombres de FM
    pub(super) fn c_compare(&mut self, parent: i64, a: &str, op: i32, b: &str) -> Result<[i64; 2]> {
        let sw = self.copier("NonPlayerReportPersonalBlock", "comparaison de deux nombres", parent, vec![], |t, r| {
            typ(t, r) == "BindableSwitchElement"
                && t.sd(r).and_then(|d| va(d, &["Binding", "m_visualFunction", "m_target", "m_guid"])).and_then(Value::as_str) == Some(FN_EGAUX)
        })?;
        vider(&mut self.o.t, sw);
        nommer(&mut self.o.t, sw, "");
        fixer_classes(&mut self.o.t, sw, &[]);
        self.style(sw, partout())?;
        let mut args = args_de(&self.o.t, sw, "Binding")?;
        for x in args.iter_mut().filter(|x| x.0.starts_with(b"SI.VisualScripting.EnumVisualArg")) {
            x.1 = op.to_le_bytes().to_vec();
        }
        for (x, chemin) in args.iter_mut().filter(|x| x.0.starts_with(T_CHEMIN)).zip([a, b]) {
            x.1 = crate::pouces::chemin_arg(chemin);
        }
        poser_args(&mut self.o.t, sw, "Binding", &args);
        Ok([self.boite(sw, partout(), &[])?, self.boite(sw, partout(), &[])?])
    }

    /// une ligne du grand tableau : le joueur, sa stat du classement, puis sa ligne de saison dans la compétition
    fn c_saison(&mut self) -> Result<()> {
        let e = self.dt_racine("Saison", &[("ligne", T_LIGNE, false), (FAMILLE, 0, true)])?;
        let css = css! { "flex-direction" => "row", "align-items" => "center", "width" => pct(100.0), "height" => LIGNE_GEANTE };
        self.style(e, css)?;
        let boite = |large: f64| css! { "width" => large, "height" => LIGNE_GEANTE, "flex-shrink" => 0, "justify-content" => "center", "overflow" => "hidden" };
        let maps = [("binding", "ligne.player", TYPE_PERSONNE), ("team", "ligne.team", EQUIPE)];
        self.cellule(e, JOUEUR.0, JOUEUR.1, &maps, boite(NOM_LARGE))?;
        for (chemin, large, classes) in [
            ("ligne.player.PositionCombinedString", POSTE_LARGE, &GRIS_LIGNE),
            ("ligne.player.Age", AGE_LARGE, &TEXTE_LIGNE),
            ("ligne.statvalue", RANG_LARGE, &VALEUR_LIGNE),
        ] {
            let c = self.boite(e, fus(boite(large), css! { "padding-left" => 4 }), &[])?;
            self.texte_lie(chemin, c, classes, vec![])?;
        }
        let z = self.boite(e, fus(sp(), css! { "height" => LIGNE_GEANTE, "overflow" => "hidden" }), &[])?;
        let familles = self.dt_aiguille(z, FAMILLE, "")?;
        for (m, colonnes) in C_RANGS.iter().zip(SAISON) {
            let b = self.boite(familles, pl(), &[])?;
            let css = css! { "flex-direction" => "column", "flex-wrap" => "nowrap", "flex-shrink" => 0 };
            self.dt_liste(b, "Saisons", css, m.1, ("ligne.player.SeasonStatsList", "saison"))?;
            // des tirets SOUS la liste : la ligne de la compétition, quand le joueur en a une, les pousse hors de la case
            let tirets = self.boite(b, css! { "flex-direction" => "row", "height" => LIGNE_GEANTE, "flex-shrink" => 0 }, &[])?;
            for _ in colonnes {
                self.c_tiret(tirets)?;
            }
        }
        Ok(())
    }

    /// les colonnes d'une famille ; FM donne le détail d'un joueur pour la compétition nommée SelectedComp / Competition, à défaut son championnat (VU)
    fn c_rang_saison(&mut self, famille: usize) -> Result<()> {
        let e = self.dt_racine("Rang", &[("saison", T_SAISON, false)])?;
        self.style(e, css! { "flex-shrink" => 0 })?;
        let [non, oui] = self.c_compare(e, "saison.Competition.UniqueId", OP_EGAL, "comp.UniqueId")?;
        if let Some(sw) = self.o.t.parent_de(oui) {
            self.style(sw, css! { "position" => "relative", "flex-shrink" => 0 })?;
        }
        self.style(non, css! { "position" => "relative", "flex-shrink" => 0, "height" => 0 })?;
        self.style(oui, css! { "position" => "relative", "flex-shrink" => 0, "height" => POUSSE, "padding-bottom" => POUSSE - LIGNE_GEANTE, "flex-direction" => "column" })?;
        let maps = [("binding", "ligne.player", TYPE_PERSONNE), ("SelectedComp", "saison", T_SAISON), ("Competition", "saison.Competition", COMPETITION)];
        let oui = self.remap(oui, &maps, fus(pl(), css! { "flex-direction" => "row" }))?;
        for (_, _, chemin, modele) in SAISON[famille] {
            let c = self.boite(oui, fus(fus(cale(), sp()), css! { "height" => LIGNE_GEANTE }), &[])?;
            match modele {
                // FM donne 0 % tant que le joueur a trop peu tiré : tiret, poussé dehors dès que le taux dépasse 0
                Some(m) if m == S_CADRES => {
                    self.style(c, css! { "justify-content" => "flex-start", "align-items" => "stretch", "overflow" => "hidden" })?;
                    let v = self.dt_carre(c, (chemin, 0.0, 1.0), 100_000.0, "left")?;
                    self.style(v, css! {
                        "position" => "relative", "flex-shrink" => 0, "max-width" => pct(100.0), "max-height" => POUSSE, "overflow" => "hidden",
                        "padding-bottom" => 0, "flex-direction" => "column",
                    })?;
                    let v = self.boite(v, fus(cale(), css! { "height" => LIGNE_GEANTE, "flex-shrink" => 0 }), &[])?;
                    self.cellule(v, m.0, m.1, &[("binding", chemin, 0)], vec![])?;
                    self.c_tiret(c)?
                }
                Some(m) => self.cellule(c, m.0, m.1, &[("binding", chemin, if chemin == "saison" { T_SAISON } else { 0 })], vec![])?,
                None => self.texte_lie(chemin, c, &TEXTE_LIGNE, vec![])?,
            };
        }
        Ok(())
    }

    fn c_tiret(&mut self, parent: i64) -> Result<i64> {
        let c = self.boite(parent, fus(fus(cale(), sp()), css! { "height" => LIGNE_GEANTE, "min-height" => LIGNE_GEANTE, "flex-shrink" => 0 }), &[])?;
        self.texte_fixe("–", c, &["body-md", "global-text-secondary", "content-no-wrap"], vec![])
    }

    fn c_valeur_equipe(&mut self) -> Result<()> {
        let e = self.dt_racine("Equipe", &[("binding", T_VALEUR, false)])?;
        self.style(e, fus(cale(), css! { "align-items" => "flex-end", "padding-right" => 10 }))?;
        self.texte_lie("binding.DisplayValue", e, &VALEUR_LIGNE, vec![])?;
        let ev = self.c_page_equipes()?;
        self.dt_bouton(e, "Equipe", ev)
    }

    fn c_si(&mut self, parent: i64, chemin: &str, op: i32, seuil: i32) -> Result<i64> {
        let v = self.si_entier(parent, chemin, op, seuil)?;
        self.style(v, css! { "position" => "absolute", "left" => 0, "top" => 0, "width" => 0, "height" => 0 })?;
        Ok(v)
    }

    fn c_point(&mut self) -> Result<()> {
        let e = self.dt_racine("Point", &[("ligne", T_LIGNE, false)])?;
        self.style(e, coin())?;
        self.c_saisons(e, C_POINT_SAISON)
    }

    fn c_bulle(&mut self) -> Result<()> {
        let e = self.dt_racine("Bulle", &[("binding", TYPE_PERSONNE, false), ("ligne", T_LIGNE, false), ("saison", T_SAISON, false)])?;
        // place donnée : une bulle de FM n'en a pas ; largeur, marges, tête et 22 px par ligne de dt_bulle
        self.style(e, css! { "width" => 290, "height" => 28 + 62 + 22 * (BULLE.len() as i32 + 1) })?; // un axe est toujours déjà dans BULLE
        let duos = self.dt_aiguille(e, DUO, "")?;
        for d in DUOS {
            let mut lignes = vec![(d.y.1, affichee(d.y.0)), (d.x.1, affichee(d.x.0))];
            lignes.extend(BULLE.into_iter().filter(|b| b.0 != d.y.1 && b.0 != d.x.1));
            let b = self.boite(duos, vec![], &[])?;
            self.dt_bulle(b, &lignes)?;
        }
        Ok(())
    }

    /// un joueur : un point, avec une bulle au survol au-dessus de `bulle`, et sa photo au-dessus de `photo`
    fn c_point_saison(&mut self) -> Result<()> {
        let oui = self.c_ligne_saison("PointSaison", Value::from(0.0), 0.0)?;
        let rm = self.remap(oui, &[("binding", "ligne.player", TYPE_PERSONNE)], coin())?;
        let duos = self.dt_aiguille(rm, DUO, "")?;
        self.style(duos, coin())?;
        for d in DUOS {
            let b = self.boite(duos, coin(), &[])?;
            for (k, z) in self.c_echelles(b)?.into_iter().enumerate() {
                let axe = |a: &AxeDuo| (a.0, a.2[k].0 * fois(a.0), a.2[k].1 * fois(a.0));
                for (case, taille) in self.dt_par_taille(z, coin())? {
                    let c = self.dt_place(case, taille, axe(&d.x), axe(&d.y))?;
                    let css = css! { "position" => "absolute", "left" => -POINT / 2, "top" => -POINT / 2, "width" => POINT, "height" => POINT };
                    let p = self.boite(c, css, &[])?;
                    self.dt_postes(p, css! { "opacity" => TRAIT_COULEUR }, POINT / 2, true)?;
                    for (seuil, cote, photo) in [(d.bulle[k], POINT, false), (d.photo[k], PHOTO_NUAGE, true)] {
                        let v = self.c_si(c, d.y.0, OP_SUP, (seuil * fois(d.y.0)).round() as i32)?;
                        let bulle = self.dt_survol(v, cote, photo)?;
                        let maps = [("binding", "binding", TYPE_PERSONNE), ("ligne", "ligne", T_LIGNE), ("saison", "saison", T_SAISON)];
                        self.cellule(bulle, C_BULLE.0, C_BULLE.1, &maps, vec![])?;
                    }
                }
            }
        }
        Ok(())
    }
}

const VOIR_TOUT: T = tx("voir tout", "see all");
const TEXTE_LIGNE: [&str; 4] = ["body-md", "global-text-primary", "content-no-wrap", "content-ellipsis"];

// ------------------------------------------------------------------------------------------------- objets partagés
pub const BUNDLES: &[&str] =
    &["ui-tablefactories_assets_all.bundle", "ui-panelids_assets_all.bundle", "gamemodules_assets_gameworld.bundle"];
const COL: &str = "uipicker-datac-";
const ENTREE: &str = "UIPicker Data competition";

/// la donnée d'une colonne de FM
fn donnee(r: &Value) -> Result<String> {
    let l = r.get("m_valueBindings").and_then(Value::as_list).and_then(|l| l.first());
    Ok(txt(l.and_then(|l| l.get("to")).ok_or_else(|| absent("donnée d'une colonne"))?, "m_path"))
}

/// colonne recopiée ; cellule : la nôtre, avec ses données
fn colonne(modele: &Value, nom: &str, largeur: f64, cellule: Option<(Modl, Vec<Value>)>, croissant: bool) -> Value {
    let mut r = colonne_de(modele, &format!("{COL}{nom}"), largeur, croissant);
    if let Some((c, liens)) = cellule {
        poser(&mut r, &["m_uxmlRef", "m_AssetGUID"], Value::from(c.1));
        r.set("m_valueBindings", Value::List(liens));
    }
    r
}

fn colonnes_joueurs(a: &mut Atelier, retirer: bool) -> Result<bool> {
    let (pid, avant) = objet(a, JOUEURS_FM.0)?;
    let fm = colonnes_de(&avant);
    let mut tt = avant.clone();
    let lignes = liste_mut(&mut tt, &["m_rowData"])?;
    lignes.retain(|r| !txt(r, "m_id").starts_with(COL));
    if !retirer {
        let joueur = mapping("binding", "binding.player", TYPE_PERSONNE);
        let equipe = mapping("team", "binding.team", EQUIPE);
        let de_fm = |s: &str| fm.get(s).ok_or_else(|| absent(format!("colonne {s}")));
        let nom = de_fm("player")?;
        lignes.push(colonne(nom, "nom", NOM_LARGE, Some((JOUEUR, vec![joueur.clone(), equipe])), true));
        let stats = stats();
        // la compétition seule : la valeur de la liste et ses annexes, avec leur titre et leur tri de FM
        let (valeur, annexe1, annexe2) = (de_fm("statvalue")?, de_fm("context-value-1")?, de_fm("context-value-2")?);
        let clic = |s: &str| {
            let i = rang(&stats, s);
            [mapping(STAT, &format!("{ENTIER}{i}"), 0), mapping(FAMILLE_STAT, &format!("{ENTIER}{}", serie(i)), 0)]
        };
        let celle_du_bloc = [mapping(STAT, STAT, 0), mapping(FAMILLE_STAT, FAMILLE_STAT, 0)];
        for (m, id, large, clic) in [
            (valeur, "valeur", 64.0, celle_du_bloc.clone()),
            (valeur, "valeur-large", 90.0, celle_du_bloc.clone()),
            (annexe1, "passes", 64.0, celle_du_bloc),
            (annexe2, "buteurs-buts", 64.0, clic("goals")),
            (valeur, "buteurs-xg", 64.0, clic("expected-goals")),
            (annexe1, "buteurs-matchs", 64.0, clic("apps")),
        ] {
            lignes.push(colonne(m, id, large, Some((C_TEXTE, std::iter::once(mapping("binding", &donnee(m)?, 0)).chain(clic).collect())), false));
        }
        lignes.push(colonne(valeur, "gros", 58.0, Some((C_GROS, vec![mapping("binding", &donnee(valeur)?, 0)])), false));
        let ligne = mapping("ligne", "binding", T_LIGNE);
        lignes.push(colonne(valeur, "saison", SAISON_LARGE, Some((C_SAISON, vec![ligne.clone(), mapping(FAMILLE, FAMILLE, 0)])), false));
        lignes.push(colonne(valeur, "mur", 64.0, Some((C_MUR, vec![ligne.clone()])), false));
        lignes.push(colonne(valeur, "note", 64.0, Some((C_NOTE, vec![ligne.clone()])), false));
        lignes.push(colonne(valeur, "podium", 180.0, Some((C_PODIUM, vec![ligne.clone()])), false));
        lignes.push(colonne(nom, "tuile", 116.0, Some((C_TUILE, vec![joueur])), true));
        lignes.push(colonne(annexe1, "decisif", DECISIF.1 + 10.0, Some((C_DECISIF, vec![ligne.clone()])), false));
        for (nom, croissant) in [("ecart-haut", false), ("ecart-bas", true)] {
            let large = 2.0 * ECART_XG.1 + 72.0;
            lignes.push(colonne(valeur, nom, large, Some((C_ECART, vec![ligne.clone()])), croissant));
        }
    }
    Ok(poser_objet(a, pid, &avant, tt))
}

fn colonnes_equipes(a: &mut Atelier, retirer: bool) -> Result<bool> {
    let (pid, avant) = objet(a, EQUIPES_FM.0)?;
    let mut tt = avant.clone();
    let lignes = liste_mut(&mut tt, &["m_rowData"])?;
    lignes.retain(|r| !txt(r, "m_id").starts_with(COL));
    if !retirer {
        let mut r = lignes.iter().find(|r| txt(r, "m_id") == "value").cloned().ok_or_else(|| absent("colonne value des équipes"))?;
        r.set("m_id", Value::from(format!("{COL}valeur")));
        poser(&mut r, &["m_uxmlRef", "m_AssetGUID"], Value::from(C_EQUIPE.1));
        lignes.push(r);
    }
    Ok(poser_objet(a, pid, &avant, tt))
}

/// le panneau reçoit la compétition au lieu d'une liste toute faite
fn panneau(a: &mut Atelier, retirer: bool) -> Result<bool> {
    let (pid, avant) = objet(a, CARTE)?;
    let mut tt = avant.clone();
    let param = if retirer { "playerstatslist" } else { "comp" };
    poser(&mut tt, &["m_panelDescription", "parameters"], Value::List(vec![Value::from(param)]));
    Ok(poser_objet(a, pid, &avant, tt))
}

/// une entrée avant « Stats de joueurs », avec la compétition et les conditions de cette entrée ; id : celui du panneau
fn menu(a: &mut Atelier, id: Value, retirer: bool) -> Result<bool> {
    let (pid, avant) = objet(a, "CompEntitySubtabs")?;
    let mut tt = avant.clone();
    let refs = liste_mut(&mut tt, &["references", "RefIds"])?;
    let nos: Vec<i64> = refs.iter().filter(|r| entree(r).starts_with(ENTREE)).map(rid).collect();
    refs.retain(|r| !nos.contains(&rid(r)));
    let modele = refs.iter().find(|r| entree(r) == "Player Stats").cloned();
    let libre = refs.iter().map(rid).max().unwrap_or(0) + 1;
    let mut places = 0;
    let mut enfants_de = |d: &mut Value| {
        let Some(l) = d.get_mut("ChildList").and_then(Value::as_list_mut) else { return };
        l.retain(|c| !nos.contains(&rid(c)));
        if !retirer && modele.as_ref().is_some_and(|m| l.iter().any(|c| rid(c) == rid(m))) {
            l.insert(0, mapv(vec![("rid", Value::Int(libre))]));
            places += 1;
        }
    };
    refs.iter_mut().filter_map(|r| r.get_mut("data")).for_each(&mut enfants_de);
    liste_mut(&mut tt, &["m_submenus"])?.iter_mut().for_each(&mut enfants_de);
    if !retirer {
        let mut n = modele.filter(|_| places == 1).ok_or_else(|| absent("menu : Stats de joueurs"))?;
        n.set("rid", Value::Int(libre));
        let nom = format!("{ENTREE} v{VERSION}");
        for (chemin, v) in [
            (&["debug_name"][..], Value::from(nom.as_str())),
            (&["name"], Value::from(nom.as_str())),
            (&["PropertyValue", "m_displayValue"], mapv(vec![("GameID", Value::Int(LIBELLE_MENU))])),
            (&["PropertyValue", "m_indicatorType"], Value::Int(TYPE_DATA)),
            (&["PropertyValue", "m_panelIDRef", "m_AssetGUID"], Value::from(PANNEAU_GUID)),
            (&["PropertyValue", "m_openEvent", "m_panelReference", "asset", "m_AssetGUID"], Value::from(PANNEAU_GUID)),
            (&["PropertyValue", "m_panelUID"], id),
        ] {
            poser(n.get_mut("data").ok_or_else(|| absent("menu : Stats de joueurs"))?, chemin, v);
        }
        liste_mut(&mut tt, &["references", "RefIds"])?.push(n);
    }
    Ok(poser_objet(a, pid, &avant, tt))
}

pub fn autres(a: &mut [Atelier], _o: &[Option<Atelier>], retirer: bool, _classique: bool) -> Result<Vec<String>> {
    let id = objet(&a[1], CARTE)?.1.get("m_id").cloned().ok_or_else(|| absent("identifiant du panneau"))?;
    let faits = [
        ("colonnes des joueurs", colonnes_joueurs(&mut a[0], retirer)?),
        ("colonnes des équipes", colonnes_equipes(&mut a[0], retirer)?),
        ("panneau", panneau(&mut a[1], retirer)?),
        ("menu", menu(&mut a[2], id, retirer)?),
    ];
    Ok(faits.iter().filter(|f| f.1).map(|f| format!("Data du championnat : {}", f.0)).collect())
}

// ------------------------------------------------------------------------------------------------- pose
fn modeles() -> Vec<&'static str> {
    std::iter::once(CARTE).chain(CELLULES.iter().chain(&C_RANGS).map(|m| m.0)).collect()
}

fn marque(t: &Modele) -> bool {
    a_prefixe(t, PREFIXE)
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let src = c.sources()?;
    let mut e = page(c, &src, CARTE, PREFIXE, |p| p.c_construire())?;
    e.extend(page(c, &src, JOUEUR.0, PREFIXE, |p| p.c_joueur())?);
    e.extend(page(c, &src, C_LISTE.0, PREFIXE, |p| p.c_carte_liste())?);
    e.extend(page(c, &src, C_TEXTE.0, PREFIXE, |p| p.c_valeur("Texte", CELLULE_TEXTE))?);
    e.extend(page(c, &src, C_NOTE.0, PREFIXE, |p| p.c_note())?);
    e.extend(page(c, &src, C_MUR.0, PREFIXE, |p| p.c_mur())?);
    e.extend(page(c, &src, C_SAISON.0, PREFIXE, |p| p.c_saison())?);
    for (f, m) in C_RANGS.into_iter().enumerate() {
        e.extend(page(c, &src, m.0, PREFIXE, |p| p.c_rang_saison(f))?);
    }
    e.extend(page(c, &src, C_NOTE_SAISON.0, PREFIXE, |p| p.c_note_saison())?);
    e.extend(page(c, &src, C_PODIUM.0, PREFIXE, |p| p.c_podium())?);
    e.extend(page(c, &src, C_TUILE.0, PREFIXE, |p| p.c_tuile())?);
    e.extend(page(c, &src, C_GROS.0, PREFIXE, |p| p.c_gros())?);
    e.extend(page(c, &src, C_DECISIF.0, PREFIXE, |p| p.c_decisif())?);
    e.extend(page(c, &src, C_ECART.0, PREFIXE, |p| p.c_ecart())?);
    e.extend(page(c, &src, C_EQUIPE.0, PREFIXE, |p| p.c_valeur_equipe())?);
    e.extend(page(c, &src, C_NUAGE.0, PREFIXE, |p| p.c_carte_nuage())?);
    e.extend(page(c, &src, C_POINT.0, PREFIXE, |p| p.c_point())?);
    e.extend(page(c, &src, C_POINT_SAISON.0, PREFIXE, |p| p.c_point_saison())?);
    e.extend(page(c, &src, C_BULLE.0, PREFIXE, |p| p.c_bulle())?);
    e.extend(page(c, &src, C_TITRES.0, PREFIXE, |p| p.c_titres())?);
    e.extend(page(c, &src, C_TABLEAU.0, PREFIXE, |p| p.c_grand_tableau())?);
    e.extend(c.remettre(&ANCIENS, &marque)?.2);
    e.extend(libelle(c, Some(&src))?);
    Ok((true, vec![format!("page Data du championnat : {} modèles", modeles().len())], e))
}

pub fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    let (ok, msgs, mut e) = c.remettre(&[&modeles()[..], &ANCIENS].concat(), &marque)?;
    if !a_prefixe(&c.actuel(super::data_equipe::CARTE)?.t, super::data_equipe::PREFIXE) {
        e.extend(libelle(c, None)?);
    }
    Ok((ok, msgs, e))
}

#[cfg(test)]
mod tests {
    #[test]
    fn chaque_colonne_a_sa_stat() {
        let l = super::stats();
        assert!(super::SAISON.iter().flatten().all(|c| c.1.is_empty() || l.iter().any(|x| x.1 == c.1)));
        assert!(super::VUES.iter().all(|v| l.iter().any(|x| x.1 == v.2)));
    }

    #[test]
    fn chaque_stat_a_son_numero() {
        let l: Vec<i64> = super::stats().iter().map(|x| super::numero(x.1).unwrap()).collect();
        assert_eq!(l.iter().collect::<std::collections::HashSet<_>>().len(), l.len());
    }
}
