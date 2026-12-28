//! Les pages Data : la place à côté de chaque stat.
//! - Joueurs : `index`, le n° de ligne que FM donne aux cellules d'un tableau. Sur combien : `team.PlayerCount` (effectif), nombre
//!   de joueurs de la liste (compétition). Buteurs et Décisifs lisent une autre liste (xG, dribbles) : comptés sur la leur.
//! - Clubs : `position` de la ligne de `comp.TeamStats.Teams`, sur `comp.NumberOfTeams`.
//!
//! Gris : tableaux d'effectif que le joueur trie lui-même, âge, salaire ; valeur 0 : place sans pastille, rien en compétition.
//! Vue d'ensemble de la compétition, petits tableaux : nom court (« D. Doué ») et colonnes plus larges.

use super::*;
use crate::ecrans::data_equipe::{liste_mut, objet, poser_objet, vf, EQUIPE};
use crate::hierarchie::index_de;
use crate::pouces::poser_comme;

const VERSION: i64 = 11;
/// classes à nous : …data-v<N>, …feuille-<tailles>, …r<règle d'avant> ; début du nom de nos colonnes
const MARQUE: &str = "uipicker-rang-";
const TOTAL: &str = "uipickerrangtotal";
const SENS: &str = "uipickerrangsens";
const COMPTE: &str = "UIPickerRangCompte";
const RANG: (&str, &str) = ("FavouredPeopleRow", "d6ee9702374e6fc45955b81d0fae9913");
const CLUB: (&str, &str) = ("FilterDropdownRow", "b04cea64dd3200145944f31fc0256e72");
const CENT: (&str, &str) = ("PlansRow", "c7b3c3e841439ac4b8265dfd1da5cb12");
const NOM_COURT: (&str, &str) = ("PitchZoneDropdownRow", "92f1ea952e8e9f94abc9b6969cf776f1");
const TUILE_COURTE: (&str, &str) = ("PitchPhaseDropdownRow", "6831825cd18de9f4faf6410d755dd40a");
/// (modèle libre, cellule de l'app recopiée)
const COURTS: [(&str, &str); 2] = [(NOM_COURT.0, "ClubHistoryRecordsAllTimeSelectionBlock"), (TUILE_COURTE.0, "NationAndRankingRowSorted")];
pub(super) const GABARITS: [&str; 5] = [RANG.0, CLUB.0, CENT.0, NOM_COURT.0, TUILE_COURTE.0];
/// 3 de l'équipe, 3 de la compétition
pub(super) const PAGES: [&str; 6] = [
    "DynamicsSquadMindsetCard", "MindsetProConBlock", "SquadMindsetBonusesBlock_8x5",
    "CompetitionSitePlayerStatsDetailsCard", "PersonNameRow", "NationSiteAboutTheNationCard",
];
/// titres du grand tableau de la compétition ; leur bord gauche dans l'app (px)
const TITRES: &str = "NationSiteNewsCard";
const TITRES_GAUCHE: f64 = 535.0;
/// CompLeagueTeamStatsList : la liste d'une carte de la ligue
const LIGUE_LIGNES: &str = "ba388aefb54f33e44b795b804842bb16";
const T_COMPETITION: i64 = 1145176089;

/// couleurs de la pizza : (jusqu'à cette part du classement, couleur)
const COULEURS: [(f64, [f64; 3]); 5] =
    [(0.05, [0.23, 0.56, 0.42]), (0.25, [0.42, 0.70, 0.46]), (0.50, [0.87, 0.74, 0.40]), (0.75, [0.86, 0.54, 0.33]), (1.00, [0.80, 0.36, 0.34])];
const PASTILLE: f64 = 8.0;
/// px : largeur d'une place sur la bande de couleurs
const PAS: f64 = 160.0;
/// la pastille vise place - 0,475 : jamais à cheval sur deux couleurs (test)
const VISEE: f64 = 0.475;

/// sens d'un classement : sans couleur, 1er = le mieux, 1er = le pire
#[derive(Clone, Copy, PartialEq)]
enum Sens {
    Gris,
    Plus,
    Moins,
}
use Sens::{Gris, Moins, Plus};

impl Sens {
    fn donnee(self) -> &'static str {
        ["const.Zero", "const.One", "const.Two"][self as usize]
    }
    fn nom(self) -> &'static str {
        ["gris", "plus", "moins"][self as usize]
    }
}

/// px : largeur de nos colonnes (effectif et clubs, compétition), hauteur du rang en compétition
const LARGE: f64 = 62.0;
const LARGE_COMP: f64 = 52.0;
const HAUTEUR: f64 = 20.0;
/// largeur du nom court ; FM réduit les colonnes en proportion, un nom plus large serre les autres
const NOMS_COURTS: [(&str, i64); 6] = [("suite", 420), ("mur", 254), ("notes", 215), ("decisifs", 215), ("tueurs", 170), ("croqueurs", 170)];
/// nom court à côté du gros chiffre (l'app : 116) ; plus large, FM serre le chiffre : « 1… » au lieu de 104 (vu en jeu)
const TUILE_LARGE: f64 = 112.0;
/// largeurs de l'app ; FM élargit les colonnes en proportion
const NOM_LARGE: f64 = 215.0;
const SAISON_LARGE: f64 = 1300.0;
const PART_SAISON: f64 = 100.0 * LARGE_COMP / (LARGE_COMP + SAISON_LARGE);

const NOM_EQUIPE: &str = "uipicker-data-nom";
const NOM_COMP: &str = "uipicker-datac-nom";
const TUILE_COMP: &str = "uipicker-datac-tuile";
/// colonnes de l'app qui portent la valeur brute de chaque stat
const COL_VALEUR: &str = "uipicker-data-v-";
const COL_JOUEUR: &str = "uipicker-data-joueur";
const SANS_PLACE: [&str; 2] = ["context-team-contract-expiry-date", "injury-risk-level-icon-text"];
const SANS_SENS: [&str; 2] = ["age", "context-team-wage"];
/// valeur négative possible : pastille toujours montrée
const PEUT_BAISSER: &str = "expected-goals-overperformance";
const MOINS_MIEUX: [&str; 11] = [
    "yellow-cards", "stats-red-cards", "stats-fouls-made", "fautes-90", "stats-minutes-per-goal", "stats-conceded",
    "stats-conceded-per90", "stats-penalties-faced", "chalkboard-stats-offsides", "chalkboard-stats-possession-lost-per90",
    "chalkboard-stats-mistakes-leading-to-goal",
];
/// stats de club dont le sens a été lu en jeu ; seuls les cartons jaunes (24) ont le pire en premier
const STATS_CLUBS: [i64; 10] = [15, 28, 24, 53, 41, 51, 50, 30, 32, 16];

