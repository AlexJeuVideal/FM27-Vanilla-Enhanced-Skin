//! Toutes les stats de FM qui répondent sur un joueur (essai Python essai_stats_plus v4, validé en jeu le 2026-12-25) :
//! la vue Stats de la fiche, dans les deux modes. Trois colonnes sur toute la hauteur ; totaux de la saison sans pastilles ;
//! gardien : sa colonne à la place d'Attaque / Création ; petite flèche = moins c'est mieux (pastilles inversées).
//! La comparaison de joueurs lit les mêmes tables.

use super::*;
use crate::uiargs::make_comparison_binding;

/// (clé, donnée de FM, fr, en, maximum des pastilles ; 0 = total de la saison, sans pastilles)
pub(super) const PLUS: [(&str, &str, &str, &str, f64); 34] = [
    ("xgtir", "ExpectedGoalsPerShot", "xG par tir", "xG per shot", 0.2),
    ("conv", "GoalsPerShotPercentage", "% de conversion", "% conversion", 25.0),
    ("loin", "ShotsOutsideBoxPer90", "Tirs de loin", "Long shots", 1.5),
    ("pclj", "OpenPlayKeyPassesPer90", "Passes clés (jeu)", "Key passes (open play)", 2.5),
    ("cent", "CrossAttemptsPer90", "Centres tentés", "Crosses attempted", 6.0),
    ("cenr", "CrossesCompletedPer90", "Centres réussis", "Crosses completed", 1.5),
    ("cenj", "OpenPlayCrossesCompletedPer90", "Centres (jeu)", "Crosses (open play)", 1.2),
    ("cenjp", "OpenPlayCrossCompletionPercentage", "% centres (jeu)", "% crosses (open play)", 40.0),
    ("past", "PassAttemptsPer90", "Passes tentées", "Passes attempted", 85.0),
    ("teta", "HeaderAttemptsPer90", "Duels aériens", "Aerial duels", 7.0),
    ("tetg", "HeadersCompletedPer90", "Têtes gagnées", "Headers won", 4.5),
    ("tetl", "HeadersLostPer90", "Têtes perdues", "Headers lost", 4.0),
    ("eqb", "TeamGoalsPer90", "Buts marqués", "Goals scored", 3.0),
    ("eqe", "TeamConcededPer90", "Buts encaissés", "Goals conceded", 2.5),
    ("pts", "PointsWonPer90", "Points par match", "Points per match", 3.0),
    ("vict", "GamesWinPercentage", "% de victoires", "% wins", 80.0),
    ("arra", "TotalExpectedSavePercentage", "% arrêts attendu", "% expected saves", 80.0),
    ("csn", "CleanSheetsPer90", "Matchs sans encaisser", "Clean sheets", 0.5),
    ("min", "Minutes", "Minutes jouées", "Minutes played", 0.0),
    ("minm", "MinutesPer90", "Minutes par match", "Minutes per match", 0.0),
    ("minb", "MinutesPerGoal", "Minutes par but", "Minutes per goal", 0.0),
    ("sur", "ExpectedGoalsOverperformance", "Buts au-dessus des xG", "Goals above xG", 0.0),
    ("bloin", "GoalsOutsideBox", "Buts de loin", "Long-range goals", 0.0),
    ("err", "GoalMistakes", "Erreurs menant à un but", "Errors leading to a goal", 0.0),
    ("fc", "FoulsMade", "Fautes commises", "Fouls committed", 0.0),
    ("fs", "FoulsAgainst", "Fautes subies", "Fouls won", 0.0),
    ("hj", "Offsides", "Hors-jeu", "Offsides", 0.0),
    ("cj", "YellowCards", "Cartons jaunes", "Yellow cards", 0.0),
    ("cr", "RedCards", "Cartons rouges", "Red cards", 0.0),
    ("cst", "CleanSheets", "Matchs sans encaisser", "Clean sheets", 0.0),
    ("xgevt", "ExpectedGoalsPrevented", "xG évités", "xG prevented", 0.0),
    ("capt", "SavesHeld", "Arrêts captés", "Saves held", 0.0),
    ("repo", "SavesParried", "Arrêts repoussés", "Saves parried", 0.0),
    ("deto", "SavesTipped", "Arrêts détournés", "Saves tipped", 0.0),
];

