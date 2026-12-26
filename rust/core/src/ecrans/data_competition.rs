//! Page « Data du championnat » (essai Python essai_data_competition v6, validé en jeu) : une entrée « Data » dans
//! Compétition > Stats. 5 onglets : Vue d'ensemble, Classements, Tous les joueurs, Nuages (deux, au choix parmi DUOS), Équipes.
//! Clic (règle du joueur) : une stat, une tuile ou une photo = tous les joueurs classés sur cette stat ; seul le NOM ouvre la
//! fiche. Briques `dt_` : data_equipe.rs.
//!
//! Le panneau de téléphone CompetitionSitePlayerStatsDetailsCard, qu'aucun écran PC n'ouvre, est réécrit et reçoit `comp` ; nos
//! cellules prennent des modèles de FM que rien ne cite (MODELES).
//! - Joueurs = comp.PlayerStats.Players : FM choisit la liste par la variable `type`. Chaque ligne porte le joueur entier
//!   (binding.player) : les colonnes de l'effectif marchent avec « binding.player. » devant.
//! - Les listes 46 (tirs) et 63 (tacles) ont tous les joueurs de champ : le tableau trie sur sa colonne.
//! - Barres = carrés dont le côté suit la stat (échelle fixe), dans une bande de BARRE px.

use super::data_equipe::*;
use super::portail::{mettre, nommer, GAUCHE_A_DROITE};
use super::*;
use crate::hierarchie::OP_SUP;

// ------------------------------------------------------------------------------------------------- réglages
/// l'essai Python était en v6
const VERSION: i64 = 7;
/// px : grand tableau, équipes
const LIGNE_GEANTE: f64 = 33.0;
const LIGNE_EQUIPE: f64 = 29.0;
const BANDEAU: f64 = 96.0;
/// px, hauteur du 1er, du 2e, du 3e
const PODIUM: [f64; 3] = [232.0, 196.0, 196.0];
/// px, dans une petite tuile : le 1er, puis les 2e et 3e
const TUILE: (f64, f64) = (56.0, 26.0);
const BARRE: i32 = 18;
/// (valeur au bout de la barre, px) : buts + passes décisives ; écart buts - xG, de chaque côté
const DECISIF: (f64, f64) = (80.0, 225.0);
const ECART_XG: (f64, f64) = (12.0, 120.0);
/// un voile bleu de plus à chaque palier
const MURS: [i32; 6] = [8, 20, 40, 65, 95, 130];
/// lignes par colonne de « Meilleures notes »
const NOTES: f64 = 13.0;
/// px, dans un nuage
const PHOTO_NUAGE: i32 = 38;
const POINT: i32 = 14;
const NOM_LARGE: f64 = 215.0;
const STAT_LARGE: f64 = 80.0;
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
    detail: "const.Two",
    fiche: [
        "Age", APPS, "minutes.propertyvalue", NOTE_MOYENNE, BUTS, "expectedgoals.propertyvalue", PASSES,
        "keypasses.propertyvalue", "tacklecompleted.propertyvalue",
    ],
};

// ------------------------------------------------------------------------------------------------- morceaux de FM
pub(super) const CARTE: &str = "CompetitionSitePlayerStatsDetailsCard";
const PANNEAU_GUID: &str = "6583f361b834b144cb7eaff2b12b58df";
const JOUEURS_FM: (&str, &str) = ("CompetitionSitePlayerStatsTableFactory", "cc12d70f0dd1a614795e4d4a75f4bd69");
const EQUIPES_FM: (&str, &str) = ("CompetitionSiteTeamStatsTableFactory", "db978bbaf574b264e96d280acb81a038");
const T_LISTE: i64 = 1668313964;
const T_LIGNE: i64 = 879638394;
const T_EQUIPES: i64 = 1129534540;
const T_VALEUR: i64 = 1513318467;
const T_FILTRE: i64 = 1718185076;
const COMPETITION: i64 = 1145176089;