fn sens_club(n: i64) -> Sens {
    if n == 24 {
        Moins
    } else if STATS_CLUBS.contains(&n) {
        Plus
    } else {
        Gris
    }
}

/// classements de FM du plus petit au plus grand (lu dans son code, RVA 0x2299700) ; tous les autres commencent par le plus grand
const PETIT_DABORD: [&str; 3] = ["stats-minutes-per-goal", "stats-conceded", "stats-conceded-per90"];

/// `trie_par_fm` : liste d'une compétition
fn sens_joueurs(stat: &str, trie_par_fm: bool) -> Sens {
    if SANS_SENS.contains(&stat) {
        Gris
    } else if !MOINS_MIEUX.contains(&stat) || trie_par_fm && PETIT_DABORD.contains(&stat) {
        Plus
    } else {
        Moins
    }
}

fn colonne_effectif(stat: &str) -> String {
    format!("{MARQUE}effectif-{}", if SANS_SENS.contains(&stat) { "gris" } else { stat })
}

// ------------------------------------------------------------------------------------------------- les cellules
const VISIBLE_SI: f64 = 100_000.0;

impl Dessin<'_> {
    fn d_texte(&mut self, parent: i64, texte: &str, couleur: Option<[f64; 3]>) -> Result<i64> {
        let src = self.p.src;
        let t = self.t();
        let x = t.cloner_externe(&src.m, src.txt_nom, parent, None)?;
        poser_classes(t, x, &["body-sm", GRIS_CLASSE, "content-no-wrap"]);
        if let Some(sd) = t.sd_mut(x) {
            fixer_texte(sd, texte);
            sd.set("TextBinding_UxmlAttributeFlags", Value::Int(1));
        }
        nommer(t, x, PREFIXE);
        sans_clic(t, x);
        let css = css! { "font-size" => 11, "flex-shrink" => 0 };
        self.regle(x, fus(css, couleur.map(|c| ("color", Value::from(voile(c, 1.0)))).into_iter().collect()))
    }

    fn d_donnee(&mut self, parent: i64, chemin: &str, couleur: Option<[f64; 3]>) -> Result<()> {
        let x = self.d_texte(parent, "", couleur)?;
        if let Some(b) = self.t().sd_mut(x).and_then(|d| d.get_mut("TextBinding")) {
            lier(b, chemin);
        }
        Ok(())
    }

    fn d_place(&mut self, parent: i64, [rang, total]: [&str; 2], couleur: Option<[f64; 3]>) -> Result<()> {
        self.d_donnee(parent, rang, couleur)?;
        self.d_texte(parent, "/", couleur)?;
        self.d_donnee(parent, total, couleur)
    }

    /// carré de `pas` px par unité de la donnée
    fn d_carre(&mut self, parent: i64, chemin: &str, pas: f64, css: Css) -> Result<i64> {
        let r = self.copier("PassMapsPlayerIcon", "échelle", parent, |t, r| {
            typ(t, r) == "SIStyleSetter"
                && t.sd(r).and_then(|d| d.get("BindFunction")).is_some_and(|f| {
                    va(f.get("m_visualFunction").unwrap_or(f), &["m_target", "m_guid"]).and_then(Value::as_str) == Some(FN_ECHELLE)
                })
        })?;
        let mut args = args_de(self.t(), r, "BindFunction")?;
        for (a, v) in args.iter_mut().filter(|a| a.0 == T_SINGLE).zip([0.0, pas as f32]) {
            a.1 = v.to_le_bytes().to_vec();
        }
        for a in &mut args {
            if a.0.starts_with(T_CHEMIN) {
                a.1 = chemin_arg(chemin);
            } else if a.0 == T_BOOL {
                a.1 = vec![0]; // la taille va à l'élément, pas à ses enfants
            }
        }
        poser_args(self.t(), r, "BindFunction", &args);
        self.regle(r, fus(css! { "position" => "absolute", "bottom" => 0 }, css))
    }

    /// FM ne sait pas diviser : une bande de `total` x PAS px, colorée en %, glissée de `rang` x PAS px sous une fenêtre qui n'en
    /// laisse voir que la case de cette place
    fn d_pastille(&mut self, parent: i64, [rang, total]: [&str; 2], envers: bool) -> Result<()> {
        let css = css! { "width" => PASTILLE, "height" => PASTILLE, "overflow" => "hidden", "margin-right" => 3, "flex-shrink" => 0 };
        let f = self.boite(parent, PREFIXE, css)?;
        let vue = self.boite(f, PREFIXE, css! { "width" => PASTILLE, "height" => PASTILLE, "flex-shrink" => 0 })?;
        let glisse = self.d_carre(vue, rang, PAS, css! { "right" => PASTILLE / 2.0 - VISEE * PAS })?;
        let bande = self.d_carre(glisse, total, PAS, css! { "left" => 0 })?;
        let mut debut = 0.0;
        for (fin, c) in COULEURS {
            let css = css! {
                "position" => "absolute", "top" => 0, "bottom" => 0, "left" => pct(100.0 * if envers { 1.0 - fin } else { debut }),
                "width" => pct(100.0 * (fin - debut)), "background-color" => voile(c, 1.0),
            };
            self.boite(bande, PREFIXE, css)?;
            debut = fin;
        }
        Ok(())
    }

    /// fenêtre de 0 px, ouverte dès que la valeur (même 0,01) dépasse 0
    fn d_si_valeur(&mut self, parent: i64, valeur: &str, large: Value, haut: f64) -> Result<i64> {
        let b = self.boite(parent, PREFIXE, css! { "width" => large.clone(), "height" => haut, "flex-shrink" => 0 })?;
        self.d_carre(b, valeur, VISIBLE_SI, css! {
            "left" => 0, "width" => 0, "height" => 0, "max-width" => large, "max-height" => haut, "overflow" => "hidden",
            "flex-grow" => 0, "flex-direction" => "row", "align-items" => "center",
        })
    }

    fn d_ligne(&mut self, parent: i64) -> Result<i64> {
        self.boite(parent, PREFIXE, css! { "flex-direction" => "row", "align-items" => "center", "flex-shrink" => 0 })
    }

    /// « 3/22 », avec la pastille ; valeur 0 : la place seule, grise
    fn d_rang(&mut self, parent: i64, places: [&str; 2], sens: &str, valeur: &str) -> Result<()> {
        let lg = self.d_ligne(parent)?;
        for s in [Plus, Moins] {
            let v = self.si(lg, sens, &[(OP_EGAL, s as i32)])?;
            let f = self.d_si_valeur(v, valeur, Value::Float(PASTILLE + 3.0), PASTILLE)?;
            self.d_pastille(f, places, s == Moins)?;
        }
        self.d_place(lg, places, None)
    }

    /// de la couleur de la pizza : « P87 » avec le mod, sinon « 3/62 » ; liste pleine : « 3/100 », gris quand la couleur n'est pas sûre ;
    /// valeur 0 : rien
    fn d_rang_colore(&mut self, parent: i64, places: [&str; 2], sens: &str, valeur: &str) -> Result<()> {
        const POUR_CENT: &str = "uipickerrangpc";
        const ENVERS: &str = "uipickerrangenvers";
        const FIN: &str = "uipickerrangfin";
        let [rang, total] = places;
        let f = self.d_si_valeur(parent, valeur, pct(100.0), HAUTEUR)?;
        let c = self.si(f, total, &[(OP_SUP, 1)])?;
        let calculs = vec![calcul::percentile(rang, total, POUR_CENT, false), calcul::percentile(rang, total, ENVERS, true)];
        let c = self.regler(c, &[POUR_CENT, ENVERS], calculs)?;
        // FIN = ENVERS si le premier est le pire, sinon POUR_CENT
        let mut args = [ENVERS, POUR_CENT, FIN].map(arg_chemin).to_vec();
        args.push(arg(T_BOOL, &[1]));
        args.push(arg(A_OP, &OP_EGAL.to_le_bytes()));
        args.extend([sens, Moins.donnee()].map(arg_chemin));
        let c = self.regler(c, &[FIN], vec![fonction(FN_CHOIX, &args)])?;
        let bandes = calcul::bandes();
        let ecrire = |s: &mut Self, ou: i64, conditions: &[(i32, i32)], couleur: Option<[f64; 3]>| -> Result<()> {
            let v = s.si(ou, FIN, conditions)?;
            let lg = s.d_ligne(v)?;
            s.d_place(lg, places, couleur)
        };
        let exact = self.si(c, total, &[(OP_DIFFERENT, calcul::PLAFOND)])?;
        let plein = self.si(c, total, &[(OP_EGAL, calcul::PLAFOND)])?;
        for ou in [exact, plein] {
            let v = self.si(ou, sens, &[(OP_EGAL, Gris as i32)])?;
            ecrire(self, v, &[], None)?;
        }
        let v = self.si(exact, sens, &[(OP_SUP, 0)])?;
        for (conditions, couleur) in &bandes {
            let v = self.si(v, FIN, conditions)?;
            let lg = self.d_ligne(v)?;
            if self.p.c.mod_stats {
                self.d_texte(lg, "P", Some(*couleur))?;
                self.d_donnee(lg, FIN, Some(*couleur))?;
            } else {
                self.d_place(lg, places, Some(*couleur))?;
            }
        }
        let v = self.si(plein, sens, &[(OP_EGAL, Plus as i32)])?;
        ecrire(self, v, &[(OP_INF_EGAL, SUR - 1)], None)?;
        for (conditions, couleur) in &bandes[calcul::premiere_sure()..] {
            ecrire(self, v, conditions, Some(*couleur))?;
        }
        let v = self.si(plein, sens, &[(OP_EGAL, Moins as i32)])?;
        let (pires, rouge) = &bandes[0];
        ecrire(self, v, pires, Some(*rouge))?;
        ecrire(self, v, &[(OP_SUP, pires[0].1)], None)
    }

    fn d_cellule(&mut self, coloree: bool) -> Result<()> {
        let css = css! {
            "width" => pct(100.0), "height" => pct(100.0), "justify-content" => "center", "align-items" => "flex-start",
            "overflow" => "hidden", "padding-left" => 2, "padding-right" => 6,
        };
        let e = self.racine(PREFIXE, &["rang", "total", "sens", "valeur"].map(|n| (n, 0, None)), css)?;
        self.marquer(e);
        if coloree {
            self.d_rang_colore(e, ["rang", "total"], "sens", "valeur")
        } else {
            self.d_rang(e, ["rang", "total"], "sens", "valeur")
        }
    }

    /// une ligne par club de la ligue, toutes au même endroit : seule celle du club de la page affiche la sienne
    fn d_club(&mut self) -> Result<()> {
        let css = css! { "position" => "absolute", "left" => 0, "top" => 0, "width" => LARGE + 22.0, "height" => 22, "align-items" => "flex-end" };
        let e = self.racine(PREFIXE, &[("ligne", 0, None), ("team", EQUIPE, None), ("comp", T_COMPETITION, None), (SENS, 0, None)], css)?;
        self.marquer(e);
        let [oui, _] = self.egaux(e, "ligne.team.UniqueId", "team.UniqueId")?;
        self.d_rang(oui, ["ligne.position.propertyvalue", "comp.NumberOfTeams"], SENS, SENS)
    }

    /// la cellule de nom de l'app, à l'identique, avec « D. Doué » au lieu du nom entier
    fn d_courte(&mut self, modele: &str) -> Result<()> {
        let manque = || absent(format!("{modele} : cellule de l'app"));
        let est_nom = |t: &Modele, r: i64| typ(t, r) == "SIText" && t.liaison(r, "TextBinding").as_deref() == Some("binding.Name");
        let s = self.p.c.actuel(modele)?;
        let e = premier(&s.t, None, |r| typ(&s.t, r) == "BindingExpect" && s.t.nom(r).starts_with(crate::ecrans::data_competition::PREFIXE));
        let e = e.ok_or_else(manque)?;
        let haut = self.t().racine().ok_or_else(manque)?;
        vider(self.t(), haut);
        // la feuille entière : elle porte aussi les règles des classes (survol)
        for (k, v) in s.f.valeur.as_map().unwrap_or(&[]) {
            if v.as_list().is_some() {
                self.p.o.f.valeur.set(k, v.clone());
            }
        }
        self.p.o.f.modifiee = true;
        let us = s.t.document().get("m_Usings").cloned().unwrap_or(Value::List(vec![]));
        self.t().document_mut().set("m_Usings", us);
        let e = self.t().cloner_externe(&s.t, e, haut, None)?;
        self.marquer(e);
        let t = self.t();
        let noms: Vec<i64> = t.parcours(Some(e)).into_iter().filter(|&r| est_nom(t, r)).collect();
        let [nom] = noms[..] else { return Err(manque()) };
        if let Some(b) = t.sd_mut(nom).and_then(|d| d.get_mut("TextBinding")) {
            poser(b, &["m_direct", "Path", "m_path"], Value::from("binding.InitialSurname"));
        }
        // de la place pour le nom : marges de l'app (photo, trait, écusson) presque divisées par deux
        for r in self.t().parcours(Some(e)) {
            if typ(self.t(), r) != "VisualElement" {
                continue;
            }
            let regle = regle_de(&self.p.o, r)?;
            for cote in ["margin-left", "margin-right"] {
                let id = crate::styles::propriete(cote).map(|x| x.0);
                let v = regle.iter().find(|x| Some(x.0) == id).and_then(|x| x.2.first()).map(|x| &x.1);
                let px = v.filter(|v| v.get("unit").and_then(Value::as_i64) == Some(1)).and_then(|v| v.get("value")).and_then(Value::as_f64);
                if let Some(px) = px.filter(|p| [6.0, 7.0, 8.0].contains(p)) {
                    self.p.style(r, vec![(cote, Value::Float((px * 0.55).round()))])?;
                }
            }
        }
        Ok(())
    }

    fn marquer(&mut self, r: i64) {
        ajouter_classes(self.t(), r, &[&format!("{MARQUE}data-v{VERSION}")]);
    }
}

