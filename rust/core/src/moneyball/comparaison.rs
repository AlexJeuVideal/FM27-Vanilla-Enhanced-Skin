//! Comparaison de deux joueurs refaite (essai Python essai_comparaison v3) :
//!   [ photo, nom + « Changer », club, âge, poste, valeur…  |  VS  |  la même chose en miroir      ]
//!   [ onglets de FM                                             « Comparé au poste » : 11 boutons ]
//!   [ attributs (duel)      | pizza superposée       | statistiques de la saison (duel)           ]
//!   [ rapport du 1er joueur | niveau selon le staff  | rapport du 2e          (grande fenêtre)    ]
//! Attributs : 16 par poste (`PAR_POSTE`), la liste suit les mêmes boutons que la pizza (départ : poste du joueur de gauche).
//! Gagnant d'une ligne = pastille pleine PAR-DESSUS la valeur grise : sans donnée ou à égalité, rien ne disparaît.
//! Pizza : la part de chaque joueur, puis la plus petite des deux redessinée devant ;
//! les deux au-delà du maximum du poste = parts pleines toutes les deux : le meilleur passe devant (`VAR_MAX`).
//! Mode Moneyball posé : des stats /90 à la place des attributs (mode mis ou coupé = à refaire, SUIVANTS).
//! Un seul modèle réécrit ; les autres onglets (dont ceux du mode Moneyball) sont inclus tels quels.

use super::*;
use crate::ecrans::histoire::souple;
use crate::ecrans::match_commun::pleine;
use crate::ecrans::portail::{self, DROITE_A_GAUCHE, GAUCHE_A_DROITE};
use crate::ecrans::prets::RAPPORT;
use crate::ecrans::CLASSE_FOND;
use crate::ecrans::{
    absent, bouton_plein, calque, classe, contient as contient_octets, css, fixer_classes, fus, garder_classes, mapping, poser, poser_classes,
    regles_effets, va, visible_identique, Contexte, Css, Ecran, Pose, INFO_JOUEUR, P, STYLE_TITRE, TUILE_LISERE, VOILE_SURVOL, ZOOM,
};
use crate::hierarchie::{pct, plein, regle_vide, sans_clic, vider, MODE_AFFICHAGE, OP_EGAL, TYPE_PERSONNE};
use crate::uiargs::make_comparison_binding;

const VERSION_C: i64 = 7;
const ECART: f64 = 12.0;
const MARGE: f64 = 14.0;
/// % de la largeur
const COLONNES: [f64; 3] = [31.0, 38.0, 31.0];
/// px : l'en-tête cède sa hauteur le premier (1080p)
const ENTETE: f64 = 210.0;
const ENTETE_MIN: f64 = 170.0;
const CONTENU_MIN: f64 = 560.0;
/// px, rapports et étoiles (grande fenêtre seulement)
const BAS: f64 = 165.0;
const PHOTO: f64 = 156.0;
const CERCLE: f64 = 5.0;

struct Cote {
    nom: &'static str,
    vif: [f64; 3],
    part: [f64; 3],
    terne: [f64; 3],
}
const COTES: [Cote; 2] = [
    Cote { nom: "selectedleftplayer", vif: [0.949, 0.812, 0.114], part: [0.91, 0.80, 0.15], terne: [0.50, 0.48, 0.33] },
    Cote { nom: "selectedrightplayer", vif: [0.29, 0.639, 0.941], part: [0.32, 0.645, 0.91], terne: [0.31, 0.405, 0.505] },
];
/// texte sur une pastille pleine
const SOMBRE: [f64; 4] = [0.07, 0.08, 0.10, 1.0];
/// valeur du perdant
const GRISE: [f64; 4] = [0.74, 0.77, 0.81, 1.0];
const VERT: [f64; 4] = [0.27, 0.77, 0.42, 1.0];
const ROUGE: [f64; 4] = [0.91, 0.38, 0.36, 1.0];
const PISTE: [f64; 4] = [1.0, 1.0, 1.0, 0.07];
/// couleur du joueur : opacité au bord, % de l'en-tête
const FONDU: f64 = 0.26;
const PART_FONDU: f64 = 46.0;
/// px, une ligne de duel
const CASE: f64 = 58.0;
const BARRE: f64 = 8.0;
const LIBELLE: f64 = 132.0;
const LIGNE_MAX: f64 = 46.0;
/// pizza : diamètre, rayons des libellés, taille d'un libellé
const GEO: (f64, f64, f64, f64, f64) = (340.0, 238.0, 196.0, 116.0, 42.0);
/// (fenêtre 1080p, grande fenêtre) en Grand, Moyen, Petit
const ECHELLES: [[f64; 2]; 3] = [[0.96, 1.3], [1.0, 1.36], [1.1, 1.5]];
const REPERES: [f64; 3] = [0.5, 0.75, 1.0];
/// FM ne lisse ni le bord découpé d'une part ni ses côtés : anneau fin de la même couleur sur le bord (lui est lissé),
/// et séparations de la pizza moderne sur les côtés
const BORD: f64 = 3.0;
/// rond de la couleur de la tuile : les pointes des parts se chevauchent au centre
const CENTRE: f64 = 12.0;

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
/// mode Moneyball : à la place des attributs, 16 stats absentes de la colonne de droite (clés de STATS)
const SANS_ATTRIBUTS: [&str; 16] =
    ["tc", "tcp", "xa", "occ", "prog", "pas", "cenp", "perte", "rec", "tac", "int", "tet", "tetp", "press", "degag", "spr"];