/// (modèle de FM cité nulle part, son guid)
type Modl = (&'static str, &'static str);
const JOUEUR: Modl = ("ClubHistoryRecordsAllTimeSelectionBlock", "aaddbdd8dd3290940a93155f7298bc3c");
const C_TEXTE: Modl = ("CompetitionClubsListRow", "7d7dc8b3b978e304b8536445e807ec18");
const C_NOTE: Modl = ("HierarchyPicWithTitleAndNumber", "efd1e3b995768f344a44c4b36b252027");
const C_PODIUM: Modl = ("ManagerPrinciples", "8eb5aadce44949f4c88cbece312fdd5d");
const C_TUILE: Modl = ("NationAndRankingRowSorted", "517fcc698c8a96e42a2e455bb9beafb4");
const C_DECISIF: Modl = ("NationCellSummaryFixWidth", "319cf996437ccc74ca8549df538498ca");
const C_ECART: Modl = ("NationalShortlistCell", "b9b71075ab7e02c4b8678c898c51c81b");
const C_MUR: Modl = ("PlayerContractTileRow", "d8e67f8798c7b5443953d5a66de1fce0");
const C_EQUIPE: Modl = ("PrincipleInformationBlock_4x2", "b4b9824b9c85af84782566cdc22a5040");
const C_NUAGE: Modl = ("TeamReportTeamAnalyticsCard", "52f5304b982f13f47be02534a1b6627e");
const C_LISTE: Modl = ("PersonNameRow", "3d62e852f8eda98499366f705414f03e");
const C_VALEUR: Modl = ("PlayerPortraitNamePriceCell", "34fc410c8f9e9744887fe535a1fe6792");
const C_GROS: Modl = ("NationInfoDerbiesRow", "a635db6da415649469d6ad326d02da4a");
/// un modèle par nuage de DUOS
const POINTS: [Modl; 10] = [
    ("SmallNationFlagAndTextTableCell", "8c26227fe1f93394cb8783146a8dda33"),
    ("ProgressBarTextCell", "3c5effa5205e51845a50decb364cef30"),
    ("TeamReportAnalystObservationsCard", "6dd212623d2630b4abb7c1237eb59fb2"),
    ("TeamReportPastMeetingsCard", "8989a346d8168874382cb34efae0eabd"),
    ("TeamReportScoutObservationsCard", "c5f166cb5c029d64c859308c39e793c4"),
    ("TeamReportTacticalSetupCard", "95b002a46c4d971459dfcbc4381582b7"),
    ("YouthReportSiteUnder18Card", "5e22523beb2204345908f467792cf018"),
    ("NationSiteAboutTheNationCard", "c12db2751739a3f4fb6df5f3419e07a9"),
    ("NationSiteCompetitionsCard", "cfd3f8c98357a9046bee41740597a1c2"),
    ("NationSiteNewsCard", "27b6ef8cdae1c78448d0d46074f90259"),
];
const CELLULES: [Modl; 13] = [
    JOUEUR, C_TEXTE, C_NOTE, C_PODIUM, C_TUILE, C_DECISIF, C_ECART, C_MUR, C_EQUIPE, C_NUAGE, C_LISTE, C_VALEUR, C_GROS,
];
/// portaient nos cellules dans les premiers essais, mais FM les affiche pendant les matchs : rendus à FM
const ANCIENS: [&str; 11] = [
    "MatchDugoutEvent_MatchAnalysis_4x4", "MatchDugoutEvent_MatchMomentum_4x8", "MatchDugoutEvent_Substitution_4x4",
    "MatchDugoutEvent_PassMap_4x8", "MatchDugoutEvent_Substitution_4x2", "MatchDugoutEvent_MatchMomentum_4x4",
    "MatchDugoutEvent_PassMap_4x2", "MatchDugoutEvent_xGStory_4x4", "MatchDugoutEvent_xGStory_4x8",
    "MatchDugoutEvent_ScoreUpdate_4x8", "MatchDugoutEvent_ShotChart_4x2",
];

// ------------------------------------------------------------------------------------------------- stats
// un tableau trié sur player.goals, .assists ou .averagerating reste vide ici : le total de FM, en « propertyvalue »
const BUTS: &str = "overallgoals.propertyvalue";
const PASSES: &str = "overallassists.propertyvalue";
const NOTE_MOYENNE: &str = "overallaveragerating.propertyvalue";
const APPS: &str = "overallappearances.propertyvalue";
const TOTAUX: [(&str, &str); 4] = [("goals", BUTS), ("assists", PASSES), ("average-rating", NOTE_MOYENNE), ("apps", APPS)];

/// celles de Data équipe ; « age » se trie par date de naissance : simple colonne du grand tableau
fn stats() -> Vec<Stat> {
    const SANS: [&str; 4] = ["age", "context-team-contract-expiry-date", "context-team-wage", "injury-risk-level-icon-text"];
    STATS.iter().filter(|x| !SANS.contains(&x.1)).copied().collect()
}

/// numéro de la liste de FM : 46 et 63 servent partout, sauf la stat des gardiens
fn liste_de(x: &Stat) -> i64 {
    match x {
        (_, "stats-clean-sheets", _) => 20,
        (_, _, ATT | CRE) => 46,
        _ => 63,
    }
}

const TUILES: [&str; 10] = [
    c!("dribbles-made"), c!("key-passes"), c!("clear-cut-chances-created"), c!("tackles-completed"), c!("interceptions"),
    c!("shots"), c!("progressive-passes"), c!("headers-won"), c!("pressures-completed"), "stats-player-of-the-match",
];
const DEFENSE: [&str; 4] = [c!("tackles-completed"), c!("interceptions"), c!("clearances"), c!("headers-won")];
const BUTEURS: [&str; 4] = ["goals", "expected-goals", "expected-goals-overperformance", c!("shots")];
const GEANT: [&str; 21] = [
    "age", "position", "apps", "stats-minutes", "average-rating", "goals", "expected-goals", "expected-goals-overperformance",
    c!("shots"), "assists", "expected-assists", c!("key-passes"), c!("clear-cut-chances-created"), c!("progressive-passes"),
    c!("pass-completion-ratio"), c!("dribbles-made"), c!("tackles-completed"), c!("interceptions"), c!("headers-won"),
    c!("pressures-completed"), c!("sprints-per90"),
];
/// les stats de la tuile de FM (CompetitionSiteTeamStatsTile_Nx8)
const EQUIPES: [i64; 10] = [15, 28, 24, 53, 41, 51, 50, 30, 32, 16];