fn a_nous(t: &Modele) -> bool {
    t.parcours(None).into_iter().any(|r| t.classes(r).iter().any(|c| c.starts_with(&format!("{MARQUE}data-v"))))
}

// ------------------------------------------------------------------------------------------------- les tableaux des pages
/// (genre, stat) d'un de nos tableaux de la compétition : « …-ici-notes2-average-rating »
fn genre_comp(nom: &str) -> Option<(&str, &str)> {
    let (g, stat) = nom.strip_prefix("UIPickerDataComp-ici-").map(|x| x.split_once('-').unwrap_or((x, "")))?;
    let g = g.trim_end_matches(|c: char| c.is_ascii_digit());
    ["buteurs", "decisifs", "tueurs", "croqueurs", "notes", "tuile", "suite", "mur", "liste", "saison"].contains(&g).then_some((g, stat))
}

/// colonnes d'un tableau avec la place ; None : on n'y touche pas. `l` : celles de l'app
fn colonnes_voulues(nom: &str, l: &[String]) -> Option<Vec<String>> {
    let mut l = l.to_vec();
    if let Some(x) = nom.strip_prefix("UIPickerDataEquipe-") {
        let (genre, stat) = x.split_once('-').unwrap_or((x, ""));
        match genre {
            // « Finition » a des zones de clic en % : la place est prise sur le nom, les 3 stats ne bougent pas
            "finition" => {
                l.splice(..l.len().min(1), [format!("{MARQUE}nom"), colonne_effectif("gris")]);
            }
            "cartes" | "suite" | "detail" if !SANS_PLACE.contains(&stat) => {
                l.insert(l.len().min(1), if genre == "detail" { colonne_effectif("gris") } else { colonne_effectif(stat) });
            }
            "cartes" | "suite" | "detail" => {}
            _ => return None,
        }
        return Some(l);
    }
    if let Some(n) = nom.strip_prefix("UIPickerDataComp-equipes").and_then(|n| n.parse().ok()) {
        l.iter_mut().filter(|c| *c == "position").for_each(|c| *c = format!("{MARQUE}clubs-{}", sens_club(n).nom()));
        return Some(l);
    }
    let (genre, stat) = genre_comp(nom)?;
    if genre == "tuile" {
        l.iter_mut().filter(|c| *c == TUILE_COMP).for_each(|c| *c = format!("{MARQUE}tuile"));
        return Some(l);
    }
    if let Some((_, large)) = NOMS_COURTS.iter().find(|x| x.0 == genre) {
        l.iter_mut().filter(|c| *c == NOM_COMP).for_each(|c| *c = format!("{MARQUE}nom-{large}"));
    }
    if genre == "suite" {
        return Some(l); // pas la place : le nom d'abord
    }
    let sens = match genre {
        "buteurs" | "decisifs" => genre,
        "tueurs" => "plus-serre",
        "croqueurs" => "moins-serre",
        _ => match sens_joueurs(stat, true) {
            Plus if stat != PEUT_BAISSER && !PETIT_DABORD.contains(&stat) => "valeur",
            s => s.nom(),
        },
    };
    let i = if genre == "saison" { 0 } else { l.len().min(1) };
    l.insert(i, format!("{MARQUE}joueurs-{sens}"));
    Some(l)
}