/// titres et libellés raccourcis : (sorte, fr, en)
pub(super) const TITRES: [(&str, &str, &str); 14] = [
    ("titre", "Jeu aérien", "Aerial play"),
    ("titre", "Équipe avec ce joueur", "Team with this player"),
    ("titre", "Saison", "Season"),
    ("titre", "Saison du gardien", "Goalkeeper's season"),
    ("titre", "Possession et physique", "Possession and physical"),
    ("titre", "Défense et jeu aérien", "Defence and aerial play"),
    ("titre", "Physique et défense", "Physical and defence"),
    ("titre", "Relance", "Distribution"),
    ("titre", "Profil complet", "Full profile"),
    ("court", "Passes prog.", "Prog. passes"),
    ("court", "Ballons perdus", "Possession lost"),
    ("court", "Ballons bloqués", "Blocks"),
    ("court", "Sans encaisser", "Clean sheets"),
    ("court", "Minutes", "Minutes"),
];

pub(super) const FLECHE: &str = "game-concepts-sort-arrow-down_small";
const CLASSE_PLUS: &str = "UIPickerStatsPlus";
/// px : hauteur d'une ligne, selon la place
const LIGNE: (f64, f64) = (14.0, 28.0);
const MASQUE_GARDIEN: i32 = 1;