/// un axe : stat, nom, bas, haut, pas
type AxeDuo = (&'static str, T, f64, f64, f64);
struct Duo {
    titre: T,
    famille: usize,
    y: AxeDuo,
    x: AxeDuo,
    /// photo, bulle : au-dessus de cette valeur de y (minutes pour la note : FM ne compare que des entiers)
    photo: i32,
    bulle: i32,
}
const T_BUTS: T = tx("Buts", "Goals");
const T_PASSES: T = tx("Passes décisives", "Assists");
const T_CLES: T = tx("Passes clés", "Key passes");
const T_TACLES: T = tx("Tacles réussis", "Tackles won");
const Y_BUTS: AxeDuo = ("goals", T_BUTS, 0.0, 60.0, 10.0);
const Y_PASSES: AxeDuo = ("assists", T_PASSES, 0.0, 34.0, 5.0);
const A_CLES: AxeDuo = (c!("key-passes"), T_CLES, 0.0, 220.0, 20.0);
const A_TACLES: AxeDuo = (c!("tackles-completed"), T_TACLES, 0.0, 110.0, 10.0);
/// bouts d'axe larges : toutes compétitions, en Ligue des champions on a vu 55 buts, 204 passes clés, 359 dribbles.
/// Le choix du joueur est gardé par RANG : ajouter à la fin seulement (et un modèle à POINTS)
const DUOS: [Duo; 10] = [
    Duo { titre: tx("Finition : buts et buts attendus", "Finishing: goals and expected goals"), famille: ATT, y: Y_BUTS,
        x: ("expected-goals", tx("Buts attendus (xG)", "Expected goals (xG)"), 0.0, 40.0, 5.0), photo: 14, bulle: 3 },
    Duo { titre: tx("Création : passes clés et passes décisives", "Creation: key passes and assists"), famille: CRE, y: Y_PASSES,
        x: A_CLES, photo: 9, bulle: 3 },
    Duo { titre: tx("Volume de tir : tirs et buts", "Shot volume: shots and goals"), famille: ATT, y: Y_BUTS,
        x: (c!("shots"), tx("Tirs", "Shots"), 0.0, 280.0, 40.0), photo: 14, bulle: 3 },
    Duo { titre: tx("Dribbleurs : dribbles et passes clés", "Dribblers: dribbles and key passes"), famille: ATT, y: A_CLES,
        x: (c!("dribbles-made"), tx("Dribbles réussis", "Dribbles made"), 0.0, 380.0, 50.0), photo: 80, bulle: 30 },
    Duo { titre: tx("Passeurs : passes décisives attendues et réelles", "Passers: expected and actual assists"), famille: CRE,
        y: Y_PASSES, x: ("expected-assists", tx("Passes D. attendues (xA)", "Expected assists (xA)"), 0.0, 24.0, 4.0), photo: 9, bulle: 3 },
    Duo { titre: tx("Construction : passes progressives et passes clés", "Build-up: progressive passes and key passes"), famille: CRE,
        y: A_CLES, x: (c!("progressive-passes"), tx("Passes progressives", "Progressive passes"), 0.0, 400.0, 50.0), photo: 80, bulle: 30 },
    Duo { titre: tx("Récupération : tacles et interceptions", "Ball winning: tackles and interceptions"), famille: DEF,
        y: (c!("interceptions"), tx("Interceptions", "Interceptions"), 0.0, 220.0, 20.0), x: A_TACLES, photo: 110, bulle: 50 },
    Duo { titre: tx("Dans les airs : dégagements et têtes gagnées", "In the air: clearances and headers won"), famille: DEF,
        y: (c!("headers-won"), tx("Têtes gagnées", "Headers won"), 0.0, 220.0, 20.0),
        x: (c!("clearances"), tx("Dégagements", "Clearances"), 0.0, 160.0, 20.0), photo: 90, bulle: 35 },
    Duo { titre: tx("Activité : pressings et tacles", "Work rate: pressures and tackles"), famille: ACT, y: A_TACLES,
        x: (c!("pressures-completed"), tx("Pressings réussis", "Pressures completed"), 0.0, 110.0, 10.0), photo: 55, bulle: 25 },
    Duo { titre: tx("Régularité : minutes et note moyenne", "Consistency: minutes and average rating"), famille: GEN,
        y: ("average-rating", tx("Note", "Rating"), 6.2, 8.0, 0.4),
        x: ("stats-minutes", tx("Minutes", "Minutes"), 0.0, 5600.0, 1000.0), photo: 3500, bulle: 2000 },
];

/// hauteur donnée : la place de base des cartes est 0, elles s'écrasaient
fn fixe(haut: f64) -> Css {
    css! { "flex-grow" => 0, "flex-shrink" => 0, "flex-basis" => haut, "height" => haut }
}

fn cale() -> Css {
    fus(cent(), css! { "justify-content" => "center", "align-items" => "center" })
}

/// (place sur l'axe, texte), sans les deux bouts
fn graduations(a: &AxeDuo, virgule: &str) -> Vec<(f64, String)> {
    let (bas, haut, pas) = (a.2, a.3, a.4);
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
        let v = self.dt_variables(parent, &[("type", format!("Int|{type_}|")), (STAT, format!("Int|{i}|"))])?;
        self.remap(v, &[("playerstatslist", liste, T_LISTE)], pl())
    }

    fn c_stat(&mut self, parent: i64, stat: &str) -> Result<i64> {
        let (i, s) = (self.c_rang(stat), stats());
        self.c_liste(parent, i, "comp.PlayerStats", liste_de(&s[i]))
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
        let css = css! { "left" => 0, "top" => 0, "bottom" => 0, "width" => pct(70.0) };
        self.q_degrade(tu, "comp.SecondaryColor", GAUCHE_A_DROITE, (0.55, 0.0), css)?;
        let css = css! { "flex-direction" => "row", "align-items" => "center", "padding-left" => 24, "padding-right" => 24 };
        let lg = self.boite(tu, fus(pl(), css), &[])?;
        let im = self.copier("CompetitionLogo", "logo de la compétition", lg, vec![], |t, r| t.nom(r) == "CompImage")?;
        vider(&mut self.o.t, im);
        fixer_classes(&mut self.o.t, im, &[]);
        nommer(&mut self.o.t, im, "");
        self.dt_sans_clic(im);
        self.style(im, css! { "width" => 74, "height" => 74, "flex-shrink" => 0, "margin-right" => 24 })?;
        let c = self.colonne(lg, fus(sp(), css! { "justify-content" => "center" }))?;
        self.dt_fixe(tx("Data du championnat", "League data"), c, &GROS_CHIFFRE_LIGNE, css! { "flex-shrink" => 0 })?;
        self.texte_lie("comp.Name", c, &SOUS_TITRE_LIGNE, css! { "flex-shrink" => 0 })?;
        let k = self.colonne(lg, css! { "flex-shrink" => 0, "justify-content" => "center", "margin-left" => 30 })?;
        self.dt_fixe(tx("Équipes", "Teams"), k, &GRIS, css! { "margin-bottom" => 4 })?;
        self.texte_lie("comp.NumberOfTeams", k, &NOM, vec![])?;
        // numéros de FM pour comp.PlayerTopStats
        let premiers = [
            (tx("Meilleur buteur", "Top scorer"), "goals", 2),
            (tx("Meilleur passeur", "Most assists"), "assists", 5),
            (tx("Meilleure note", "Best rating"), "average-rating", 27),
        ];
        for (titre, stat, type_) in premiers {
            let css = css! { "flex-shrink" => 0, "width" => 300, "height" => 64, "margin-left" => 24, "overflow" => "hidden" };
            let k = self.boite(lg, css, &[])?;
            let v = self.c_liste(k, self.c_rang(stat), "comp.PlayerStats", type_)?;
            let css = fus(pl(), css! { "justify-content" => "center" });
            let rm = self.remap(v, &[("binding", "comp.PlayerTopStats.Player", TYPE_PERSONNE)], css)?;
            self.dt_fond_clic(rm)?;
            self.c_muet(titre, rm, &GRIS_LIGNE, css! { "margin-bottom" => 4, "flex-shrink" => 0 })?;
            let si = self.si(rm, "binding", false)?;
            self.style(si, css! { "align-self" => "stretch" })?;
            self.dt_sans_clic(si);
            let r = self.rangee(si, css! { "align-items" => "center" })?;
            self.dt_sans_clic(r);
            self.dt_rond(r, 32, css! { "margin-right" => 8 }, true)?;
            self.p_info(r)?;
            self.dt_nom(r, &SOUS_TITRE_LIGNE)?;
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
        let tu = self.dt_carte(c, None, css! { "margin-bottom" => ECART })?;
        let v = self.c_stat(tu, DEFENSE[0])?;
        let aide = tx("plus c'est bleu, plus c'est haut", "the bluer, the higher");
        self.dt_titre(v, tx("Les murs du championnat", "The league's walls"), FAMILLES[DEF].1, Some(self.dt_vers(STAT)), vec![], Some(aide))?;
        let murs = DEFENSE.map(|s| format!("mur-{s}"));
        let colonnes: Vec<&str> = std::iter::once("nom").chain(murs.iter().map(String::as_str)).collect();
        self.c_tableau(v, "murs", &colonnes, &murs[0], Tab { entete: true, survol: true, ..Tab::default() })?;
        let tu = self.dt_carte(c, None, fixe(TITRE_HAUT + NOTES * LIGNE + 28.0))?;
        self.c_notes(tu)
    }

    /// titre d'une carte ; clic = la stat en détail
    fn c_titre(&mut self, v: i64, titre: T, famille: usize, aide: T) -> Result<i64> {
        self.dt_titre(v, titre, FAMILLES[famille].1, Some(self.dt_vers(STAT)), vec![], Some(aide))
    }

    fn c_buteurs(&mut self, tu: i64) -> Result<()> {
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
            self.c_tableau(b, &format!("podium{}", place + 1), &["podium-goals"], "podium-goals", o)?;
            let n = self.boite(b, css! { "position" => "absolute", "left" => 12, "top" => 8 }, &[])?;
            self.dt_sans_clic(n);
            let x = self.texte_fixe(&(place + 1).to_string(), n, &SOUS_TITRE, vec![])?;
            self.dt_sans_clic(x);
        }
        let cols = BUTEURS.map(|s| format!("c-{s}"));
        let colonnes: Vec<&str> = std::iter::once("nom").chain(cols.iter().map(String::as_str)).collect();
        self.c_tableau(v, "buteurs", &colonnes, "c-goals", Tab { entete: true, survol: true, ..Tab::default() })?;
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
                let gros = format!("gros-{stat}");
                self.c_tableau(haut, &format!("tuile-{stat}"), &["tuile", &gros], &gros, Tab { haut: TUILE.0, ..Tab::default() })?;
                let bas = self.boite(v, fus(css(2.0 * TUILE.1), css! { "padding-left" => 8, "padding-right" => 8 }), &[])?;
                let col = format!("c-{stat}");
                let o = Tab { haut: TUILE.1, css: css! { "margin-top" => -TUILE.1 }, ..Tab::default() };
                self.c_tableau(bas, &format!("suite-{stat}"), &["nom", &col], &col, o)?;
            }
        }
        Ok(())
    }

    fn c_decisifs(&mut self, tu: i64) -> Result<()> {
        let v = self.c_stat(tu, "assists")?;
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
        self.c_tableau(v, "decisifs", &["nom", "decisif", "c-assists"], "c-assists", Tab { survol: true, ..Tab::default() })?;
        Ok(())
    }

    fn c_tueurs(&mut self, tu: i64) -> Result<()> {
        let v = self.c_stat(tu, "expected-goals-overperformance")?;
        let aide = tx("buts marqués - buts attendus", "goals scored - expected goals");
        self.c_titre(v, tx("Tueurs et croqueurs", "Clinical and wasteful finishers"), ATT, aide)?;
        self.c_tableau(v, "tueurs", &["nom", "ecart-haut"], "ecart-haut", Tab { survol: true, ..Tab::default() })?;
        let css = css! {
            "height" => 1, "margin-top" => 8, "margin-bottom" => 8, "flex-shrink" => 0, "align-self" => "stretch",
            "background-color" => [1.0, 1.0, 1.0, 0.15],
        };
        self.boite(v, css, &[])?;
        self.c_tableau(v, "gacheurs", &["nom", "ecart-bas"], "ecart-bas", Tab { survol: true, ..Tab::default() })?;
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
            self.c_tableau(b, &format!("notes{i}"), &["nom", "c-average-rating"], "c-average-rating", o)?;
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
        for (titre, stat, famille) in stats() {
            let b = self.boite(choix, pl(), &[])?;
            let v = self.c_stat(b, stat)?;
            let ouvrir = self.dt_copies(&[("const.One", CHOISIR)]);
            self.dt_titre(v, titre, FAMILLES[famille].1, Some(ouvrir), vec![], None)?;
            let col = format!("v-{stat}");
            self.c_tableau(v, &format!("liste-{stat}"), &["nom", &col], &col, Tab { survol: true, ..Tab::default() })?;
        }
        self.dt_menu_choix(menu, tx("Quelle stat ?", "Which stat?"), &noms_stats(&stats()))
    }

    fn c_carte_nuage(&mut self) -> Result<()> {
        let (choix, menu) = self.c_carte("Nuage")?;
        let virgule = self.dt_virgule();
        for (d, point) in DUOS.iter().zip(POINTS) {
            let b = self.boite(choix, pl(), &[])?;
            let v = self.c_stat(b, d.y.0)?;
            let ouvrir = self.dt_copies(&[("const.One", CHOISIR)]);
            self.dt_titre(v, d.titre, FAMILLES[d.famille].1, Some(ouvrir), vec![], None)?;
            let (x, y) = (graduations(&d.x, &virgule), graduations(&d.y, &virgule));
            self.dt_nuage(v, point.1, &x, &y, (d.x.1, d.y.1), None, ("playerstatslist.Players", "ligne"))?;
        }
        let noms: Vec<(T, usize)> = DUOS.iter().map(|d| (d.titre, d.famille)).collect();
        self.dt_menu_choix(menu, tx("Quel nuage ?", "Which scatter plot?"), &noms)
    }

    // ---------- onglet 3
    /// la page Stats de FM (sa liste filtrée, son filtre), avec nos colonnes ; « Classer par » choisit la stat
    fn c_tous(&mut self, parent: i64) -> Result<()> {
        let rm = self.remap(parent, &[("filter", "comp.PlayerStatsFilter", T_FILTRE), ("gender", "comp.Gender", 0)], pl())?;
        self.dt_detail(rm, &stats(), Self::c_une_stat)
    }

    fn c_une_stat(&mut self, parent: i64, i: usize, tete: i64) -> Result<()> {
        let x = stats()[i];
        let aide = tx("Tous les joueurs du championnat. Clic sur un titre : trier.", "Every player in the league. Click a header to sort.");
        self.c_muet(aide, tete, &GRIS_LIGNE, css! { "margin-left" => 16, "flex-grow" => 1, "min-width" => 0 })?;
        self.copier("CompetitionPlayerStatsBlock", "filtre des stats", tete, css! { "flex-shrink" => 0 }, |t, r| {
            typ(t, r) == "SIFloatingPopupWidget"
        })?;
        let v = self.c_liste(parent, i, "comp.PlayerStatsFiltered", liste_de(&x))?;
        let cols: Vec<String> = uniques(std::iter::once(x.1).chain(GEANT)).iter().map(|s| format!("p-{s}")).collect();
        let cols: Vec<&str> = std::iter::once("nom").chain(cols.iter().map(String::as_str)).collect();
        let o = Tab { haut: LIGNE_GEANTE, entete: true, barre: 0, ..Tab::default() };
        let r = self.c_tableau(v, &format!("tous-{}", x.1), &cols, &format!("p-{}", x.1), o)?;
        for (k, n) in [("AllowColumnReordering", 1), ("AllowColumnResizing", 1), ("HorizontalScrollerVisibility", 0)] {
            mettre(&mut self.o.t, r, k, Value::Int(n));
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
        let mut variables: Vec<(&str, String)> = [ONGLET, DETAIL, STAT].iter().map(|v| (*v, "Int|0|".to_string())).collect();
        variables.extend([("stage", "Int|-1|".to_string()), ("nextseason", "Bool|0|".to_string())]);
        variables.extend(entiers.iter().enumerate().map(|(i, e)| (e.as_str(), format!("Int|{i}|"))));
        let v = self.dt_variables(page, &variables)?;
        self.dt_tailles(v, |s, cadre| {
            s.c_bandeau(cadre)?;
            s.dt_onglets(cadre, &[
                tx("Vue d'ensemble", "Overview"), tx("Classements", "Rankings"), tx("Tous les joueurs", "All players"),
                tx("Nuages", "Scatter plots"), tx("Équipes", "Teams"),
            ])?;
            let sw = s.dt_aiguille(cadre, ONGLET, "")?;
            for onglet in [Self::c_ensemble, Self::c_classements, Self::c_tous, Self::c_nuages, Self::c_equipes] {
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
        let e = self.dt_racine(nom, &[("binding", 0, true), (STAT, 0, true)])?;
        self.style(e, cale())?;
        self.cellule(e, modele.0, modele.1, &[("binding", "binding", 0)], vec![])?;
        let ev = self.dt_vers(STAT);
        self.dt_bouton(e, "Valeur", ev)
    }

    fn c_podium(&mut self) -> Result<()> {
        let e = self.dt_racine("Podium", &[("binding", TYPE_PERSONNE, false), ("team", EQUIPE, true)])?;
        self.style(e, cale())?;
        self.dt_postes(e, css! { "opacity" => HERO_COULEUR }, 0, true)?;
        self.dt_fond_clic(e)?;
        self.dt_rond(e, 92, css! { "margin-top" => 6 }, true)?;
        let x = self.texte_lie(&format!("binding.{BUTS}"), e, &GROS_CHIFFRE, css! { "flex-shrink" => 0 })?;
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
        let e = self.dt_racine("Decisif", &[("binding", TYPE_PERSONNE, false)])?;
        self.style(e, fus(cent(), css! { "justify-content" => "center" }))?;
        self.dt_fond_clic(e)?;
        let z = self.c_bande(e, large)?;
        let (buts, passes) = (format!("binding.{BUTS}"), format!("binding.{PASSES}"));
        let a = self.dt_carre(z, (&buts, 0.0, bout), large, "left")?;
        self.c_barre(a, vec![], Some((&buts, ATT)))?;
        let suite = self.boite(a, fus(coin(), css! { "left" => pct(100.0) }), &[])?;
        self.dt_sans_clic(suite);
        let b = self.dt_carre(suite, (&passes, 0.0, bout), large, "left")?;
        self.c_barre(b, vec![], Some((&passes, CRE)))
    }

    /// buts - xG : barre verte à droite de l'axe, rouge à gauche
    fn c_ecart(&mut self) -> Result<()> {
        const CHEMIN: &str = "binding.expectedgoalsoverperformance.propertyvalue";
        let (bout, large) = ECART_XG;
        let e = self.dt_racine("Ecart", &[("binding", TYPE_PERSONNE, false)])?;
        self.style(e, fus(cent(), css! { "flex-direction" => "row", "align-items" => "center" }))?;
        self.dt_fond_clic(e)?;
        let gauche = self.c_bande(e, large)?;
        let c = self.dt_carre(gauche, (CHEMIN, 0.0, -bout), large, "right")?;
        self.c_barre(c, css! { "background-color" => BARRE_ROUGE }, None)?;
        let css = css! { "width" => 1, "height" => BARRE + 6, "background-color" => [1.0, 1.0, 1.0, 0.35], "flex-shrink" => 0 };
        let axe = self.boite(e, css, &[])?;
        self.dt_sans_clic(axe);
        let droite = self.c_bande(e, large)?;
        let c = self.dt_carre(droite, (CHEMIN, 0.0, bout), large, "left")?;
        self.c_barre(c, css! { "background-color" => BARRE_VERTE }, None)?;
        let (m, g) = CELLULE_TEXTE;
        let v = self.cellule(e, m, g, &[("binding", CHEMIN, 0)], css! { "width" => 60, "margin-left" => 8 })?;
        self.dt_sans_clic(v);
        Ok(())
    }

    fn c_mur(&mut self) -> Result<()> {
        let e = self.dt_racine("Mur", &[("binding", 0, true), (STAT, 0, true)])?;
        self.style(e, cale())?;
        for palier in MURS {
            let v = self.si_entier(e, "binding", OP_SUP, palier)?;
            let v = etendu(&mut self.o, v)?;
            let css = css! { "opacity" => 0.14, "border-radius" => 0, "left" => 1, "right" => 1, "top" => 1, "bottom" => 1 };
            calque(&mut self.o, self.src, v, "", css, &[FAMILLES[DEF].1])?;
        }
        self.cellule(e, CELLULE_TEXTE.0, CELLULE_TEXTE.1, &[("binding", "binding", 0)], vec![])?;
        let ev = self.dt_vers(STAT);
        self.dt_bouton(e, "Mur", ev)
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

    /// un joueur : photo si la stat verticale dépasse `photo`, sinon un point ; bulle au survol au-dessus de `bulle`
    fn c_point(&mut self, i: usize, chemins: &HashMap<String, String>) -> Result<()> {
        let d = &DUOS[i];
        let de = |s: &str| chemins.get(s).map(String::as_str).ok_or_else(|| absent(format!("colonne {s}")));
        let seuil = de(if d.y.0 == "average-rating" { "stats-minutes" } else { d.y.0 })?;
        let (x, y) = ((de(d.x.0)?, d.x.2, d.x.3), (de(d.y.0)?, d.y.2, d.y.3));
        let e = self.dt_racine(&format!("Point{i}"), &[("ligne", T_LIGNE, false)])?;
        self.style(e, coin())?;
        let rm = self.remap(e, &[("binding", "ligne.player", TYPE_PERSONNE)], coin())?;
        for (case, taille) in self.dt_par_taille(rm, coin())? {
            let c = self.dt_place(case, taille, x, y)?;
            let v = self.c_si(c, seuil, OP_SUP, d.photo)?;
            let bulle = self.dt_survol(v, PHOTO_NUAGE, true)?;
            self.dt_mini_fiche(bulle)?;
            let reste = self.c_si(c, seuil, OP_INF_EGAL, d.photo)?;
            let v = self.c_si(reste, seuil, OP_SUP, d.bulle)?;
            let bulle = self.dt_survol(v, POINT, false)?;
            self.dt_mini_fiche(bulle)?;
            let v = self.c_si(reste, seuil, OP_INF_EGAL, d.bulle)?;
            let css = css! { "position" => "absolute", "left" => -POINT / 2, "top" => -POINT / 2, "width" => POINT, "height" => POINT };
            let p = self.boite(v, css, &[])?;
            self.dt_postes(p, css! { "opacity" => TRAIT_COULEUR }, POINT / 2, true)?;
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

/// la donnée de chaque stat, sur le joueur
fn chemins_stats(fabriques: &Atelier) -> Result<HashMap<String, String>> {
    let de = colonnes_de(&objet(fabriques, "PlayerTableFactory")?.1);
    let total = |s: &str| TOTAUX.iter().find(|t| t.0 == s).map(|t| format!("binding.{}", t.1));
    stats()
        .iter()
        .map(|x| {
            let lu = total(x.1).map_or_else(|| donnee(de.get(x.1).ok_or_else(|| absent(format!("colonne {}", x.1)))?), Ok)?;
            Ok((x.1.to_string(), lu))
        })
        .collect()
}

/// les chemins d'une colonne de l'effectif, lus sur le joueur de la ligne
fn du_joueur(v: &mut Value) {
    match v {
        Value::Map(m) => {
            for (k, x) in m {
                match x.as_str() {
                    Some(c) if k == "m_path" && (c == "binding" || c.starts_with("binding.")) => {
                        *x = Value::from(format!("binding.player{}", &c[7..]));
                    }
                    _ => du_joueur(x),
                }
            }
        }
        Value::List(l) => l.iter_mut().for_each(du_joueur),
        _ => {}
    }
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
    let mut effectif = colonnes_de(&objet(a, "PlayerTableFactory")?.1);
    let fm = colonnes_de(&avant);
    let mut tt = avant.clone();
    let lignes = liste_mut(&mut tt, &["m_rowData"])?;
    lignes.retain(|r| !txt(r, "m_id").starts_with(COL));
    if !retirer {
        effectif.values_mut().for_each(du_joueur);
        let mut lire = |s: &str, tri: Option<&str>, total: Option<&str>| -> Result<()> {
            let r = effectif.get_mut(s).ok_or_else(|| absent(format!("colonne {s}")))?;
            let ici = |c: &str| Value::from(format!("binding.player.{c}"));
            if let Some(c) = tri {
                poser(r, &["m_sortBinding", "m_path"], ici(c));
            }
            if let (Some(c), Some(l)) = (total, liste_mut(r, &["m_valueBindings"])?.first_mut()) {
                poser(l, &["to", "m_path"], ici(c));
            }
            Ok(())
        };
        for (s, chemin) in TOTAUX {
            lire(s, Some(chemin), Some(chemin))?; // le titre reste celui de la colonne
        }
        lire("age", Some("age"), None)?; // le tri de la page Stats de FM
        let joueur = mapping("binding", "binding.player", TYPE_PERSONNE);
        let equipe = mapping("team", "binding.team", EQUIPE);
        let du = |s: &str| effectif.get(s).ok_or_else(|| absent(format!("colonne {s}")));
        let nom = fm.get("player").ok_or_else(|| absent("colonne player"))?;
        lignes.push(colonne(nom, "nom", NOM_LARGE, Some((JOUEUR, vec![joueur.clone(), equipe.clone()])), true));
        let stats = stats();
        for s in uniques(stats.iter().map(|x| x.1).chain(GEANT)) {
            let m = du(s)?;
            let large = if s == "position" || s == c!("distance-covered") { 110.0 } else { STAT_LARGE };
            lignes.push(colonne(m, &format!("p-{s}"), large, None, s == "position"));
            let Some(i) = stats.iter().position(|x| x.1 == s) else { continue };
            let valeur = mapping("binding", &donnee(m)?, 0);
            let clic = mapping(STAT, &format!("{ENTIER}{i}"), 0);
            let deux = || vec![valeur.clone(), clic.clone()];
            lignes.push(colonne(m, &format!("v-{s}"), large, Some((C_VALEUR, deux())), false));
            if BUTEURS.contains(&s) || TUILES.contains(&s) || s == "assists" || s == "average-rating" {
                let c = if s == "average-rating" { C_NOTE } else { C_TEXTE };
                lignes.push(colonne(m, &format!("c-{s}"), 64.0, Some((c, deux())), false));
            }
            if DEFENSE.contains(&s) {
                lignes.push(colonne(m, &format!("mur-{s}"), 74.0, Some((C_MUR, deux())), false));
            }
            if s == "goals" {
                lignes.push(colonne(m, "podium-goals", 180.0, Some((C_PODIUM, vec![joueur.clone(), equipe.clone()])), false));
            }
            if TUILES.contains(&s) {
                lignes.push(colonne(m, &format!("gros-{s}"), 58.0, Some((C_GROS, vec![valeur.clone()])), false));
            }
        }
        lignes.push(colonne(nom, "tuile", 116.0, Some((C_TUILE, vec![joueur.clone()])), true));
        lignes.push(colonne(du("assists")?, "decisif", DECISIF.1 + 10.0, Some((C_DECISIF, vec![joueur.clone()])), false));
        for (nom, croissant) in [("ecart-haut", false), ("ecart-bas", true)] {
            let large = 2.0 * ECART_XG.1 + 72.0;
            let m = du("expected-goals-overperformance")?;
            lignes.push(colonne(m, nom, large, Some((C_ECART, vec![joueur.clone()])), croissant));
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
    std::iter::once(CARTE).chain(CELLULES.iter().chain(&POINTS).map(|m| m.0)).collect()
}

fn marque(t: &Modele) -> bool {
    a_prefixe(t, PREFIXE)
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let src = c.sources()?;
    let fabriques = c.autres.first().and_then(Option::as_ref).ok_or_else(|| absent("colonnes d'origine"))?;
    let chemins = chemins_stats(fabriques)?;
    let mut e = page(c, &src, CARTE, PREFIXE, |p| p.c_construire())?;
    e.extend(page(c, &src, JOUEUR.0, PREFIXE, |p| p.c_joueur())?);
    e.extend(page(c, &src, C_LISTE.0, PREFIXE, |p| p.c_carte_liste())?);
    e.extend(page(c, &src, C_VALEUR.0, PREFIXE, |p| p.dt_valeur(&stats()))?);
    e.extend(page(c, &src, C_TEXTE.0, PREFIXE, |p| p.c_valeur("Texte", CELLULE_TEXTE))?);
    e.extend(page(c, &src, C_NOTE.0, PREFIXE, |p| p.c_valeur("Note", CELLULE_NOTE))?);
    e.extend(page(c, &src, C_PODIUM.0, PREFIXE, |p| p.c_podium())?);
    e.extend(page(c, &src, C_TUILE.0, PREFIXE, |p| p.c_tuile())?);
    e.extend(page(c, &src, C_GROS.0, PREFIXE, |p| p.c_gros())?);
    e.extend(page(c, &src, C_DECISIF.0, PREFIXE, |p| p.c_decisif())?);
    e.extend(page(c, &src, C_ECART.0, PREFIXE, |p| p.c_ecart())?);
    e.extend(page(c, &src, C_MUR.0, PREFIXE, |p| p.c_mur())?);
    e.extend(page(c, &src, C_EQUIPE.0, PREFIXE, |p| p.c_valeur_equipe())?);
    e.extend(page(c, &src, C_NUAGE.0, PREFIXE, |p| p.c_carte_nuage())?);
    for (i, m) in POINTS.iter().enumerate() {
        e.extend(page(c, &src, m.0, PREFIXE, |p| p.c_point(i, &chemins))?);
    }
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