/// la liste de l'app, sans nous
fn liste_app(l: &[String]) -> Vec<String> {
    let rendre = |c: &String| {
        let Some(x) = c.strip_prefix(MARQUE) else { return Some(c.clone()) };
        match x.split_once('-').unwrap_or((x, "")) {
            ("nom", "") => Some(NOM_EQUIPE.into()),
            ("nom", _) => Some(NOM_COMP.into()),
            ("tuile", _) => Some(TUILE_COMP.into()),
            ("clubs", _) => Some("position".into()),
            _ => None,
        }
    };
    l.iter().filter_map(rendre).collect()
}

/// nombre de noms, puis 1, longueur, texte pour chacun
fn lire_liste(o: &[u8]) -> Option<Vec<String>> {
    let (n, mut o) = o.split_first()?;
    let mut l = Vec::new();
    for _ in 0..*n {
        let fin = 2 + usize::from(*o.get(1)?);
        l.push(String::from_utf8(o.get(2..fin)?.to_vec()).ok()?);
        o = &o[fin..];
    }
    o.is_empty().then_some(l)
}

/// nos tableaux : (élément, colonnes)
fn tableaux(t: &Modele) -> Result<Vec<(i64, Vec<String>)>> {
    let mut l = Vec::new();
    for r in t.parcours(None) {
        if typ(t, r) != "StreamedTable" || colonnes_voulues(&t.nom(r), &[]).is_none() {
            continue;
        }
        let manque = || absent(format!("{} : colonnes du tableau", t.nom(r)));
        let f = t.sd(r).and_then(|d| d.get("InitFunction")).ok_or_else(manque)?;
        let args = arguments_de(f.get("m_visualFunction").unwrap_or(f))?;
        let a = args.first().ok_or_else(manque)?;
        l.push((r, lire_liste(&a[arg_type(a)?.1..]).ok_or_else(manque)?));
    }
    Ok(l)
}