/// (titre, n° de couleur dans [`GENRES`], stats)
type Bloc = (&'static str, usize, &'static [&'static str]);
const CHAMP: [Bloc; 2] = [
    ("Attaque", 0, &["buts", "xg", "xgt", "xgtir", "conv", "tirs", "tc", "tcp", "loin"]),
    ("Création", 1, &["pd", "xa", "occ", "pcl", "pclj", "cent", "cenr", "cenp", "cenj", "cenjp"]),
];
const GARDIEN: [Bloc; 2] = [
    ("Gardien", 4, &["arr", "arrp", "arra", "xgev", "enc", "csn"]),
    ("Saison du gardien", 4, &["cst", "xgevt", "capt", "repo", "deto"]),
];
const MILIEU: [Bloc; 4] = [
    ("Possession", 1, &["past", "pas", "pasp", "prog", "dri", "perte"]),
    ("Jeu aérien", 2, &["teta", "tetg", "tetl", "tetp", "tet"]),
    ("Physique", 3, &["dist", "spr"]),
    ("Équipe avec ce joueur", 4, &["eqb", "eqe", "pts", "vict"]),
];
const DROITE: [Bloc; 2] = [
    ("Défense", 2, &["press", "pressr", "rec", "tac", "tacp", "tacd", "int", "degag", "tcon", "blocs"]),
    ("Saison", 4, &["min", "minm", "minb", "sur", "bloin", "err", "fc", "fs", "hj", "cj", "cr"]),
];

/// textes de ce module, à traduire (fr, en)
pub(super) fn textes() -> impl Iterator<Item = (&'static str, &'static str)> {
    PLUS.iter().map(|x| (x.2, x.3)).chain(TITRES.iter().map(|x| (x.1, x.2)))
}

pub(super) fn trouver(cle: &str) -> Option<&'static (&'static str, &'static str, &'static str, &'static str, f64)> {
    PLUS.iter().find(|x| x.0 == cle)
}

/// libellé français sans « /90 » ; « Contres » se confondait avec « Tirs contrés »
pub(super) fn libelle(cle: &str) -> String {
    match cle {
        "blocs" => "Ballons bloqués".into(),
        // en entier, plus de place pour le percentile
        "prog" => "Passes prog.".into(),
        "perte" => "Ballons perdus".into(),
        "csn" => "Sans encaisser".into(),
        _ => stat(cle).1.replace("/90", ""),
    }
}

fn lignes(blocs: &[Bloc]) -> usize {
    blocs.iter().map(|(_, _, cles)| 1 + cles.len()).sum()
}

/// toutes les lignes d'une colonne se partagent sa hauteur
fn ligne(t: &mut Modele, f: &mut Feuille, colonne: i64, trait_: bool) -> Result<i64> {
    let r = plain(t, colonne, None, &[], "")?;
    let mut css = vec![
        ("flex-direction", mot("row")),
        ("align-items", mot("center")),
        ("flex-grow", fl(1.0)),
        ("flex-shrink", fl(1.0)),
        ("flex-basis", fl(0.0)),
        ("min-height", fl(LIGNE.0)),
        ("max-height", fl(LIGNE.1)),
    ];
    if trait_ {
        css.push(("border-bottom-width", fl(1.0)));
        css.push(("border-bottom-color", rgba([1.0, 1.0, 1.0], 0.06)));
    }
    regle(f, t, r, &css)?;
    Ok(r)
}

/// titres et stats, complétés par des lignes vides (mêmes hauteurs dans les colonnes) ; rend les valeurs sans chemin
fn remplir(c: &Ctx, t: &mut Modele, f: &mut Feuille, col: i64, blocs: &[Bloc], total: usize, par_poste: bool, pieds: Option<i64>) -> Result<usize> {
    let mut rates = 0;
    for (titre, genre, cles) in blocs {
        let couleur = GENRES[*genre].1;
        let l = ligne(t, f, col, false)?;
        let x = texte_fixe(t, &c.src.nombre, l, &titre.to_uppercase(), &["body-sm-strong"])?;
        poser_regle(f, t, x, vec![p(COULEUR_TEXTE, 4, rgba(couleur, 1.0))])?;
        for cle in *cles {
            let l = ligne(t, f, col, true)?;
            let nom = texte_fixe(t, &c.src.nombre, l, &libelle(cle), &["body-sm", "global-text-primary", "content-ellipsis"])?;
            let inverse = stats90::MOINS_MIEUX.contains(cle);
            let grandit = if inverse { 0.0 } else { 1.0 };
            regle(f, t, nom, &[("flex-grow", fl(grandit)), ("flex-shrink", fl(1.0)), ("min-width", fl(0.0))])?;
            stats90::survol_entier(t, nom);
            if inverse {
                // flèche collée au nom, puis le vide
                let x = plain(t, l, None, &[FLECHE], "")?;
                let css = [
                    ("width", fl(12.0)),
                    ("height", fl(12.0)),
                    ("flex-shrink", fl(0.0)),
                    ("margin-left", fl(4.0)),
                    ("opacity", fl(0.6)),
                ];
                regle(f, t, x, &css)?;
                let x = plain(t, l, None, &[], "")?;
                regle(f, t, x, &[("flex-grow", fl(1.0)), ("flex-shrink", fl(1.0)), ("min-width", fl(0.0))])?;
            }
            if trouver(cle).is_none_or(|x| x.4 > 0.0) {
                if par_poste {
                    stats90::pastilles_poste(c, t, f, l, cle, couleur)?;
                } else {
                    pastilles(c, t, f, l, cle, couleur)?;
                }
            }
            let boite = plain(t, l, None, &[], "")?;
            regle(f, t, boite, &[("width", fl(LARGEUR_VALEUR_LISTE)), ("flex-shrink", fl(0.0)), ("align-items", mot("flex-end"))])?;
            let (v, ok) = valeur_stat(c, t, boite, cle)?;
            t.set_classes(v, vec!["body-sm-strong".into(), "global-text-primary".into()]);
            rates += usize::from(!ok);
        }
    }
    let mut vides = total - lignes(blocs);
    if let (Some(pd), true) = (pieds, vides >= 2) {
        // la place de deux lignes vides
        vides -= 2;
        let b = plain(t, col, None, &[], "")?;
        let css = [
            ("flex-grow", fl(2.0)),
            ("flex-shrink", fl(1.0)),
            ("flex-basis", fl(0.0)),
            ("min-height", fl(2.0 * LIGNE.0)),
            ("max-height", fl(2.0 * LIGNE.1)),
        ];
        regle(f, t, b, &css)?;
        let pp = copie_ici(t, pd, b, None, true)?;
        regle(f, t, pp, &[("position", mot("absolute")), ("left", fl(0.0)), ("right", fl(0.0)), ("bottom", fl(0.0))])?;
    }
    for _ in 0..vides {
        ligne(t, f, col, false)?;
    }
    Ok(rates)
}

/// `pieds` : bloc de FM recopié sous la colonne du milieu ;
/// la vue, sur toute la surface de `parent` ; `par_poste` : pastilles à l'échelle du poste de base
pub(super) fn vue(c: &Ctx, t: &mut Modele, f: &mut Feuille, parent: i64, par_poste: bool, pieds: Option<i64>) -> Result<usize> {
    let panneau = plain(t, parent, None, &[], CLASSE_PLUS)?;
    let css = [
        ("position", mot("absolute")),
        ("left", fl(0.0)),
        ("top", fl(0.0)),
        ("right", fl(0.0)),
        ("bottom", fl(0.0)),
        ("flex-direction", mot("row")),
        ("align-items", mot("stretch")),
        ("padding-top", fl(4.0)),
        ("padding-left", fl(4.0)),
        ("padding-right", fl(4.0)),
        ("padding-bottom", fl(4.0)),
        ("overflow", mot("hidden")),
    ];
    regle(f, t, panneau, &css)?;
    let colonnes: [(&[Bloc], Option<i32>); 4] = [(&CHAMP, Some(5)), (&GARDIEN, Some(2)), (&MILIEU, None), (&DROITE, None)];
    let total = colonnes.iter().map(|x| lignes(x.0)).max().unwrap_or(0);
    let mut rates = 0;
    for (blocs, op) in colonnes {
        let col = match op {
            None => plain(t, panneau, None, &[], "")?,
            Some(op) => {
                let modele = c.src.visible.0.sd(c.src.visible.1).and_then(|d| d.get("Binding")).cloned().unwrap_or(Value::None);
                let poste = format!("{}BestSinglePositionMask", c.sujet);
                let b = make_comparison_binding(&modele, op, &[&poste], Some(MASQUE_GARDIEN))?;
                crate::etat_esprit::nouveau_visible(t, &c.src.visible, panneau, None, "", b)?
            }
        };
        let css = [
            ("flex-direction", mot("column")),
            ("flex-grow", fl(1.0)),
            ("flex-shrink", fl(1.0)),
            ("flex-basis", fl(0.0)),
            ("min-width", fl(0.0)),
            ("margin-left", fl(10.0)),
            ("margin-right", fl(10.0)),
        ];
        regle(f, t, col, &css)?;
        rates += remplir(c, t, f, col, blocs, total, par_poste, pieds.filter(|_| std::ptr::eq(blocs, &MILIEU[..])))?;
    }
    sans_souris(t, panneau); // les libellés coupés gardent leur survol
    Ok(rates)
}

/// stats montrées pour un joueur de champ
pub(super) fn nombre() -> usize {
    [&CHAMP[..], &MILIEU[..], &DROITE[..]].iter().map(|b| lignes(b) - b.len()).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_plus_connues() {
        assert_eq!(nombre(), 57);
        for (_, _, cles) in CHAMP.iter().chain(&GARDIEN).chain(&MILIEU).chain(&DROITE) {
            for cle in *cles {
                assert!(STATS.iter().any(|s| s.0 == *cle) != trouver(cle).is_some(), "{cle}");
                assert!(trouver(cle).is_some_and(|x| x.4 == 0.0) || max_liste(cle) > 0.0);
            }
        }
        // un entier de FM lu au format décimal reste vide
        for cle in STATS_ENTIERES {
            assert!(cle == "arr" || trouver(cle).is_some_and(|x| x.4 == 0.0), "{cle}");
        }
    }
}