const PAGE: &str = "OnThePitchComparisonMainBlock";
const ENTETE_FM: &str = "OnThePitchPlayerComparisonHeader";
const RAPPORT_FM: &str = "OnThePitchComparisonReportTab";
/// maximum d'une part (variable du poste + rang de la part), pour le comparer à la donnée de FM
const VAR_MAX: &str = "uipickercomparaisonmax";
const PREFIXE_C: &str = "UIPickerComparaison";
const GRANDE_FENETRE: &str = "app.GridBreakpointIsLarge";
/// SIVisible « nombre à virgule OP nombre à virgule » de FM
const DECIMAUX: (&str, &str) = ("SpiderChartComparisonLabel_12px", "fb97f438fc270b343a790c149a799fb2");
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

fn classe_c(quoi: &str, j: usize) -> String {
    format!("uipicker-comparaison-{quoi}-{}", ["g", "d"][j])
}

fn opaque(c: [f64; 3]) -> [f64; 4] {
    [c[0], c[1], c[2], 1.0]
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

/// carré de côté d, centré dans son parent
fn carre(d: f64) -> Css {
    css! {
        "position" => "absolute", "left" => pct(50.0), "top" => pct(50.0), "margin-left" => -d / 2.0, "margin-top" => -d / 2.0,
        "width" => d, "height" => d,
    }
}

fn centre() -> Css {
    fus(plein(), css! { "align-items" => "center", "justify-content" => "center" })
}

struct Outils {
    mb: Sources,
    decimaux: (Modele, i64),
    moneyball: bool,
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
    fn o_aiguillage(&mut self, parent: i64, chemin: &str) -> Result<i64> {
        let sw = self.aiguillage(None, parent, "")?;
        if let Some(sd) = self.o.t.sd_mut(sw) {
            poser(sd, &["Binding", "m_direct", "Path", "m_path"], Value::from(chemin));
        }
        fixer_classes(&mut self.o.t, sw, &["flex-grow-class"]);
        Ok(sw)
    }

    /// couleurs des barres (SIProgressBar) et des parts (jauge ronde : variables de FM)
    fn o_regles(&mut self) -> Result<()> {
        for (j, x) in COTES.iter().enumerate() {
            for (quoi, couleur) in [("vif", x.vif), ("terne", x.terne)] {
                let mut props = vec![(458752, vec![(4, rgba(couleur, 1.0))])];
                props.extend([131079, 131076, 131077, 131078].map(|id| (id, vec![(3, px(0.0))])));
                let c = format!(".{}", classe_c(quoi, j));
                portail::regle(&mut self.o, &[(&c, false), (".progress-bar-value", false)], props, None, 0)?;
            }
            for (quoi, largeur) in [("part", GEO.0 / 2.0), ("bord", BORD)] {
                let perso = |n: &str, ty: i64, v: Value| (-1, n.to_string(), vec![(ty, v)]);
                let rien = || rgba([0.0; 3], 0.0);
                let props = vec![
                    perso("--track-width", 2, fl(largeur)),
                    perso("--track-colour", 4, rien()),
                    perso("--current-colour", 4, rgba(x.part, 1.0)),
                    perso("--line-width", 2, fl(0.0)),
                    perso("--line-colour", 4, rien()),
                ];
                regle_classe(&mut self.o.f, &classe_c(quoi, j), props)?;
            }
        }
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
    fn o_barre(&mut self, parent: i64, genre: Genre, chemin: &str, maximum: f64, j: usize, vive: bool) -> Result<()> {
        let couleur = opaque(if vive { COTES[j].vif } else { COTES[j].terne });
        let b = if genre == Entier {
            let (bord, sens) = if j == 0 { ("right", "flex-end") } else { ("left", "flex-start") };
            let css = css! {
                "position" => "absolute", "top" => 0, "bottom" => 0, "flex-direction" => "row", "width" => pct(10000.0 / maximum),
                "justify-content" => sens,
            };
            let boite = self.boite(parent, fus(css, vec![(bord, Value::from(0))]), &[])?;
            let b = self.copier("FeedbackMatchBlock", "largeur en %", boite, vec![], |t, r| {
                crate::hierarchie::typ(t, r) == "SIStyleSetter" && fn_de(t, r, "BindFunction") == FN_LARGEUR
            })?;
            vider(&mut self.o.t, b);
            fixer_classes(&mut self.o.t, b, &[]);
            let css = css! {
                "width" => 0, "height" => BARRE, "flex-shrink" => 0, "border-radius" => BARRE / 2.0, "background-color" => couleur,
            };
            self.style(b, css)?;
            b
        } else {
            let b = self.copier("MatchPreviewTileMatchPrediction", "barre", parent, vec![], |t, r| {
                crate::hierarchie::typ(t, r) == "SIProgressBar"
            })?;
            fixer_classes(&mut self.o.t, b, &[&classe_c(if vive { "vif" } else { "terne" }, j)]);
            let css = css! { "width" => pct(100.0), "height" => BARRE, "background-color" => [0.0, 0.0, 0.0, 0.0] };
            self.style(b, fus(plein(), css))?;
            if j == 0 {
                self.echelle(b, -1.0, 1.0)?; // retournée
            }
            b
        };
        sd_set(&mut self.o.t, b, "name", Value::from(""));
        let mut args = args_de(&self.o.t, b, "BindFunction")?;
        let mut bornes = [0.0, maximum].into_iter();
        for a in args.iter_mut() {
            if a.0 == T_CHEMIN {
                a.1 = chemin_arg(chemin);
            } else if a.0 == T_SINGLE {
                let v = bornes.next().ok_or_else(|| absent("barre : bornes"))?;
                a.1 = (v as f32).to_le_bytes().to_vec();
            }
        }
        poser_args(&mut self.o.t, b, "BindFunction", &args);
        sans_clic(&mut self.o.t, b);
        Ok(())
    }

    /// [valeur] [barre] libellé [barre] [valeur] ; chemins : la donnée comparée de chaque joueur, textes : celle affichée
    fn o_duel(&mut self, k: &Outils, parent: i64, l: (Genre, &str, f64, bool), chemins: [&str; 2], textes: [&str; 2]) -> Result<()> {
        let (genre, libelle, maximum, moins) = l;
        let entier = genre == Entier;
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
            self.o_valeur(k, case, genre, textes[j], &FORT, milieu(GRISE))?;
            let v = self.o_compare(k, case, gagne(j, moins), chemins, entier, plein())?;
            let css = css! { "border-radius" => 3, "background-color" => opaque(COTES[j].vif) };
            let pastille = self.boite(v, fus(centre(), css), &[])?;
            self.o_valeur(k, pastille, genre, textes[j], &FORT, milieu(SOMBRE))?;
            let css = css! {
                "height" => BARRE, "border-radius" => BARRE / 2.0, "background-color" => PISTE, "overflow" => "hidden",
                "margin-left" => 10, "margin-right" => 10, "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0,
            };
            let piste = self.boite(lg, css, &[])?;
            self.o_barre(piste, genre, chemins[j], maximum, j, false)?;
            let v = self.o_compare(k, piste, gagne(j, moins), chemins, entier, plein())?;
            self.o_barre(v, genre, chemins[j], maximum, j, true)?;
            *cote = (case, piste);
        }
        let css = css! { "width" => LIBELLE, "flex-shrink" => 0, "text-align" => "middle-center" };
        self.texte_fixe(libelle, lg, &BLANC_LIGNE, css)?;
        let (case, piste) = cotes[1];
        self.o.t.deplacer(piste, lg, None)?;
        self.o.t.deplacer(case, lg, None)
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

    /// titre, puis le nom de chaque joueur dans sa couleur
    fn o_tete(&mut self, tu: i64, titre: &str) -> Result<()> {
        self.texte_fixe(titre, tu, &STYLE_TITRE, css! { "flex-shrink" => 0, "margin-bottom" => 6 })?;
        let lg = self.rangee(tu, css! { "justify-content" => "space-between", "margin-bottom" => 6 })?;
        for (j, x) in COTES.iter().enumerate() {
            let css = css! { "flex-direction" => "row", "align-items" => "center", "flex-shrink" => 1, "min-width" => 0 };
            let cote = self.boite(lg, css, &[])?;
            self.o_nom(cote, j, &FORT_LIGNE, css! { "color" => opaque(x.vif), "flex-shrink" => 1, "min-width" => 0 })?;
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
    fn o_cote(&mut self, parent: i64, j: usize) -> Result<()> {
        let x = &COTES[j];
        let (sens, bout) = [("row", "flex-start"), ("row-reverse", "flex-end")][j];
        let equipe = format!("{}.team", x.nom);
        let maps = [("person", x.nom, TYPE_PERSONNE), ("player", x.nom, TYPE_PERSONNE), ("binding", x.nom, TYPE_PERSONNE), ("team", &equipe, EQUIPE)];
        let rm = self.remap(parent, &maps, fus(souple(), css! { "flex-direction" => sens, "align-items" => "center" }))?;
        let css = css! {
            "width" => PHOTO, "height" => PHOTO, "flex-shrink" => 0, "border-width" => CERCLE, "border-color" => opaque(x.vif),
            "background-color" => SOMBRE, "border-radius" => PHOTO / 2.0, "overflow" => "hidden", "align-items" => "center",
            "justify-content" => "center",
        };
        let cadre = self.boite(rm, css, &[&classe("carte")])?;
        self.q_photo(cadre, PHOTO - 2.0 * CERCLE)?;
        calque(&mut self.o, self.src, cadre, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
        let bouton = ["LeftPlayerPortraitButton", "RightPlayerPortraitButton"][j];
        let (s, b) = self.trouver(ENTETE_FM, "bouton de la photo", |t, r| t.nom(r) == bouton)?;
        let ev = s.t.sd(b).and_then(|d| d.get("Events")).cloned().ok_or_else(|| absent("bouton de la photo"))?;
        bouton_plein(&mut self.o, self.src, cadre, &format!("{PREFIXE_C}Fiche{}", ["G", "D"][j]), ev)?;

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
        for (libelle, chemin) in [
            (self.tx("Valeur", "Value"), "person.TransferValueRange.TransferValueRangeString"),
            (self.tx("Salaire", "Wage"), "person.FullContract.Wage.DisplayValue"),
            (self.tx("Contrat", "Contract"), "person.FullContract.EndDateDescription"),
            (self.tx("Pied", "Foot"), "person.Footedness.PreferredFootShortString"),
        ] {
            let c = self.colonne(lg, css! { "align-items" => bout, "flex-shrink" => 1, "min-width" => 0 })?;
            self.texte_fixe(&libelle, c, &GRIS, vec![])?;
            let classes = ["body-md-strong", "global-text-primary", "content-no-wrap", "content-ellipsis"];
            self.texte_lie(chemin, c, &classes, css! { "margin-top" => 2 })?;
        }
        Ok(())
    }

    fn o_entete(&mut self, page: i64) -> Result<()> {
        let css = css! {
            "height" => ENTETE, "min-height" => ENTETE_MIN, "flex-shrink" => 1, "padding" => 0, "margin-bottom" => ECART, "overflow" => "hidden",
        };
        let tu = self.tuile(page, css)?;
        for (j, sens) in [GAUCHE_A_DROITE, DROITE_A_GAUCHE].into_iter().enumerate() {
            let css = css! { "top" => 0, "bottom" => 0, "width" => pct(PART_FONDU) };
            let bord = vec![(["left", "right"][j], Value::from(0))];
            self.q_degrade(tu, &format!("uipickercouleur{j}"), sens, (FONDU, 0.0), fus(css, bord))?;
        }
        let css = css! { "flex-direction" => "row", "align-items" => "center", "padding-left" => 28, "padding-right" => 28 };
        let corps = self.boite(tu, fus(pleine(), css), &[])?;
        self.o_cote(corps, 0)?;
        let css = css! {
            "font-size" => 50, "color" => [1.0, 1.0, 1.0, 0.65], "flex-shrink" => 0, "margin-left" => 20, "margin-right" => 20,
        };
        self.texte_fixe("VS", corps, &["heading-xxl"], css)?;
        let droite = self.boite(corps, colonne(), &[])?;
        let css = css! { "flex-direction" => "row", "align-items" => "center" };
        let v = self.hi_si(droite, COTES[1].nom, false, fus(souple(), css))?;
        self.o_cote(v, 1)?;
        let css = css! { "align-items" => "flex-end", "justify-content" => "center" };
        let v = self.hi_si(droite, COTES[1].nom, true, fus(souple(), css))?;
        self.o_changer(v, 1, None, |t, r| {
            let haut = |n: usize| (0..n).try_fold(r, |x, _| t.parent_de(x)).map(|x| t.nom(x)).unwrap_or_default();
            t.template_alias(r).starts_with("dropdown-base") && haut(3) == "right-empty" && haut(5) == "RightPlayerSelected"
        })
    }

    // ---------- la pizza
    /// une part : cercle coupé (rayon = valeur, fonction de FM) > jauge ronde pleine, tournée ; puis son bord
    fn o_part(&mut self, k: &Outils, parent: i64, chemin: &str, maximum: f64, (i, n): (usize, usize), j: usize) -> Result<()> {
        let d = GEO.0;
        let angle = (i as f64 - 0.5) * 360.0 / n as f64; // 1re part centrée en haut
        for bord in [false, true] {
            let b = self.boite(parent, centre(), &[])?;
            let clip = copie(&mut self.o.t, &k.mb.echelle, b, None, false, false)?;
            regler_echelle(&mut self.o.t, clip, chemin, d / maximum)?;
            if bord {
                // 1 px de plus que la découpe de chaque côté, pour couvrir ses marches (FM : min + pente x valeur)
                let mut args = args_de(&self.o.t, clip, "BindFunction")?;
                for (a, v) in args.iter_mut().filter(|a| a.0 == T_SINGLE).zip([2.0, 2.0 + d / maximum]) {
                    a.1 = (v as f32).to_le_bytes().to_vec();
                }
                poser_args(&mut self.o.t, clip, "BindFunction", &args);
            }
            let css = css! { "width" => 0, "height" => 0, "min-width" => 0, "min-height" => 0, "flex-shrink" => 0 };
            // au-delà du maximum, le bord reste sur celui du disque
            let plus = if bord { css! { "max-width" => d, "max-height" => d } } else { fus(css! { "overflow" => "hidden" }, rond(9999.0)) };
            self.style(clip, fus(css, plus))?;
            let g = jauge_pleine(&mut self.o.t, &k.mb.jauge, clip)?;
            poser_classes(&mut self.o.t, g, &[&classe_c(if bord { "bord" } else { "part" }, j)]);
            let css = if bord {
                css! { "position" => "absolute", "left" => 0, "top" => 0, "width" => pct(100.0), "height" => pct(100.0) }
            } else {
                carre(d)
            };
            regle_ex(&mut self.o.f, &mut self.o.t, g, &css, Some(angle), None)?;
        }
        Ok(())
    }

    /// côtés des parts et centre, de la couleur de la tuile
    fn o_separations(&mut self, pv: i64, n: usize) -> Result<()> {
        stats90::pizza::separations(&mut self.o.t, &mut self.o.f, pv, GEO.0, n, -0.5)?;
        let css = fus(carre(CENTRE), rond(CENTRE / 2.0));
        calque(&mut self.o, self.src, pv, "", css, &[CLASSE_FOND])?;
        Ok(())
    }

    /// la pizza des deux joueurs pour un poste
    fn o_dessin(&mut self, k: &Outils, geo: &Geo, pv: i64, stats: &[(&str, f64)]) -> Result<()> {
        let n = stats.len();
        // parts jointives : les séparations font l'écart
        let arc = (ECHELLE_ARC as f64 / n as f64).round() as i64;
        let vars = vars_de(&mut self.o.t, pv).ok_or_else(|| absent("variables du poste"))?;
        vars.retain(|v| v.get("m_name").and_then(Value::as_str) != Some(VAR_ARC));
        vars.push(var(VAR_ARC, &format!("Int|{arc}|")));
        for b in REPERES {
            let d = geo.d * b;
            let css = css! {
                "position" => "absolute", "left" => (geo.lg - d) / 2.0, "top" => (geo.hg - d) / 2.0, "width" => d, "height" => d,
                "border-width" => 1, "border-color" => [1.0, 1.0, 1.0, 0.12], "border-radius" => d / 2.0,
            };
            self.boite(pv, css, &[])?;
        }
        for (i, (cle, maximum)) in stats.iter().enumerate() {
            let (donnee, libelle, pourcent) = stat(cle);
            // « Arrêts » est un entier, vide au format décimal ; en Moneyball l'essai validé le lit comme les autres
            let entier = STATS_ENTIERES.contains(cle) && !k.moneyball;
            let chemins = COTES.each_ref().map(|x| format!("{}.{donnee}{FIN}", x.nom));
            let [g, d] = [chemins[0].as_str(), chemins[1].as_str()];
            let borne = format!("{VAR_MAX}{i}");
            vars_de(&mut self.o.t, pv).ok_or_else(|| absent("variables du poste"))?.push(var(&borne, &donnee_max(*maximum, entier)));
            for (j, c) in [g, d].into_iter().enumerate() {
                self.o_part(k, pv, c, *maximum, (i, n), j)?;
            }
            for (j, (op, c)) in [(INF_EGAL, g), (SUP, d)].into_iter().enumerate() {
                let v = self.o_compare(k, pv, op, [g, d], entier, centre())?;
                self.o_part(k, v, c, *maximum, (i, n), j)?;
                let plein = self.o_compare(k, v, SUP_EGAL, [c, &borne], entier, centre())?;
                self.o_part(k, plein, [d, g][j], *maximum, (i, n), 1 - j)?;
            }
            let a = (i as f64 * 360.0 / n as f64).to_radians();
            let (x, y) = (geo.lg / 2.0 + geo.rx * a.sin(), geo.hg / 2.0 - geo.ry * a.cos());
            let css = css! {
                "position" => "absolute", "left" => x - geo.ll / 2.0, "top" => y - geo.hl / 2.0, "width" => geo.ll, "height" => geo.hl,
                "align-items" => "center", "justify-content" => "center",
            };
            let b = self.boite(pv, css, &[])?;
            let classes = ["body-sm", "global-text-primary", "content-no-wrap", "content-ellipsis"];
            self.texte_fixe(&traduit(libelle).replace("/90", ""), b, &classes, css! { "max-width" => pct(100.0) })?;
            let lg = self.boite(b, css! { "flex-direction" => "row", "align-items" => "center", "justify-content" => "center" }, &[])?;
            let genre = if pourcent { Pourcent } else if entier { Entier } else { Decimal };
            for (j, c) in [g, d].into_iter().enumerate() {
                let op = gagne(j, ["perte", "enc"].contains(cle));
                let v = self.o_compare(k, lg, op, [g, d], entier, vec![])?;
                self.o_valeur(k, v, genre, c, &FORT, css! { "color" => opaque(COTES[j].vif) })?;
                let v = self.o_compare(k, lg, contraire(op), [g, d], entier, vec![])?;
                self.o_valeur(k, v, genre, c, &GRIS, vec![])?;
                if j == 0 {
                    self.texte_fixe("|", lg, &GRIS, css! { "margin-left" => 4, "margin-right" => 4 })?;
                }
            }
        }
        self.o_separations(pv, n)
    }

    /// mécanique de la pizza du Moneyball (11 postes, départ sur le poste du 1er joueur) avec notre dessin ; rend
    /// (support des variables, rangée des boutons, pizza)
    fn o_postes(&mut self, k: &Outils, parent: i64) -> Result<(i64, i64, i64)> {
        let g = geo(GEO.0, GEO.1, GEO.2, GEO.3, GEO.4);
        let c = Ctx { g, sujet: format!("{}.", COTES[0].nom), src: &k.mb, moderne: false, nue: true };
        pizza_postes(&c, &mut self.o.t, &mut self.o.f, parent, None, 0, 1.0, false, Liste::Non)?;
        let support = *self.o.t.enfants(parent).last().ok_or_else(|| absent("pizza"))?;
        let &[boutons, plot, genres] = self.o.t.enfants(support).as_slice() else { return Err(absent("pizza")) };
        let pizza = *self.o.t.enfants(plot).first().ok_or_else(|| absent("pizza"))?;
        for (pv, (_, stats)) in self.o.t.enfants(pizza).into_iter().zip(POSTES.iter()) {
            self.o_dessin(k, &g, pv, stats)?;
        }
        self.o.t.retirer(genres);
        self.o.t.deplacer(boutons, support, None)?;
        self.o.t.deplacer(pizza, support, None)?;
        self.o.t.retirer(plot);
        let vars = vars_de(&mut self.o.t, support).ok_or_else(|| absent("variables de la pizza"))?;
        for (j, x) in COTES.iter().enumerate() {
            let [r, v, b] = x.vif.map(|v| (255.0 * v).round() as i64);
            vars.push(var(&format!("uipickercouleur{j}"), &format!("String|rgba({r}, {v}, {b}, 255)|")));
        }
        Ok((support, boutons, pizza))
    }

    /// deux grandeurs selon la fenêtre (1080p, plus grand) ; `o_echelles` règle les facteurs, taille par taille
    fn o_poser_pizza(&mut self, tu: i64, pizza: i64) -> Result<()> {
        let lg = self.rangee(tu, css! { "align-items" => "center" })?;
        let b = self.boite(lg, css! { "flex-grow" => 1 }, &[])?;
        let titre = self.tx("Pizza superposée", "Overlaid pizza");
        self.texte_fixe(&titre, b, &STYLE_TITRE, vec![])?;
        for (j, x) in COTES.iter().enumerate() {
            self.o_nom(lg, j, &["body-sm-strong"], css! { "color" => opaque(x.vif), "margin-right" => 10 })?;
        }
        let texte = self.tx("par 90 min, part du maximum du poste", "per 90 mins, share of the position's maximum");
        self.texte_fixe(&texte, lg, &GRIS_LIGNE, css! { "flex-shrink" => 1, "min-width" => 0 })?;
        let sw = self.o_aiguillage(tu, GRANDE_FENETRE)?;
        for i in 0..2 {
            let case = self.boite(sw, fus(souple(), css! { "align-items" => "center", "justify-content" => "center" }), &[])?;
            let cadre = self.boite_en(case, css! { "flex-shrink" => 0 }, &[], &format!("{PREFIXE_C}Pizza{i}"), None)?;
            if i == 0 {
                self.o.t.cloner(pizza, cadre, None)?;
            } else {
                self.o.t.deplacer(pizza, cadre, None)?;
            }
        }
        Ok(())
    }

    fn o_echelles(&mut self, racine: i64, facteurs: [f64; 2]) -> Result<()> {
        let g = geo(GEO.0, GEO.1, GEO.2, GEO.3, GEO.4);
        for (i, z) in facteurs.into_iter().enumerate() {
            let cadre = self.du_nom(Some(racine), &format!("{PREFIXE_C}Pizza{i}"))?;
            self.style(cadre, css! { "width" => g.lg * z, "height" => g.hg * z })?;
            let pizza = *self.o.t.enfants(cadre).first().ok_or_else(|| absent("pizza"))?;
            let css = css! {
                "position" => "absolute", "left" => g.lg * (z - 1.0) / 2.0, "top" => g.hg * (z - 1.0) / 2.0, "width" => g.lg, "height" => g.hg,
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
                let chemin = format!("{}.ClubCoachReport.ScoutedProConsList.{donnee}", COTES[j].nom);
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
                let chemin = format!("{}.ClubCoachReport.{donnee}.StarRange", x.nom);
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

        let (page, boutons, pizza) = self.o_postes(k, cadre)?;
        self.hi_nommer(page, nom);
        regle_vide(&mut self.o.t, page);
        self.style(page, colonne())?;
        self.o_entete(page)?;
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
        let texte = self.tx("Comparé au poste", "Compared to position");
        self.texte_fixe(&texte, lg, &GRIS, css! { "margin-right" => 10 })?;
        self.o.t.deplacer(boutons, lg, None)?;
        regle_vide(&mut self.o.t, boutons);
        self.style(boutons, css! { "flex-direction" => "row", "flex-shrink" => 0 })?;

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
        self.o_ensemble(k, cases[0], pizza)?;
        self.o_tailles(page)
    }

    /// deux colonnes, une seule construite : joueur de champ, gardien
    fn o_selon_poste(&mut self, parent: i64) -> Result<[i64; 2]> {
        let sw = self.o_aiguillage(parent, "selectedleftplayer.IsGoalkeeper")?;
        self.style(sw, colonne())?;
        Ok([self.boite(sw, colonne(), &[])?, self.boite(sw, colonne(), &[])?])
    }

    fn o_trois(&mut self, parent: i64, css: Css) -> Result<[i64; 3]> {
        let lg = self.boite(parent, fus(css, css! { "flex-direction" => "row", "align-self" => "stretch" }), &[])?;
        let mut tuiles = [0; 3];
        for (i, tu) in tuiles.iter_mut().enumerate() {
            let css = css! {
                "margin-bottom" => 0, "padding" => MARGE, "overflow" => "hidden", "flex-grow" => COLONNES[i],
                "margin-left" => if i > 0 { ECART } else { 0.0 },
            };
            *tu = self.tuile(lg, fus(souple(), css))?;
        }
        Ok(tuiles)
    }

    fn o_ensemble(&mut self, k: &Outils, vue: i64, pizza: i64) -> Result<()> {
        let [gauche, milieu, droite] = self.o_trois(vue, souple())?;
        let noms = COTES.each_ref().map(|x| x.nom);
        if k.moneyball {
            let titre = self.tx("Le jeu, par 90 min", "Play, per 90 mins");
            self.o_tete(gauche, &titre)?;
            for cle in SANS_ATTRIBUTS {
                let (donnee, libelle, pourcent) = stat(cle);
                let libelle = traduit(libelle);
                let (genre, libelle, maximum) = if pourcent {
                    let l = libelle.replace("% ", "");
                    let mut c = l.chars();
                    let l = c.next().map(|x| x.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default();
                    (Pourcent, format!("{l} %"), 100.0)
                } else {
                    (Decimal, libelle.replace("/90", ""), max_liste(cle))
                };
                let c = noms.map(|x| format!("{x}.{donnee}{FIN}"));
                let c = [c[0].as_str(), c[1].as_str()];
                self.o_duel(k, gauche, (genre, &libelle, maximum, MOINS_MIEUX.contains(&donnee)), c, c)?;
            }
        } else {
            let titre = self.tx("Attributs", "Attributes");
            self.o_tete(gauche, &titre)?;
            let sw = self.o_aiguillage(gauche, VAR_POSTE)?;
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
                        self.o_duel(k, col, (Entier, &libelle, 20.0, false), [&c[0], &c[1]], [&v[0], &v[1]])?;
                    }
                }
            }
        }
        self.o_poser_pizza(milieu, pizza)?;
        let titre = self.tx("Statistiques de la saison", "Season stats");
        self.o_tete(droite, &titre)?;
        let maps = noms.map(|x| format!("{x}.SeasonStatsCombinedRow"));
        let rm = self.remap(droite, &[("saison0", &maps[0], SAISON_FM), ("saison1", &maps[1], SAISON_FM)], colonne())?;
        let colonnes = if k.moneyball { vec![rm] } else { self.o_selon_poste(rm)?.to_vec() };
        for (gardien, col) in colonnes.into_iter().enumerate() {
            let gardien = gardien == 1;
            let par_90: &[Ligne] = if gardien { &PAR_90_GARDIEN } else { &PAR_90 };
            let saison = SAISON.iter().filter(|x| !gardien || !["Goals", "Assists"].contains(&x.1)).map(|x| (x, true));
            for (&(genre, cle, fr, en, maximum), totale) in saison.chain(par_90.iter().map(|x| (x, false))) {
                let c = if totale { ["saison0", "saison1"].map(|x| format!("{x}.{cle}")) } else { noms.map(|x| format!("{x}.{cle}{FIN}")) };
                let c = [c[0].as_str(), c[1].as_str()];
                let libelle = self.tx(fr, en);
                self.o_duel(k, col, (genre, &libelle, maximum, MOINS_MIEUX.contains(&cle)), c, c)?;
            }
        }

        let css = css! { "height" => BAS + ECART, "flex-shrink" => 0, "flex-direction" => "column" };
        let v = self.hi_si(vue, GRANDE_FENETRE, false, css)?;
        let [gauche, milieu, droite] = self.o_trois(v, css! { "height" => BAS, "margin-top" => ECART })?;
        self.o_rapport(gauche, 0)?;
        self.o_niveau(milieu)?;
        self.o_rapport(droite, 1)
    }

    /// la même page dans les 3 tailles : plus grande que sa place puis réduite d'autant
    fn o_tailles(&mut self, page: i64) -> Result<()> {
        let parent = self.o.t.parent_de(page).ok_or_else(|| absent(PAGE))?;
        let sw = self.o_aiguillage(parent, MODE_AFFICHAGE)?;
        for (z, facteurs) in ZOOM.into_iter().zip(ECHELLES) {
            let case = self.boite(sw, vec![], &["flex-grow-class"])?;
            let c = self.o.t.cloner(page, case, None)?;
            self.o_echelles(c, facteurs)?;
            if let Some(z) = z {
                self.w_zoomer(c, z)?;
            }
        }
        self.o.t.retirer(page);
        Ok(())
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
    let decimaux = crate::pastilles::visible_model_fn(c.l, DECIMAUX.0, DECIMAUX.1)?.ok_or_else(|| absent("comparaison de FM"))?;
    let k = Outils { mb: sources(c.l)?.map_err(Error)?, decimaux, moneyball };
    let mut p = P::new(c.original(PAGE, &marque)?, &src, c, PREFIXE_C);
    p.remap_de = Some(RAPPORT);
    p.o_page(&k, &nom)?;
    Ok((true, vec!["Comparaison de joueurs moderne : posée".into()], crate::ecrans::ecrire(p.o, Some(&src))?))
}

fn retirer_c(c: &Contexte, _classique: bool) -> Result<Pose> {
    c.remettre(&[PAGE], &marque)
}

pub const ECRAN: Ecran =
    Ecran { nom: "ecran_comparaison", parent: None, appliquer, retirer: retirer_c, bundles: &[], autres: None };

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
        for m in POSTES.iter().flat_map(|(_, s)| s.iter().map(|x| x.1)) {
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
        let g = geo(GEO.0, GEO.1, GEO.2, GEO.3, GEO.4);
        for (echelle, zoom) in ECHELLES.iter().zip([1.15, 1.10, 1.0]) {
            for (z, largeur) in echelle.iter().zip([1920.0, 2560.0]) {
                let place = (largeur / zoom - 40.0) * COLONNES[1] / COLONNES.iter().sum::<f64>() - ECART - 2.0 * MARGE;
                assert!(g.lg * z <= place);
            }
        }
    }
}