fn poser_colonnes(t: &mut Modele, r: i64, l: &[String]) -> Result<()> {
    let manque = || absent("colonnes du tableau");
    let f = vf(t.sd_mut(r).and_then(|d| d.get_mut("InitFunction")).ok_or_else(manque)?);
    let mut args = arguments_de(f)?;
    let mut noms = vec![l.len() as u8];
    noms.extend(l.iter().flat_map(|c| chemin_arg(c)));
    let a = args.first_mut().ok_or_else(manque)?;
    *a = valeur(a, &noms)?;
    poser_arguments(f, &args);
    Ok(())
}

impl Dessin<'_> {
    /// le tableau dans un élément de FM qui compte les joueurs de sa liste
    fn d_compteur(&mut self, tableau: i64, genre: &str, stat: &str) -> Result<()> {
        let quoi = || absent(format!("liste des {genre}"));
        let mut r = tableau;
        let mut parent = self.t().parent_de(r).ok_or_else(quoi)?;
        // liste dont le nombre est le vrai total, quand ce n'est pas celle du tableau. Buts : FM ne liste que les buteurs, le percentile se
        // compte parmi tous ceux qui ont joué (« matchs »), sinon 1 but = P0 ; sans le mod cette liste est coupée à 100.
        let compter = match genre {
            "decisifs" => Some("Int|5|"),
            _ if self.p.c.mod_stats && (genre == "buteurs" || stat == "goals") => Some("Int|1|"),
            _ => None,
        };
        if genre == "buteurs" || compter.is_some() {
            let remap = parent;
            r = self.t().parent_de(remap).ok_or_else(quoi)?;
            let t = &self.p.o.t;
            if (typ(t, remap), typ(t, r)) != ("BindingRemapper", "BindingVariables") {
                return Err(quoi());
            }
            parent = self.t().parent_de(r).ok_or_else(quoi)?;
            // Décisifs : comptés sur les passes décisives ; Buteurs sans le mod : sur la liste du bloc autour
            if let Some(compter) = compter {
                let t = self.t();
                let i = index_de(t, parent, r);
                let v = t.cloner_simple(r, parent, Some(i))?;
                let l = t.sd_mut(v).and_then(|d| d.get_mut("ValueVariables")).and_then(Value::as_list_mut).ok_or_else(quoi)?;
                let x = l.iter_mut().find(|x| txt(x, "m_name") == "type").ok_or_else(quoi)?;
                *x = variable("type", compter);
                let m = t.cloner_simple(remap, v, None)?;
                nommer(t, v, COMPTE);
                nommer(t, m, COMPTE);
                t.deplacer(r, m, None)?;
                parent = m;
            }
        }
        let c = self.regler(parent, &[TOTAL], vec![calcul::nombre("playerstatslist.Players", TOTAL, false)])?;
        nommer(self.t(), c, COMPTE);
        let i = index_de(self.t(), parent, r);
        self.t().deplacer(c, parent, Some(i))?;
        self.regle(c, css! {
            "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-height" => 0, "min-width" => 0, "align-self" => "stretch",
            "flex-direction" => "column",
        })?;
        self.t().deplacer(r, c, None)
    }

    /// grand tableau : les titres sont posés à part, décalés de la largeur de notre colonne
    fn d_titres_gauche(&mut self, tableau: i64) -> Result<()> {
        let t = self.t();
        let quoi = || absent("titres du grand tableau");
        let parent = t.parent_de(tableau).ok_or_else(quoi)?;
        let l = t.enfants(parent);
        let rangee = l.iter().position(|x| *x == tableau).and_then(|i| i.checked_sub(1)).map(|i| l[i]);
        let rangee = rangee.filter(|r| t.enfants(*r).len() == 4).ok_or_else(quoi)?;
        let b = self.boite(rangee, "UIPickerRangCale", css! { "width" => pct(PART_SAISON), "flex-shrink" => 0 })?;
        self.t().deplacer(b, rangee, Some(0))
    }

    fn d_titres_droite(&mut self) -> Result<()> {
        let mut r = self.p.cherche(None, "titres du grand tableau", |t, r| t.template_alias(r) == TITRES)?;
        let gauche = crate::styles::propriete("left").map(|x| x.0);
        let decale = |o: &Ouvert, r: i64| -> Result<bool> {
            Ok(regle_de(o, r)?.iter().any(|x| {
                Some(x.0) == gauche && x.2.first().and_then(|v| v.1.get("value")).and_then(Value::as_f64) == Some(TITRES_GAUCHE)
            }))
        };
        while !decale(&self.p.o, r)? {
            r = self.t().parent_de(r).ok_or_else(|| absent("place des titres du grand tableau"))?;
        }
        let avant = self.t().elem(r).and_then(|e| e.get("m_RuleIndex")).and_then(Value::as_i64).unwrap_or(-1);
        ajouter_classes(self.t(), r, &[&format!("{MARQUE}r{avant}")]);
        self.p.style(r, css! { "margin-left" => pct(PART_SAISON) })
    }

    /// Équipe et ligue : la place du club de la page, en haut à droite de chaque carte de la ligue
    fn d_places_ligue(&mut self) -> Result<()> {
        let quoi = || absent("cartes de la ligue");
        let t = self.t();
        let l: Vec<i64> = t.parcours(None).into_iter().filter(|&r| {
            typ(t, r) == "StreamedObjectList" && t.sd(r).and_then(|d| va(d, &["RowTemplate", "m_AssetGUID"])).and_then(Value::as_str) == Some(LIGUE_LIGNES)
        }).collect();
        if l.is_empty() {
            return Err(quoi());
        }
        for r in l {
            let t = self.t();
            let v = t.parent_de(r).ok_or_else(quoi)?;
            let vars = t.sd(v).and_then(|d| d.get("ValueVariables")).and_then(Value::as_list).and_then(<[Value]>::first);
            let donnee = vars.and_then(|x| va(x, &["m_scopeValue", "m_serializedData"])).and_then(Value::as_str).unwrap_or("");
            // …"m_value":[53]…
            let stat = donnee.split_once("\"m_value\":[").and_then(|x| x.1.split_once(']')).and_then(|x| x.0.parse::<i64>().ok()).ok_or_else(quoi)?;
            let carte = t.parent_de(v).ok_or_else(quoi)?;
            let css = css! { "position" => "absolute", "right" => 8, "top" => 14, "width" => LARGE + 22.0, "height" => 22 };
            let b = self.boite(carte, "UIPickerRangClub", css)?;
            // sans `stage` (-1 = toute la compétition), comp.TeamStats reste vide
            let vars = [("type", format!("Int|{stat}|")), ("stage", "Int|-1|".into()), (SENS, format!("Int|{}|", sens_club(stat) as i32))];
            let s = self.variables(b, &vars)?;
            let css = css! { "position" => "absolute", "left" => 0, "top" => 0, "width" => 1, "height" => 0 };
            self.liste(s, "comp.TeamStats.Teams", CLUB.1, css)?;
        }
        Ok(())
    }

    fn d_page(&mut self, modele: &str) -> Result<()> {
        let quoi = || absent(format!("{modele} : page de l'app"));
        let tete = self.t().racine().and_then(|h| self.p.o.t.enfants(h).first().copied()).ok_or_else(quoi)?;
        let avant = tailles_feuille(&self.p.o, FEUILLE_AVANT);
        self.marquer(tete);
        ajouter_classes(self.t(), tete, &[&avant]);
        for (r, l) in tableaux(&self.p.o.t)? {
            let nom = self.t().nom(r);
            poser_colonnes(self.t(), r, &colonnes_voulues(&nom, &l).unwrap_or(l))?;
            let Some((genre, stat)) = genre_comp(&nom) else { continue };
            if genre == "saison" {
                self.d_titres_gauche(r)?;
            }
            if genre != "suite" && genre != "tuile" {
                self.d_compteur(r, genre, stat)?;
            }
        }
        if modele == PAGES[5] {
            self.d_titres_droite()?;
        }
        if modele == PAGES[0] {
            self.d_places_ligue()?;
        }
        Ok(())
    }
}

const FEUILLE_AVANT: &str = "uipicker-rang-feuille-";

/// tout ce qui est à nous ; vrai si quelque chose a été enlevé
fn defaire(o: &mut Ouvert) -> Result<bool> {
    if !a_nous(&o.t) {
        return Ok(false);
    }
    let t = &mut o.t;
    for r in t.parcours(None).into_iter().filter(|&r| t.nom(r).starts_with(PREFIXE)).collect::<Vec<_>>() {
        if !existe(t, r) {
            continue;
        }
        if t.nom(r) == COMPTE {
            let mut dedans = r;
            while t.nom(dedans) == COMPTE {
                dedans = *t.enfants(dedans).first().ok_or_else(|| absent("tableau de la page Data"))?;
            }
            let p = t.parent_de(r).ok_or_else(|| absent("tableau de la page Data"))?;
            let i = index_de(t, p, r);
            t.deplacer(dedans, p, Some(i))?;
        }
        t.retirer(r);
    }
    for (r, l) in tableaux(t)? {
        poser_colonnes(t, r, &liste_app(&l))?;
    }
    let mut tailles = None;
    for r in t.parcours(None) {
        for c in t.classes(r).iter().filter_map(|c| c.strip_prefix(MARQUE)) {
            if let Some(l) = lire_tailles(c, "feuille-") {
                tailles = Some(l);
            } else if let (Some(i), Some(e)) = (c.strip_prefix('r').and_then(|n| n.parse().ok()), t.elem_mut(r)) {
                e.set("m_RuleIndex", Value::Int(i));
            }
        }
        garder_classes(t, r, |c| !c.starts_with(MARQUE));
    }
    if let Some(l) = tailles {
        rendre_feuille(o, &l);
    }
    Ok(true)
}

// ------------------------------------------------------------------------------------------------- pose des modèles
pub(super) fn installer(c: &Contexte, src: &Sources) -> Result<Partie> {
    let (mut msgs, mut ecrits) = (Vec::new(), Vec::new());
    // [équipe, compétition] : l'app a écrit la page
    let mut la = [false; 2];
    for (k, page) in PAGES.iter().enumerate() {
        let mut o = c.actuel(page)?;
        saison::defaire(&mut o)?;
        let posee = !tableaux(&o.t)?.is_empty();
        if k % 3 == 0 {
            la[k / 3] = posee;
        } else if la[k / 3] != posee {
            return Err(absent(format!("{page} : tableaux de la page Data")));
        }
        if posee {
            defaire(&mut o)?;
            let mut d = Dessin::new(c, src, o);
            d.d_page(page)?;
            if *page == saison::PAGE && c.mod_stats {
                d.sa_page()?;
            }
            ecrits.extend(ecrire(d.p.o, None)?);
        }
    }
    let mut gabarit = |modele: &str, faire: &dyn Fn(&mut Dessin) -> Result<()>| -> Result<()> {
        let mut d = Dessin::new(c, src, c.original(modele, &a_nous)?);
        faire(&mut d)?;
        ecrits.extend(ecrire(d.p.o, None)?);
        Ok(())
    };
    if la[0] || la[1] {
        gabarit(RANG.0, &|d| d.d_cellule(false))?;
        msgs.push(format!("rang : {} pages Data", la.iter().filter(|x| **x).count()));
    }
    if la[0] {
        gabarit(CLUB.0, &|d| d.d_club())?;
    }
    if la[1] {
        gabarit(CENT.0, &|d| d.d_cellule(true))?;
        for (modele, de) in COURTS {
            gabarit(modele, &|d| d.d_courte(de))?;
        }
    }
    let inutiles: Vec<&str> =
        GABARITS.iter().copied().filter(|m| if *m == RANG.0 { !la[0] && !la[1] } else { !la[usize::from(*m != CLUB.0)] }).collect();
    let (m, e) = retirer(c, &[], &inutiles)?;
    msgs.extend(m);
    ecrits.extend(e);
    Ok((msgs, ecrits))
}

pub(super) fn retirer(c: &Contexte, pages: &[&str], gabarits: &[&str]) -> Result<Partie> {
    let (_, mut msgs, mut ecrits) = c.remettre(gabarits, &a_nous)?;
    for page in pages {
        let Some(mut o) = c.l.ouvrir(page, false)? else { continue };
        if saison::defaire(&mut o)? | defaire(&mut o)? {
            ecrits.extend(ecrire(o, None)?);
            msgs.push(format!("{page} : rangs retirés"));
        }
    }
    Ok((msgs, ecrits))
}

// ------------------------------------------------------------------------------------------------- objets partagés
/// copie de la colonne « 1er, 2e… » de FM : notre cellule, d'où viennent la place, le total, le sens et la valeur classée
fn une(nth: &Value, ident: &str, large: f64, guid: &str, [rang, total, sens, valeur]: [&str; 4]) -> Result<Value> {
    let mut c = nth.clone();
    c.set("m_id", Value::from(format!("{MARQUE}{ident}")));
    c.set("m_defaultWidth", Value::Float(large));
    c.set("m_minimumWidth", Value::Float(large));
    poser_comme(&mut c, "m_allowWidthAutoResizing", 1);
    poser_guid(&mut c, guid);
    let lien = c.get("m_valueBindings").and_then(Value::as_list).and_then(<[Value]>::first).cloned().ok_or_else(|| absent("colonne « 1er, 2e… » de FM"))?;
    let l = [("rang", rang), ("total", total), ("sens", sens), ("valeur", valeur)].map(|(de, vers)| {
        let mut l = lien.clone();
        l.set("from", Value::from(de));
        l.set("to", mapv(vec![("m_path", Value::from(vers))]));
        l
    });
    c.set("m_valueBindings", Value::List(l.to_vec()));
    Ok(c)
}

fn poser_guid(c: &mut Value, guid: &str) {
    poser(c, &["m_uxmlRef", "m_AssetGUID"], Value::from(guid));
}

/// colonne de l'app, plus ou moins large
fn copie(c: &Value, ident: &str, large: f64, guid: Option<&str>) -> Value {
    let mut c = c.clone();
    c.set("m_id", Value::from(format!("{MARQUE}{ident}")));
    c.set("m_defaultWidth", Value::Float(large));
    c.set("m_minimumWidth", Value::Float(large));
    if let Some(g) = guid {
        poser_guid(&mut c, g);
    }
    c
}

/// nos colonnes d'une fabrique, d'après celles de l'app ; vide si la page Data n'est pas posée
fn nos_colonnes(nth: &Value, base: &[Value], fabrique: &str) -> Result<Vec<Value>> {
    let de = |id: &str| base.iter().find(|c| txt(c, "m_id") == id);
    let mut l = Vec::new();
    match fabrique {
        "CompetitionSiteTeamStatsTableFactory" => {
            if de("uipicker-datac-valeur").is_some() {
                for s in [Gris, Plus, Moins] {
                    let lu = ["binding.position.propertyvalue", "comp.NumberOfTeams", s.donnee(), "const.One"];
                    l.push(une(nth, &format!("clubs-{}", s.nom()), LARGE, RANG.1, lu)?);
                }
            }
        }
        "CompetitionSitePlayerStatsTableFactory" => {
            let (Some(nom), Some(tuile)) = (de(NOM_COMP), de(TUILE_COMP)) else { return Ok(l) };
            for (ident, s, valeur) in [
                ("gris", Gris, "const.One"),
                ("plus", Plus, "const.One"),
                ("moins", Moins, "const.One"),
                ("plus-serre", Plus, "const.One"),
                ("moins-serre", Moins, "const.One"),
                ("valeur", Plus, "binding.StatValueSortOrder"),
                // leur tableau contient aussi des joueurs à 0 but / 0 passe, hors du total : pas de place
                ("buteurs", Plus, "binding.ContextStatValue2SortOrder"),
                ("decisifs", Plus, "binding.ContextStatValue1SortOrder"),
            ] {
                l.push(une(nth, &format!("joueurs-{ident}"), LARGE_COMP, CENT.1, ["index", TOTAL, s.donnee(), valeur])?);
            }
            let mut larges = NOMS_COURTS.map(|x| x.1).to_vec();
            larges.sort_unstable();
            larges.dedup();
            l.extend(larges.iter().map(|n| copie(nom, &format!("nom-{n}"), *n as f64, Some(NOM_COURT.1))));
            l.push(copie(tuile, "tuile", TUILE_LARGE, Some(TUILE_COURTE.1)));
        }
        _ => {
            let Some(nom) = de(NOM_EQUIPE) else { return Ok(l) };
            let mut place = |ident: &str, s: Sens, valeur: &str| -> Result<()> {
                l.push(une(nth, ident, LARGE, RANG.1, ["index", "team.PlayerCount", s.donnee(), valeur])?);
                Ok(())
            };
            place("effectif-gris", Gris, "const.One")?;
            for c in base {
                let id = txt(c, "m_id");
                let Some(stat) = id.strip_prefix(COL_VALEUR).filter(|s| !SANS_SENS.contains(s) && !SANS_PLACE.contains(s)) else { continue };
                let liens = c.get("m_valueBindings").and_then(Value::as_list).unwrap_or(&[]);
                let nombre = liens.iter().find(|v| txt(v, "from") == "binding").and_then(|v| va(v, &["to", "m_path"])).and_then(Value::as_str);
                let nombre = nombre.ok_or_else(|| absent(format!("donnée de la colonne {id}")))?;
                place(&format!("effectif-{stat}"), sens_joueurs(stat, false), if stat == PEUT_BAISSER { "const.One" } else { nombre })?;
            }
            l.push(copie(nom, "nom", NOM_LARGE - LARGE, None));
        }
    }
    Ok(l)
}

pub(super) fn colonnes(a: &mut Atelier, retirer: bool) -> Result<bool> {
    let nth = objet(a, "PlayerTableFactory")?.1;
    let nth = nth.get("m_rowData").and_then(Value::as_list).and_then(|l| l.iter().find(|c| txt(c, "m_id") == "index-nth"));
    let nth = nth.cloned().ok_or_else(|| absent("colonne « 1er, 2e… » de FM"))?;
    let mut change = false;
    for nom in ["PlayerTableFactory", "CompetitionSiteTeamStatsTableFactory", "CompetitionSitePlayerStatsTableFactory"] {
        let (pid, avant) = objet(a, nom)?;
        let mut tt = avant.clone();
        let l = liste_mut(&mut tt, &["m_rowData"])?;
        l.retain(|c| !txt(c, "m_id").starts_with(MARQUE));
        if !retirer {
            let nos = nos_colonnes(&nth, l, nom)?;
            l.extend(nos);
        }
        change |= poser_objet(a, pid, &avant, tt);
    }
    Ok(change)
}

/// onglet Joueurs de l'équipe : la place (dans le tri choisi) après le nom, dans toutes les vues de l'app
pub(super) fn vues(a: &mut Atelier, retirer: bool) -> Result<bool> {
    let mut change = false;
    for pid in a.paths() {
        if !a.brut(pid).is_some_and(|b| contient(b, COL_JOUEUR)) {
            continue;
        }
        let avant = a.lire(pid)?;
        let mut tt = avant.clone();
        let Some(l) = va_mut(&mut tt, &["m_tableView", "m_tableConfig"]).and_then(Value::as_list_mut) else { continue };
        l.retain(|c| !txt(c, "m_columnID").starts_with(MARQUE));
        if let Some(i) = l.iter().position(|c| txt(c, "m_columnID") == COL_JOUEUR).filter(|_| !retirer) {
            let mut c = l[i].clone();
            c.set("m_columnID", Value::from(colonne_effectif("gris")));
            poser(&mut c, &["m_columnMetadata", "m_widthOverride"], Value::Float(LARGE));
            l.insert(i + 1, c);
        }
        change |= poser_objet(a, pid, &avant, tt);
    }
    Ok(change)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_pastille_reste_dans_une_couleur() {
        for total in 2..700 {
            for (fin, _) in &COULEURS[..4] {
                let x = fin * f64::from(total) + VISEE;
                assert!((x - x.round()).abs() * PAS >= PASTILLE / 2.0 - 1e-6, "{total} {fin}");
            }
        }
    }

    #[test]
    fn colonnes_posees_puis_rendues() {
        let l = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        for (nom, app, nous) in [
            ("UIPickerDataEquipe-finition", vec![NOM_EQUIPE, "a", "b"], vec!["uipicker-rang-nom", "uipicker-rang-effectif-gris", "a", "b"]),
            ("UIPickerDataEquipe-cartes-goals", vec![NOM_EQUIPE, "a"], vec![NOM_EQUIPE, "uipicker-rang-effectif-goals", "a"]),
            ("UIPickerDataEquipe-cartes-age", vec![NOM_EQUIPE, "a"], vec![NOM_EQUIPE, "uipicker-rang-effectif-gris", "a"]),
            ("UIPickerDataEquipe-suite-injury-risk-level-icon-text", vec![NOM_EQUIPE, "a"], vec![NOM_EQUIPE, "a"]),
            ("UIPickerDataComp-equipes24", vec!["position", "x"], vec!["uipicker-rang-clubs-moins", "x"]),
            ("UIPickerDataComp-ici-tuile-goals", vec![TUILE_COMP, "x"], vec!["uipicker-rang-tuile", "x"]),
            ("UIPickerDataComp-ici-notes2", vec![NOM_COMP, "x"], vec!["uipicker-rang-nom-215", "uipicker-rang-joueurs-valeur", "x"]),
            ("UIPickerDataComp-ici-saison-yellow-cards", vec!["s"], vec!["uipicker-rang-joueurs-moins", "s"]),
            ("UIPickerDataComp-ici-saison-stats-conceded", vec!["s"], vec!["uipicker-rang-joueurs-plus", "s"]),
            ("UIPickerDataComp-ici-croqueurs", vec![NOM_COMP, "x"], vec!["uipicker-rang-nom-170", "uipicker-rang-joueurs-moins-serre", "x"]),
        ] {
            let (app, nous) = (l(&app), l(&nous));
            assert_eq!(colonnes_voulues(nom, &app).unwrap(), nous, "{nom}");
            assert_eq!(liste_app(&nous), app, "{nom}");
        }
        assert!(colonnes_voulues("AutreTableau", &[]).is_none());
    }
}
