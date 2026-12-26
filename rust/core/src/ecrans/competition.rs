//! Compétition > Vue d'ensemble (essai Python essai_competition v10, validé en jeu), sur les morceaux de `competition_vue` :
//! - Championnat : [classement de FM un peu aéré ; matchs] | [stars ; équipe de la semaine ; récompenses] | [transferts de FM,
//!   les plus gros en 3e onglet ; réputation].
//! - Coupe commencée (avant : l'écran de FM) : [tableau final, phase en cours ou page Phases de FM ; récompenses ; stars ;
//!   records] | [actualités].
//! - En-tête de toutes les pages de compétition : logo, nom | trophée, tenant | chiffres ; frise. Plus haut que les 185 px de
//!   FM, il déborde dans le vide laissé au-dessus des tuiles.
//! Clic : une carte ouvre la page de sa stat (événement de FM), un nom ouvre la fiche du joueur.
//! Une page par taille d'affichage ; Grand et Moyen = page plus grande que la place, puis réduite.

use super::data_equipe::{pl, sp, GRIS_LIGNE};
use super::dynamique::{origine, poser_si};
use super::portail::{
    fixer_stat, mettre, nommer, px, regle, texte_inclus, Taille, Top, CLUB_CELLULE, GAUCHE_A_DROITE,
};
use super::prets::RAPPORT;
use super::*;
use crate::club_page_bas::muter_arguments;
use crate::competition_vue as vue;
use crate::hierarchie::OP_SUP;
use crate::salle_trophees as st;
use crate::staff::{path_arg, variable};
use crate::uiargs::{build_args, parse_args};

// ------------------------------------------------------------------------------------------------- réglages
const VERSION: i64 = 34;
/// px
const ECART: f64 = 12.0;
const MARGE: f64 = 12.0;
/// largeur : classement | centre | droite
const PARTS: [f64; 3] = [28.0, 47.0, 25.0];
/// px, une ligne du classement (20 chez FM) : Grand, Moyen, Petit ; puis titre, en-têtes, légende et marges
const LIGNES: [f64; 3] = [22.0, 24.0, 26.0];
const HORS_LIGNES: f64 = 122.0;
/// rangées de grille exigées par la page dans une grande fenêtre (8 chez FM ; en Grand il n'y a la place que de 7)
const RANGEES: i64 = 6;
/// FM s'arrêtait à 24 équipes
const LIGNES_LUES: i32 = 60;
/// nombre d'équipes : la tuile est à la hauteur du palier ; au-delà de 24 elle défile
const PALIERS: [i32; 3] = [18, 20, 24];
/// numéros des stats de FM
const STARS: [i64; 4] = [2, 5, 27, 12];
const PETITES: [i64; 6] = [46, 23, 13, 62, 63, 20];
const EQUIPES: [i64; 9] = [5, 15, 28, 54, 55, 24, 25, 41, 16];
/// une star et ses suivants (3 joueurs en tout) ; modèle d'une star
const RANGS: i32 = 3;
const CARTE: Taille = Taille {
    op: OP_INF_EGAL, mode: 2, haut: 164.0, portrait: 104.0, chiffre: 38.0, nom: 17.0, ligne: 40.0, photo: 32.0, nom_ligne: 14.0,
    chemin: "binding.InitialSurname",
};
/// px : petite stat, sa photo, son titre
const PETITE: f64 = 52.0;
const PHOTO_PETITE: f64 = 40.0;
const TITRE_PETITE: f64 = 12.0;
/// px, un match ; nombre lu
const MATCH: f64 = 35.0;
const MATCHS_LUS: i32 = 12;
/// px, une ligne
const TRANSFERT: f64 = 94.0;
const REPUTATION: f64 = 37.0;
/// récompenses (Grand, Moyen, Petit) : jusqu'à ce nombre grandes cartes, puis petites, qui se partagent la place ; au-delà la
/// liste défile (RECOMPENSE px par ligne)
const RECOMPENSES: [[i32; 2]; 3] = [[2, 4], [4, 6], [4, 6]];
const CL_PRIX: &str = "uipicker-competition-prix-v10";
const PRIX_MIN: f64 = 58.0;
const PRIX_MAX: f64 = 270.0;
const LAUREATS: i32 = 30;
const RECOMPENSE: f64 = 70.0;
/// px : tout l'en-tête (les tuiles commencent 228 px sous son bord), sa frise, une case de la frise (156 chez FM), le trophée
const ENTETE_HAUT: f64 = 218.0;
const FRISE: f64 = 84.0;
const FRISE_CASE: f64 = 188.0;
const TROPHEE: f64 = 124.0;
/// opacité à gauche, à droite
const COULEUR_ENTETE: (f64, f64) = (0.7, 0.0);
const FOND_FRISE: [f64; 4] = [0.02, 0.035, 0.055, 0.42];
const SOUS_CASE: [f64; 4] = [1.0, 1.0, 1.0, 0.05];

// ------------------------------------------------------------------------------------------------- FM
type Modl = (&'static str, &'static str);
const ENTETE: &str = "CompetitionSiteHeader";
/// modèles de FM que rien ne cite, réécrits
const STAR: Modl = ("NationalTeamSiteMatchesCard", "57e12de7c59919749b783d4b0f7cf044");
const SUITE: Modl = ("NationalTeamSiteStaffCard", "f4102a33c8feefc429b235634f0abbae");
const MINI: Modl = ("NationalTeamSiteNewsCard", "8921d1eb676c133499dbf6f2c89653a8");
const PRIX: Modl = ("NationalTeamSiteAboutTheNationalTeamCard", "ca5e38ed7b05a944aa6ea7ead9795b52");
const GRAND: Modl = ("NationalTeamSiteFacilitiesCard", "810200040fec2e84ea7f8aa78e06dd85");
/// pris par l'essai avant la v5
const ANCIEN: &str = "NationalTeamSiteCompetitionsCard";
pub(crate) const PREFIXE: &str = "UIPickerCompetition";
const BLOC_TABLE: &str = "CompetitionResultsAndTableBlock";
const TABLE: &str = "CompetitionsLeagueTableStagesTile_4x7_Template";
/// #BindingTypes : liste de stats, une ligne par `type`
const STATS_EQUIPE: &str = "CompetitionSiteTeamStatsTile_Nx8";
/// CompLeagueTeamStatsList : titre et premières équipes
const LIGNE_EQUIPE: &str = "ba388aefb54f33e44b795b804842bb16";
/// tableau à élimination de FM
const ARBRE: &str = "CompetitionStatesLeagueTableStages";
/// leur titre ouvre la page de la stat
const STAT_JOUEURS: &str = "CompLeaguePlayerStatsList";
const STAT_EQUIPES: &str = "CompLeagueTeamStatsList";
const PAGE_STAT: &str = "startingType";
/// bouton de FM vers la page d'une récompense
const PRIX_FM: &str = "comp.LatestTeamOfTheWeekAwardData";
const INFO_STAFF: Modl = ("NonPlayerReportPreviewTooltip", "435b45f976d924542ba614581a0191d1");
const LIGNE_PRIX: &str = "CompAwardWinnerRow";
/// page « Phases » de FM : ses variables, son contenu
const PAGE_PHASES: &str = "CompetitionStagesCard";
const PHASES: &str = "StagesBlock";
/// les deux équipes d'une case du tableau final
const EQUIPES_CASE: &str = "CompetitionStatesLeagueTableStagesTreeTeams";
const T_PRIX: i64 = 1145176064;
const T_ANNEE: i64 = 1513318467;
const EQUIPE: i64 = 1145176088;
const CLUB: i64 = 1145176067;
const VALEUR: [&str; 4] = ["heading-md", "global-text-primary", "content-no-wrap", "content-ellipsis"];
pub const BUNDLES: &[&str] = &["ui-tileslayouts_assets_all.bundle"];

fn stretch() -> Css {
    css! { "align-self" => "stretch" }
}

fn souple_plein() -> Css {
    fus(sp(), stretch())
}

fn ligne_souple() -> Css {
    fus(souple_plein(), css! { "flex-direction" => "row" })
}

/// boutons d'onglets, à droite du titre de la tuile
fn boutons() -> Css {
    css! { "position" => "absolute", "top" => -34, "right" => 0, "height" => 28, "align-items" => "center" }
}

fn neutre(t: &mut Modele, r: i64) {
    nommer(t, r, "");
    fixer_classes(t, r, &[]);
}

/// px de la rangée des stars, puis de leur tuile
fn haut_star() -> f64 {
    CARTE.haut + CARTE.ligne * f64::from(RANGS - 1)
}

fn haut_stars() -> f64 {
    haut_star() + 2.0 * (PETITE + ECART) + 2.0 * MARGE + 38.0
}

/// même événement, un chemin remplacé : longueurs du texte (entier, octet) et du tout refaites
fn autre_chemin(mut ev: Value, avant: &str, apres: &str) -> Result<Value> {
    let forme = || absent("forme du bouton des récompenses");
    let o = ev.get("m_bytes").and_then(octets).ok_or_else(forme)?;
    let texte = |x: &str| {
        let mut v = (x.len() as i32 + 3).to_le_bytes().to_vec();
        v.extend([1, 1, x.len() as u8]);
        v.extend(x.as_bytes());
        v
    };
    let cherche = texte(avant);
    let i = o.windows(cherche.len()).position(|w| w == cherche).filter(|i| *i >= 9).ok_or_else(forme)?;
    if o[5..9] != (o.len() as i32 - 9).to_le_bytes() {
        return Err(forme());
    }
    let corps = [&o[9..i], &texte(apres), &o[i + cherche.len()..]].concat();
    let neuf = [&o[..5], &(corps.len() as i32).to_le_bytes(), &corps].concat();
    ev.set("m_bytes", liste_octets(&neuf));
    Ok(ev)
}

impl P<'_> {
    // ---------- briques
    fn k_sous(&self, racine: i64, quoi: &str, pred: impl Fn(&Modele, i64) -> bool) -> Result<i64> {
        self.cherche(Some(racine), quoi, pred)
    }

    fn k_bloc(&mut self, parent: i64, titre: Option<(&str, &str)>, css: Css) -> Result<i64> {
        let base = fus(sp(), css! { "margin-bottom" => 0, "padding" => MARGE, "overflow" => "hidden" });
        let tu = self.tuile(parent, fus(base, css))?;
        if let Some((fr, en)) = titre {
            let x = self.tx(fr, en);
            self.texte_fixe(&x, tu, &STYLE_TITRE, css! { "margin-bottom" => 8, "flex-shrink" => 0 })?;
        }
        Ok(tu)
    }

    fn k_variables(&mut self, parent: i64, valeurs: &[(&str, &str)], css: Css) -> Result<i64> {
        let v = self.nomme(STATS_EQUIPE, "BindingTypes", parent, vec![])?;
        vider(&mut self.o.t, v);
        neutre(&mut self.o.t, v);
        sd_set(&mut self.o.t, v, "ValueVariables", Value::List(valeurs.iter().map(|(n, x)| variable(n, x)).collect()));
        self.style(v, css)?;
        Ok(v)
    }

    /// le modèle `guid` avec `type` = la stat n° `numero`
    fn k_stat(&mut self, parent: i64, numero: i64, guid: &str, css: Css) -> Result<()> {
        let v = self.nomme(STATS_EQUIPE, "BindingTypes", parent, vec![])?;
        vider(&mut self.o.t, v);
        neutre(&mut self.o.t, v);
        fixer_stat(&mut self.o.t, v, numero)?;
        self.style(v, css)?;
        let li = self.copier(STATS_EQUIPE, "liste de stats", v, vec![], |t, r| typ(t, r) == "StreamedObjectList")?;
        fixer_classes(&mut self.o.t, li, &[]);
        self.style(li, souple_plein())?;
        super::portail::sans_defiler(&mut self.o.t, li, guid, 1, false);
        Ok(())
    }

    /// liste de FM (la première de `modele` qui lit `chemin`) ; vers : lit ce chemin à la place
    fn k_liste(&mut self, parent: i64, modele: &str, chemin: &str, vers: Option<&str>, combien: i32, hauteur: f64) -> Result<i64> {
        let li = self.copier(modele, &format!("liste {chemin}"), parent, vec![], |t, r| {
            typ(t, r) == "StreamedObjectList" && t.sd(r).and_then(|d| d.get("Binding")).is_some_and(|b| contient(&args_liaison(b), chemin))
        })?;
        self.k_entier(li, combien, true)?;
        if let Some(x) = vers {
            let f = self.o.t.sd_mut(li).and_then(|d| va_mut(d, &["Binding", "m_visualFunction"])).ok_or_else(|| absent(chemin))?;
            *f = path_arg(f, x)?;
        }
        fixer_classes(&mut self.o.t, li, &[]);
        self.style(li, souple_plein())?;
        for (k, v) in [("DynamicElements", 0), ("SetIgnorePickingMode", 0), ("VerticalScrollerVisibility", 0), ("HorizontalScrollerVisibility", 2)] {
            mettre(&mut self.o.t, li, k, Value::Int(v));
        }
        mettre(&mut self.o.t, li, "FixedElementSize", Value::Float(hauteur));
        Ok(li)
    }

    /// nombre d'éléments lus : l'entier de la liaison de `r` ; dernier : FM y met (début, combien)
    fn k_entier(&mut self, r: i64, combien: i32, dernier: bool) -> Result<()> {
        let quoi = || absent("nombre d'éléments de la liste");
        let f = self.o.t.sd_mut(r).and_then(|d| va_mut(d, &["Binding", "m_visualFunction"])).ok_or_else(quoi)?;
        let mut args = arguments_de(f)?;
        let mut ou = Vec::new();
        for (i, a) in args.iter().enumerate() {
            if arg_type(a)?.0.ends_with("Int32VisualArg") {
                ou.push(i);
            }
        }
        let i = *ou.last().filter(|_| dernier || ou.len() == 1).ok_or_else(quoi)?;
        args[i] = valeur(&args[i], &combien.to_le_bytes())?;
        poser_arguments(f, &args);
        Ok(())
    }

    /// la case ouvre une page ; le bouton passe derrière le contenu, qui garde ses propres clics
    fn k_clic(&mut self, case: i64, nom: &str, ev: Value) -> Result<()> {
        let b = bouton_plein(&mut self.o, self.src, case, &format!("{PREFIXE}{nom}"), ev)?;
        self.o.t.deplacer(b, case, Some(0))
    }

    fn k_page_stat(&self, modele: &str) -> Result<Value> {
        self.vers_ecran(modele, PAGE_STAT)
    }

    // ---------- classement
    /// classement (ou matchs de la phase) de FM, ses modèles recopiés pour changer la hauteur des lignes ; tableau : le tableau
    /// final à la place, quand la phase en a un
    fn k_phase(&mut self, parent: i64, haut: f64, tableau: bool) -> Result<()> {
        let est_bloc = |t: &Modele, r: i64| typ(t, r) == "ComponentElement";
        let b = self.copier(BLOC_TABLE, "bloc du classement", parent, souple_plein(), est_bloc)?;
        let inst = self.k_sous(b, TABLE, |t, r| t.template_alias(r) == TABLE)?;
        let mut dedans = self.o.t.parent_de(inst).ok_or_else(|| absent(TABLE))?;
        self.o.t.retirer(inst);
        if tableau {
            let v = self.nomme(ARBRE, "has-Data", dedans, souple_plein())?;
            let lignes = self.du_nom(Some(v), "CupTreeRows")?;
            self.style(lignes, sp())?;
            for r in self.o.t.parcours(Some(v)) {
                if typ(&self.o.t, r) == "StreamedObjectList" {
                    mettre(&mut self.o.t, r, "SetIgnorePickingMode", Value::Int(0));
                    mettre(&mut self.o.t, r, "VerticalScrollerVisibility", Value::Int(0));
                }
            }
            dedans = self.nomme(ARBRE, "no-Data", dedans, souple_plein())?;
            vider(&mut self.o.t, dedans);
        }
        let c = self.copier(TABLE, "classement", dedans, souple_plein(), est_bloc)?;
        let table = self.k_sous(c, "tableau du classement", |t, r| typ(t, r) == "StreamedTable")?;
        self.k_entier(table, LIGNES_LUES, false)?;
        mettre(&mut self.o.t, table, "FixedElementSize", Value::Float(haut));
        for (k, v) in [("SetIgnorePickingMode", 0), ("VerticalScrollerVisibility", 0), ("HorizontalScrollerVisibility", 2)] {
            mettre(&mut self.o.t, table, k, Value::Int(v));
        }
        // championnat à plusieurs groupes : un tableau par groupe, l'un sous l'autre
        let groupes = self.k_sous(c, "liste des groupes", |t, r| {
            typ(t, r) == "StreamedObjectList" && t.liaison(r, "Binding").as_deref() == Some("Stage.Stages")
        })?;
        for k in ["SetIgnorePickingMode", "VerticalScrollerVisibility"] {
            mettre(&mut self.o.t, groupes, k, Value::Int(0));
        }
        Ok(())
    }

    /// une tuile par palier (nombre d'équipes), à la hauteur de ses lignes ; une seule est visible
    fn k_classement(&mut self, parent: i64, lien: i64, mode: usize) -> Result<()> {
        let bornes = [(None, Some(PALIERS[0])), (Some(PALIERS[0]), Some(PALIERS[1])), (Some(PALIERS[1]), None)];
        for ((plus_de, au_plus), n) in bornes.into_iter().zip(PALIERS) {
            let haut = f64::from(n) * LIGNES[mode] + HORS_LIGNES;
            let mut v = parent;
            for (op, borne) in [(OP_SUP, plus_de), (OP_INF_EGAL, au_plus)] {
                if let Some(b) = borne {
                    v = self.si_entier(v, "comp.NumberOfTeams", op, b)?;
                    self.style(v, css! { "align-self" => "stretch", "flex-shrink" => 0 })?;
                }
            }
            // hauteur sur la dernière condition seulement : la première reste ouverte au-delà du palier (grand vide au-dessus)
            self.style(v, css! { "height" => haut, "margin-bottom" => ECART })?;
            let tu = self.k_bloc(v, None, vec![])?;
            let x = self.o.t.cloner(lien, tu, None)?; // titre de FM : ouvre la page du classement
            self.style(x, css! { "flex-shrink" => 0 })?;
            self.k_phase(tu, LIGNES[mode], false)?;
        }
        Ok(())
    }

    // ---------- centre
    /// cases, par_rang par rangée ; haut : px d'une rangée, None = elles se partagent la place
    fn k_cases(&mut self, parent: i64, n: usize, par_rang: usize, haut: Option<f64>) -> Result<Vec<i64>> {
        let mut out = Vec::new();
        let mut lg = parent;
        for i in 0..n {
            if i % par_rang == 0 {
                let css = haut.map_or_else(sp, |h| css! { "height" => h, "flex-shrink" => 0 });
                let haut = if i > 0 { ECART } else { 0.0 };
                lg = self.boite(parent, fus(css, css! { "flex-direction" => "row", "align-self" => "stretch", "margin-top" => haut }), &[])?;
            }
            let css = css! {
                "flex-direction" => "column", "align-self" => "stretch", "overflow" => "hidden", "border-radius" => CARTE_ARRONDI,
                "background-color" => SOUS_CASE, "margin-left" => if i % par_rang > 0 { ECART } else { 0.0 },
            };
            out.push(self.boite(lg, fus(sp(), css), &[])?);
        }
        Ok(out)
    }

    fn k_onglets<const N: usize>(&mut self, parent: i64, noms: [(&str, &str); N]) -> Result<[i64; N]> {
        let noms: Vec<String> = noms.iter().map(|(fr, en)| self.tx(fr, en)).collect();
        let b = self.boite(parent, pl(), &[])?;
        self.q_onglets(b, &noms, boutons(), 0.0)?.try_into().map_err(|_| absent("onglets"))
    }

    fn k_stars(&mut self, parent: i64, titre: (&str, &str), css: Css) -> Result<()> {
        let tu = self.k_bloc(parent, Some(titre), css)?;
        let v = self.k_variables(tu, &[("stage", "Int|-1|")], pl())?; // « stage » attendu par les stats de FM
        let [joueurs, equipes] = self.k_onglets(v, [("Joueurs", "Players"), ("Équipes", "Teams")])?;
        for (c, n) in self.k_cases(joueurs, STARS.len(), 4, Some(haut_star()))?.into_iter().zip(STARS) {
            self.k_stat(c, n, STAR.1, pl())?;
        }
        let css = css! { "flex-direction" => "column", "align-self" => "stretch", "flex-shrink" => 0, "margin-top" => ECART };
        let bas = self.boite(joueurs, css, &[])?;
        for (c, n) in self.k_cases(bas, PETITES.len(), 3, Some(PETITE))?.into_iter().zip(PETITES) {
            self.k_stat(c, n, MINI.1, pl())?;
        }
        for (c, n) in self.k_cases(equipes, EQUIPES.len(), 3, None)?.into_iter().zip(EQUIPES) {
            self.k_stat(c, n, LIGNE_EQUIPE, pl())?;
            let v = self.k_variables(c, &[("type", &format!("Int|{n}|"))], vec![])?;
            let v = etendu(&mut self.o, v)?;
            self.o.t.deplacer(v, c, Some(0))?;
            let ev = self.k_page_stat(STAT_EQUIPES)?;
            bouton_plein(&mut self.o, self.src, v, &format!("{PREFIXE}Stat"), ev)?;
        }
        Ok(())
    }

    fn k_matchs(&mut self, parent: i64) -> Result<()> {
        let tu = self.k_bloc(parent, Some(("Matchs", "Matches")), vec![])?;
        // ce que la tuile Matchs de FM donne à ses listes
        let date = "{\"$type\":\"SI.Bindable.DynamicReferenceScopeValue, SI.Bindable\",\"m_data\":[]}";
        let nombre = format!("Int|{MATCHS_LUS}|");
        let v = [("HighlightHumanTeams", "Bool|1|"), ("number", &nombre), ("date", "Null"), ("year", "Null"), ("specificDate", date)];
        let v = self.k_variables(tu, &v, pl())?;
        let pages = self.k_onglets(v, [("Résultats", "Results"), ("À venir", "Upcoming")])?;
        for (page, chemin) in pages.into_iter().zip(["comp.PreviousFixtures", "comp.CurrentFixtures"]) {
            self.k_liste(page, "CompetitionSiteFixturesTile_4x4", "fixtures_list", Some(chemin), MATCHS_LUS, MATCH)?;
        }
        Ok(())
    }

    /// équipe de la semaine, avec son titre de FM (ouvre la page) ; sans équipe, pas de tuile : les récompenses prennent sa place
    fn k_semaine(&mut self, parent: i64, onze: i64) -> Result<()> {
        let titre = self.du_nom(Some(onze), "TeamOfTheWeekTitleVisible")?;
        let v = self.o.t.cloner(titre, parent, None)?;
        vider(&mut self.o.t, v);
        neutre(&mut self.o.t, v);
        self.style(v, fus(souple_plein(), css! { "margin-right" => ECART }))?;
        let tu = self.k_bloc(v, None, stretch())?;
        let o = self.o.t.cloner(onze, tu, None)?;
        nommer(&mut self.o.t, o, "");
        self.style(o, css! { "margin-left" => 0, "align-self" => "stretch" })
    }

    /// SIVisible « la liste a au moins n éléments » (menu des phases de FM)
    fn k_au_moins(&mut self, parent: i64, chemin: &str, n: i32, inverse: bool) -> Result<i64> {
        let v = self.copier(PHASES, "nombre d'éléments", parent, vec![], |t, r| {
            typ(t, r) == "SIVisible" && t.sd(r).and_then(|d| d.get("Binding")).is_some_and(|b| contient(&args_liaison(b), "comp.CreatedStages"))
        })?;
        vider(&mut self.o.t, v);
        neutre(&mut self.o.t, v);
        let forme = || absent("condition sur le nombre d'éléments");
        let f = self.o.t.sd_mut(v).and_then(|d| va_mut(d, &["Binding", "m_visualFunction"])).ok_or_else(forme)?;
        *f = path_arg(f, chemin)?;
        let mut args = arguments_de(f)?;
        if args.len() != 3 || !arg_type(&args[1])?.0.ends_with("Int32VisualArg") || !arg_type(&args[2])?.0.ends_with("BooleanVisualArg") {
            return Err(forme());
        }
        args[1] = valeur(&args[1], &n.to_le_bytes())?;
        args[2] = valeur(&args[2], &[u8::from(inverse)])?;
        poser_arguments(f, &args);
        self.style(v, pl())?;
        Ok(v)
    }

    /// toutes les récompenses de la saison ; s'il n'y en a pas, les derniers lauréats de la compétition
    fn k_recompenses(&mut self, parent: i64, mode: usize, css: Css) -> Result<()> {
        const SAISON: &str = "comp.CurrentAwardList";
        for (fini, titre, chemin) in
            [(false, ("Récompenses", "Awards"), SAISON), (true, ("Derniers lauréats", "Latest winners"), "comp.AwardList")]
        {
            let v = self.k_au_moins(parent, SAISON, 1, fini)?;
            self.style(v, fus(souple_plein(), css.clone()))?;
            let mut v = self.k_bloc(v, Some(titre), stretch())?;
            // cas emboîtés : un seul est ouvert, les autres ne prennent pas de place
            for (n, m) in RECOMPENSES[mode].into_iter().zip([GRAND, PRIX]) {
                let ici = self.k_au_moins(v, chemin, n + 1, true)?;
                self.k_partagee(ici, chemin, m)?;
                v = self.k_au_moins(v, chemin, n + 1, false)?;
            }
            let li = if fini {
                self.k_liste(v, "CompetitionSiteAboutAwardWinnersTile_4x4", chemin, None, LAUREATS, RECOMPENSE)?
            } else {
                self.copier("CompLeagueStatsDetailBlock", "liste des récompenses", v, vec![], |t, r| {
                    typ(t, r) == "StreamedObjectList" && t.liaison(r, "Binding").as_deref() == Some(SAISON)
                })?
            };
            fixer_classes(&mut self.o.t, li, &[]);
            self.style(li, souple_plein())?;
            let t = &mut self.o.t;
            let mut modele = t.sd(li).and_then(|d| d.get("RowTemplate")).cloned().unwrap_or_else(Value::map);
            modele.set("m_AssetGUID", Value::from(PRIX.1));
            mettre(t, li, "RowTemplate", modele);
            mettre(t, li, "FixedElementSize", Value::Float(RECOMPENSE));
            for (k, v) in [("SetIgnorePickingMode", 0), ("VerticalScrollerVisibility", 0), ("HorizontalScrollerVisibility", 2), ("DynamicElements", 0)] {
                mettre(t, li, k, Value::Int(v));
            }
        }
        Ok(())
    }

    /// liste dont les lignes se partagent la hauteur réelle de la tuile, quel que soit l'écran
    fn k_partagee(&mut self, parent: i64, chemin: &str, m: Modl) -> Result<()> {
        let css = css! { "flex-direction" => "column", "flex-wrap" => "nowrap", "align-items" => "stretch", "overflow" => "hidden" };
        let w = self.y_liste_de(parent, chemin, (m.0, m.1, "binding", 0), fus(souple_plein(), css))?;
        poser_classes(&mut self.o.t, w, &[CL_PRIX]);
        brancher_feuille(&mut self.o, w);
        // grandir, rétrécir, base et hauteur mini ; l'élément de la liste est créé par FM : règles sur les enfants
        let part = || vec![(131084, vec![(2, Value::Float(1.0))]), (131085, vec![(2, Value::Float(1.0))]), (131082, vec![px(0.0)]), (131096, vec![px(0.0)])];
        let cl = format!(".{CL_PRIX}");
        let mut premiere = part();
        premiere.push((131094, vec![px(PRIX_MAX)]));
        regle(&mut self.o, &[(&cl, false), ("*", true)], premiere, None, 0)?;
        regle(&mut self.o, &[(&cl, false), ("*", true), ("*", true)], part(), None, 0)
    }

    /// le contenu de la page « Phases » de FM (menus des phases et des saisons, matchs ou classement), sans son menu des
    /// compétitions ; le menu des saisons écrit aussi `isSeasonScheduled` : sans lui, « la compétition débutera le… »
    fn k_phases(&mut self, parent: i64) -> Result<()> {
        let annee = self.k_variables(parent, &[], pl())?; // la saison choisie, remplie par la page de FM
        let v = mapv(vec![
            ("m_type", mapv(vec![("id", Value::Int(T_ANNEE))])),
            ("m_initToNull", Value::Int(0)),
            ("m_name", Value::from("selectedyear_dvp")),
        ]);
        mettre(&mut self.o.t, annee, "ReferenceVariables", Value::List(vec![v]));
        let w = self.copier(PAGE_PHASES, "variables de la page Phases", annee, pl(), |t, r| typ(t, r) == "ComponentElement")?;
        for k in self.o.t.enfants(w) {
            let alias = self.o.t.template_alias(k).to_string();
            if alias.is_empty() {
                continue;
            }
            self.o.t.retirer(k);
            if let Some(us) = self.o.t.document_mut().get_mut("m_Usings").and_then(Value::as_list_mut) {
                us.retain(|u| txt(u, "alias") != alias);
            }
        }
        let b = self.copier(PHASES, "page Phases", w, pl(), |t, r| typ(t, r) == "BindingExpect")?;
        let mut menu = self.k_sous(b, "menu des compétitions", |t, r| typ(t, r) == "ContextShortcutsElement")?;
        loop {
            let p = self.o.t.parent_de(menu).ok_or_else(|| absent("#left-part"))?;
            if self.o.t.nom(p) == "left-part" {
                break;
            }
            menu = p;
        }
        self.o.t.retirer(menu);
        let cartes = self.du_nom(Some(b), "IsCardView")?;
        self.o.t.retirer(cartes);
        let corps = self.du_nom(Some(b), "BodyState")?;
        garder_classes(&mut self.o.t, corps, |c| c != "block-border-only");
        Ok(())
    }

    // ---------- droite
    fn k_mercato(&mut self, parent: i64, transferts: i64) -> Result<()> {
        let tu = self.k_bloc(parent, None, css! { "margin-bottom" => ECART })?;
        let tr = self.o.t.cloner(transferts, tu, None)?;
        nommer(&mut self.o.t, tr, "TransferNews");
        let onglets = self.du_nom(Some(tr), "TabButtons")?;
        let pages = self.du_nom(Some(tr), "TabsContent")?;
        let (&[_, dernier], 2) = (self.o.t.enfants(onglets).as_slice(), self.o.t.enfants(pages).len()) else {
            return Err(absent("onglets des transferts"));
        };
        let b = self.o.t.cloner(dernier, onglets, None)?;
        sd_set(&mut self.o.t, b, "name", Value::from(format!("{PREFIXE}Gros")));
        let x = self.tx("Plus gros transferts", "Biggest transfers");
        texte_inclus(&mut self.o.t, b, &x);
        let page = self.boite(pages, fus(souple_plein(), css! { "margin-top" => 8 }), &[])?;
        self.k_liste(page, "CompetitionSiteInsAndOutsTile_8x4", "comp.TransfersBiggestDealsInWindow", None, 10, TRANSFERT)?;
        self.style(tr, fus(souple_plein(), css! { "width" => pct(100.0), "max-width" => pct(100.0) }))?;
        let css = css! { "flex-grow" => 0, "flex-shrink" => 0, "flex-basis" => 6.0 * REPUTATION + 2.0 * MARGE + 36.0 };
        let tu = self.k_bloc(parent, Some(("Championnats les plus réputés", "Most reputable leagues")), css)?;
        let rm = self.remap(tu, &[("gender", "comp.Gender", 0)], pl())?;
        self.k_liste(rm, "CompetitionAboutRankingsTile_4x4", "comp.Continent.DomesticDivisionsReferenceList", None, 6, REPUTATION)?;
        Ok(())
    }

    // ---------- tout
    /// aiguillage de FM sur l'affichage : une page par taille ; celles du Grand et du Moyen sont réduites
    fn k_pages(&mut self, parent: i64, nom: &str, remplir: impl Fn(&mut Self, i64, usize) -> Result<()>) -> Result<()> {
        let page = self.boite_en(parent, fus(pl(), css! { "overflow" => "hidden" }), &[], "", None)?;
        nommer(&mut self.o.t, page, nom);
        let sw = self.dt_aiguille(page, MODE_AFFICHAGE, &format!("{PREFIXE}Modes"))?;
        for (mode, zoom) in ZOOM.into_iter().enumerate() {
            let b = self.boite(sw, pl(), &[])?;
            let c = if let Some(z) = zoom {
                let c = self.boite(b, vec![], &[])?;
                self.reduire(c, z, z, css! { "flex-direction" => "row" })?;
                self.echelle(c, z, z)?;
                c
            } else {
                self.boite(b, fus(pl(), css! { "flex-direction" => "row" }), &[])?
            };
            remplir(self, c, mode)?;
        }
        Ok(())
    }

    /// le cadre de FM et ses marges retirés : nos tuiles ont les leurs ; rend le cadre et ses classes
    fn k_sans_cadre(&mut self) -> Result<(i64, Vec<String>)> {
        let cadre = self.du_nom(None, "Container")?;
        let siennes: Vec<String> = self.o.t.classes(cadre).into_iter().filter(|c| c.starts_with("siblock")).collect();
        garder_classes(&mut self.o.t, cadre, |c| !c.starts_with("siblock"));
        regles_effets(&mut self.o, cadre, "")?;
        Ok((cadre, siennes))
    }

    fn k_championnat(&mut self, nom: &str) -> Result<()> {
        let rang = self.du_nom(None, "ActiveNoParent")?;
        let table = self.du_nom(Some(rang), "LeagueTable")?;
        let lien = self.k_sous(table, "titre du classement", |t, r| t.template_alias(r) == "title-link")?;
        let visible = self.du_nom(Some(rang), "TransferNewsVisible")?;
        let transferts = self.k_sous(visible, "#TransferNews", |t, r| t.nom(r) == "TransferNews" && typ(t, r) == "VisualElement")?;
        let onze = self.du_nom(Some(rang), vue::ONZE)?;
        let anciens = self.o.t.enfants(rang);
        self.k_sans_cadre()?;
        self.k_pages(rang, nom, |p, c, mode| {
            let gauche = p.colonne(c, fus(souple_plein(), css! { "flex-grow" => PARTS[0], "margin-right" => ECART }))?;
            p.k_classement(gauche, lien, mode)?;
            p.k_matchs(gauche)?;
            let centre = p.colonne(c, fus(souple_plein(), css! { "flex-grow" => PARTS[1] }))?;
            let css = css! { "flex-grow" => 0, "flex-shrink" => 0, "flex-basis" => haut_stars(), "margin-bottom" => ECART };
            p.k_stars(centre, ("Les stars du championnat", "League stars"), css)?;
            let bas = p.boite(centre, ligne_souple(), &[])?;
            p.k_semaine(bas, onze)?;
            p.k_recompenses(bas, mode, vec![])?;
            // comme chez FM, les transferts seulement dans une grande fenêtre
            let v = p.m_si(c, "app.GridBreakpointIsLarge", false, fus(sp(), css! { "flex-grow" => PARTS[2], "margin-left" => ECART }))?;
            let droite = p.colonne(v, souple_plein())?;
            p.k_mercato(droite, transferts)
        })?;
        anciens.into_iter().for_each(|r| self.o.t.retirer(r));
        Ok(())
    }

    fn k_coupe(&mut self, nom: &str) -> Result<()> {
        let (cadre, siennes) = self.k_sans_cadre()?;
        let commencee = self.du_nom(None, "CompHasStarted")?;
        let news = self.du_nom(Some(commencee), "CompNews")?;
        let records = self.du_nom(Some(commencee), vue::RECORDS)?;
        // avant le début : l'écran de FM, dans son cadre
        let contenu = self.o.t.enfants(cadre);
        let avant = self.m_si(cadre, "comp.HasStarted", true, fus(sp(), css! { "flex-direction" => "row" }))?;
        self.o.t.set_classes(avant, siennes);
        for r in contenu {
            self.o.t.deplacer(r, avant, None)?;
        }
        let pendant = self.m_si(cadre, "comp.HasStarted", false, pl())?;
        self.k_pages(pendant, nom, |p, c, mode| {
            let css = css! { "flex-grow" => PARTS[0] + PARTS[1], "margin-right" => ECART };
            let gauche = p.colonne(c, fus(souple_plein(), css))?;
            let haut = p.boite(gauche, fus(ligne_souple(), css! { "margin-bottom" => ECART }), &[])?;
            let css = || css! { "flex-grow" => 5, "margin-right" => ECART };
            let tu = p.k_bloc(haut, Some(("La route vers la finale", "The road to the final")), css())?;
            let [en_cours, toutes] = p.k_onglets(tu, [("Phase en cours", "Current stage"), ("Toutes les phases", "All stages")])?;
            p.k_phase(en_cours, LIGNES[mode], true)?;
            p.k_phases(toutes)?;
            p.k_recompenses(haut, mode, css! { "flex-grow" => 2 })?;
            let bas = css! { "height" => haut_stars(), "flex-shrink" => 0, "flex-direction" => "row", "align-self" => "stretch" };
            let bas = p.boite(gauche, bas, &[])?;
            p.k_stars(bas, ("Les stars de la compétition", "Competition stars"), css())?;
            let b = p.boite(bas, fus(souple_plein(), css! { "flex-grow" => 2 }), &[])?;
            let copie = p.o.t.cloner(records, b, None)?;
            p.style(copie, sp())?;
            // 54 px fixes chez FM : un texte sur deux lignes passait sur le suivant
            for x in p.o.t.parcours(Some(copie)) {
                if typ(&p.o.t, x) == "StreamedObjectList" {
                    mettre(&mut p.o.t, x, "FixedElementSize", Value::Float(0.0));
                    mettre(&mut p.o.t, x, "DynamicElements", Value::Int(1));
                    p.style(x, css! { "margin-bottom" => 8 })?;
                }
            }
            let tu = p.k_bloc(c, None, css! { "flex-grow" => PARTS[2] })?;
            let n = p.o.t.cloner(news, tu, None)?;
            p.style(n, souple_plein())
        })?;
        vider(&mut self.o.t, commencee);
        Ok(())
    }

    /// finale seule = une case sur toute la largeur : nom et score restent côte à côte, au milieu ; 10 px chez FM pour « p » : coupé
    fn k_scores(&mut self) -> Result<()> {
        for camp in ["Home", "Away"] {
            let score = self.du_nom(None, &format!("{camp}Score"))?;
            self.style(score, css! { "min-width" => 56, "justify-content" => "flex-end" })?;
            let genre = self.du_nom(Some(score), &format!("{camp}ResultTypeVisible"))?;
            self.style(genre, css! { "width" => 26, "padding-left" => 4 })?;
            let ligne = self.o.t.parent_de(score).ok_or_else(|| absent("ligne de l'équipe"))?;
            self.style(ligne, css! { "justify-content" => "center" })?;
            let equipe = self.k_sous(ligne, "équipe", |t, r| t.template_alias(r) == "TeamCellSmall")?;
            self.style(equipe, css! { "max-width" => 280 })?;
        }
        Ok(())
    }

    // ---------- en-tête
    /// photo du trophée (salle_trophees) : l'image du logo, type « continent » ; 1 à 7 = les vrais continents
    fn k_trophee(&mut self, parent: i64) -> Result<()> {
        let cote = || css! { "width" => TROPHEE, "height" => TROPHEE, "flex-shrink" => 0 };
        let v = self.si_entier(parent, "comp.UniqueId", OP_SUP, st::ID_MAX_CONTINENT)?;
        self.style(v, fus(cote(), css! { "margin-right" => 12 }))?;
        let logo = self.du_nom(None, "CompImage")?;
        let im = self.o.t.cloner(logo, v, None)?;
        vider(&mut self.o.t, im);
        neutre(&mut self.o.t, im);
        let mut n = 0;
        if let Some(sd) = self.o.t.sd_mut(im) {
            muter_arguments(sd, b"GraphicsUtils+ResourceType", &mut |raw| {
                let mut args = parse_args(raw)?;
                for a in args.iter_mut() {
                    if arg_type(a)?.0.ends_with("GraphicsUtils+ResourceType]") {
                        *a = valeur(a, &st::TYPE_IMAGE.to_le_bytes())?;
                        n += 1;
                    }
                }
                Ok(build_args(&args))
            })?;
        }
        if n == 0 {
            return Err(absent("image de la compétition"));
        }
        self.style(im, cote())?;
        sans_clic(&mut self.o.t, v);
        sans_clic(&mut self.o.t, im);
        Ok(())
    }

    /// copie d'un texte de FM (déjà traduit), avec d'autres classes de FM
    fn k_texte(&mut self, r: i64, parent: i64, classes: &[&str]) -> Result<()> {
        let x = self.o.t.cloner(r, parent, None)?;
        nommer(&mut self.o.t, x, "");
        fixer_classes(&mut self.o.t, x, classes);
        Ok(())
    }

    /// premier SIText sous #nom
    fn k_texte_de(&self, nom: &str) -> Result<i64> {
        let r = self.du_nom(None, nom)?;
        self.k_sous(r, &format!("texte de #{nom}"), |t, r| typ(t, r) == "SIText")
    }

    /// la condition d'affichage de FM (#nom), sans son contenu
    fn k_coquille(&mut self, nom: &str, parent: i64) -> Result<i64> {
        let r = self.du_nom(None, nom)?;
        let v = self.o.t.cloner_simple(r, parent, None)?;
        neutre(&mut self.o.t, v);
        self.style(v, css! { "flex-direction" => "row", "flex-shrink" => 0 })?;
        Ok(v)
    }

    /// un bloc de droite, tous de même forme : trait, libellé au-dessus, valeur dessous
    fn k_chiffre(&mut self, parent: i64) -> Result<i64> {
        let b = self.boite(parent, css! { "flex-direction" => "row", "align-items" => "center", "flex-shrink" => 0 }, &[])?;
        let trait_ = css! {
            "width" => 1, "height" => 48, "margin-left" => 20, "margin-right" => 20, "background-color" => [1.0, 1.0, 1.0, 0.17],
        };
        self.boite(b, trait_, &[])?;
        self.boite(b, css! { "flex-direction" => "column", "justify-content" => "center" }, &[])
    }

    fn k_entete(&mut self, nom: &str) -> Result<()> {
        let fond = self.cherche(None, "fond de l'en-tête", |t, r| typ(t, r) == "SIGradient")?;
        let ancien = self.du_nom(None, "NonPhoneLayout")?;
        let haut = self.du_nom(None, "TopContent")?;
        let bas = self.du_nom(None, "BottomContent")?;
        let css = css! { "height" => ENTETE_HAUT, "min-height" => ENTETE_HAUT, "flex-grow" => 0, "flex-shrink" => 0, "overflow" => "hidden" };
        self.style(fond, css)?;
        let css = css! { "height" => ENTETE_HAUT, "flex-shrink" => 0, "align-self" => "stretch", "flex-direction" => "column" };
        let z = self.boite(fond, css, &[])?;
        nommer(&mut self.o.t, z, nom);
        // 2e couleur : la 1re est du blanc pour beaucoup de compétitions
        let css = css! { "left" => 0, "top" => 0, "bottom" => 0, "width" => pct(75.0) };
        self.q_degrade(z, "comp.SecondaryColor", GAUCHE_A_DROITE, COULEUR_ENTETE, css)?;
        let css = css! { "align-items" => "center", "padding-left" => 20, "padding-right" => 28 };
        let lg = self.boite(z, fus(ligne_souple(), css), &[])?;
        let tiers = || fus(sp(), css! { "flex-direction" => "row", "align-items" => "center" });

        let gauche = self.boite(lg, tiers(), &[])?;
        let logo = self.o.t.enfants(haut).first().copied().filter(|r| self.o.t.classes(*r).iter().any(|c| c == "competition-logo"));
        let logo = logo.ok_or_else(|| absent("logo de l'en-tête"))?;
        let titre = self.du_nom(None, "CompetitionDataFrameContent")?;

        let centre = self.boite(lg, css! { "flex-direction" => "row", "align-items" => "center", "flex-shrink" => 0 }, &[])?;
        self.k_trophee(centre)?;
        let v = self.m_si(centre, "comp.Holder", false, css! { "align-self" => "center" })?;
        let tenant = self.boite(v, css! { "flex-direction" => "column" }, &[])?;
        let x = self.k_texte_de("current-holder")?;
        self.k_texte(x, tenant, &GRIS_LIGNE)?;
        let club = self.nomme("CompetitionPastWinnersListItem", "WinnerTeamRemapper", tenant, css! { "margin-top" => 4 })?;
        nommer(&mut self.o.t, club, "");
        for x in self.o.t.sd_mut(club).and_then(|d| d.get_mut("Mappings")).and_then(Value::as_list_mut).into_iter().flatten() {
            if txt(x, "from") == "team" {
                poser(x, &["to", "m_path"], Value::from("comp.Holder"));
            }
        }
        let cellule = *self.o.t.enfants(club).first().ok_or_else(|| absent("tenant"))?;
        let cl = self.o.t.classes(cellule).into_iter().map(|c| if c == "heading-md" { "heading-xl".into() } else { c }).collect();
        self.o.t.set_classes(cellule, cl);

        let droite = self.boite(lg, fus(tiers(), css! { "justify-content" => "flex-end" }), &[])?;
        let v = self.k_coquille("final-venue-exists", droite)?;
        let c = self.k_chiffre(v)?;
        let x = self.tx("Stade de la finale", "Final venue");
        self.texte_fixe(&x, c, &GRIS_LIGNE, vec![])?;
        self.texte_lie("comp.FinalVenue.NameForComp", c, &VALEUR, css! { "margin-top" => 4 })?;

        let v = self.k_coquille("has-hosts", droite)?;
        let c = self.k_chiffre(v)?;
        let hotes = self.du_nom(None, "MultipleHostsSwitch")?;
        self.o.t.deplacer(hotes, c, None)?;
        for x in self.o.t.parcours(Some(hotes)) {
            if typ(&self.o.t, x) == "SIText" {
                poser_classes(&mut self.o.t, x, &GRIS_LIGNE);
            }
        }
        let v = self.du_nom(None, "has-hosts")?;
        let pays = self.k_sous(v, "pays hôtes", |t, r| typ(t, r) == "StreamedObjectList")?;
        self.o.t.deplacer(pays, c, None)?;

        let c = self.k_chiffre(droite)?;
        let x = self.k_texte_de("reputation")?;
        self.k_texte(x, c, &GRIS_LIGNE)?;
        let rangee = || css! { "flex-direction" => "row", "align-items" => "center", "margin-top" => 4 };
        let rg = self.boite(c, rangee(), &[])?;
        let v = self.du_nom(None, "reputation")?;
        let jauge = self.k_sous(v, "jauge de réputation", |t, r| typ(t, r) == "SIStyleSetter")?;
        self.o.t.deplacer(jauge, rg, None)?;
        let x = self.du_nom(None, "reputation-score-text")?;
        self.k_texte(x, rg, &VALEUR)?;

        let v = self.k_coquille("show-ranking", droite)?;
        let v = self.k_coquille("has-reputation-position", v)?;
        let c = self.k_chiffre(v)?;
        let x = self.tx("Classement", "Ranking");
        self.texte_fixe(&x, c, &GRIS_LIGNE, vec![])?;
        let rg = self.boite(c, rangee(), &[])?;
        let v = self.du_nom(None, "ranking")?;
        let cadre = self.du_nom(Some(v), "border-container")?;
        let place = self.o.t.enfants(cadre).into_iter().find(|k| typ(&self.o.t, *k) == "SIText").ok_or_else(|| absent("place"))?;
        let icone = self.du_nom(Some(cadre), "icon")?;
        self.o.t.deplacer(icone, rg, None)?;
        self.k_texte(place, rg, &VALEUR)?;

        let c = self.k_chiffre(droite)?;
        let x = self.k_texte_de("TeamNumber")?;
        self.k_texte(x, c, &GRIS_LIGNE)?;
        self.texte_lie("comp.NumberOfTeams", c, &VALEUR, css! { "margin-top" => 4 })?;

        self.o.t.deplacer(logo, gauche, None)?;
        self.o.t.deplacer(titre, gauche, None)?;
        let stade = self.du_nom(Some(titre), "final-venue-exists")?;
        self.o.t.retirer(stade);
        self.style(titre, css! { "margin-left" => 12, "min-width" => 0, "flex-shrink" => 1 })?;

        self.o.t.deplacer(bas, z, None)?;
        garder_classes(&mut self.o.t, bas, |c| c != "flex-grow-class");
        let css = css! {
            "height" => FRISE, "flex-grow" => 0, "flex-shrink" => 0, "align-self" => "stretch", "padding-top" => 6, "padding-bottom" => 6,
            "padding-left" => 10, "padding-right" => 10, "background-color" => FOND_FRISE,
        };
        self.style(bas, css)?;
        for r in self.o.t.parcours(Some(bas)) {
            if typ(&self.o.t, r) == "StreamedObjectList" {
                mettre(&mut self.o.t, r, "FixedElementSize", Value::Float(FRISE_CASE));
            }
        }
        self.o.t.retirer(ancien);
        Ok(())
    }

    // ---------- les cartes (modèles libres)
    /// le texte x, à la même place, seul à ouvrir la fiche
    fn k_nom_cliquable(&mut self, x: i64, ev: Value) -> Result<()> {
        let p = self.o.t.parent_de(x).ok_or_else(|| absent("nom"))?;
        let i = self.o.t.enfants(p).iter().position(|k| *k == x);
        let direction = crate::styles::propriete("flex-direction").map(|d| d.0);
        let en_ligne = regle_de(&self.o, p)?
            .iter()
            .any(|r| Some(r.0) == direction && r.2.first().and_then(|v| v.1.as_str()) == Some("row"));
        let css = css! {
            "flex-shrink" => 1, "min-width" => 0, "max-width" => pct(100.0),
            "align-self" => if en_ligne { "center" } else { "flex-start" }, "border-radius" => CARTE_ARRONDI,
        };
        let b = self.boite_en(p, css, &[&classe("carte")], "", i)?;
        self.o.t.deplacer(x, b, None)?;
        calque(&mut self.o, self.src, b, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
        bouton_plein(&mut self.o, self.src, b, &format!("{PREFIXE}Fiche"), ev)?;
        Ok(())
    }

    /// carte = page de la stat, derrière le contenu ; nom = fiche du joueur
    fn k_clics(&mut self) -> Result<()> {
        let fiches = self.o.t.trouver(|t, r| typ(t, r) == "SIButton" && t.nom(r).ends_with("Fiche"));
        let noms = self.o.t.trouver(|t, r| {
            typ(t, r) == "SIText" && matches!(t.liaison(r, "TextBinding").as_deref(), Some("binding.Name" | "binding.InitialSurname"))
        });
        if fiches.is_empty() || fiches.len() != noms.len() {
            return Err(absent("nom ou bouton d'une carte"));
        }
        for (b, x) in fiches.into_iter().zip(noms) {
            let fiche = self.o.t.sd(b).and_then(|d| d.get("Events")).cloned().unwrap_or(Value::None);
            let page = self.k_page_stat(STAT_JOUEURS)?;
            sd_set(&mut self.o.t, b, "Events", page);
            nommer(&mut self.o.t, b, &format!("{PREFIXE}Stat"));
            let dessus: Vec<i64> = std::iter::successors(Some(x), |r| self.o.t.parent_de(*r)).collect();
            let (mut r, mut p) = (b, b);
            while !dessus.contains(&p) {
                r = p;
                p = self.o.t.parent_de(r).ok_or_else(|| absent("bouton d'une carte"))?;
            }
            self.o.t.deplacer(r, p, Some(0))?;
            self.k_nom_cliquable(x, fiche)?;
        }
        Ok(())
    }

    /// chiffre, nom court (une ligne) et club calés en bas, donc à la même hauteur sur toutes les cartes
    fn k_star(&mut self) -> Result<()> {
        self.q_panneau_modele(&Top { tailles: vec![CARTE], rangs: RANGS, ligne: SUITE.1 })?;
        let nom = self.cherche(None, "nom de la star", |t, r| {
            typ(t, r) == "SIText" && t.classes(r).iter().any(|c| c == "heading-xl") && t.liaison(r, "TextBinding").as_deref() == Some(CARTE.chemin)
        })?;
        ajouter_classes(&mut self.o.t, nom, &["content-no-wrap", "content-ellipsis"]);
        self.style(nom, css! { "white-space" => "nowrap", "min-width" => 0 })?;
        let p = self.o.t.parent_de(nom).ok_or_else(|| absent("nom de la star"))?;
        self.style(p, css! { "justify-content" => "flex-end", "padding-bottom" => 10 })?;
        self.k_clics()
    }

    fn k_suite(&mut self) -> Result<()> {
        self.q_rang_joueur_modele(&Top { tailles: vec![Taille { chemin: "binding.Name", ..CARTE }], rangs: RANGS, ligne: SUITE.1 })?;
        self.k_clics()
    }

    fn k_mini(&mut self) -> Result<()> {
        let (case, joueur) = self.q_ligne_modele(PETITE, PHOTO_PETITE)?;
        let titre = self.k_sous(joueur, "titre de la petite stat", |t, r| t.liaison(r, "TextBinding").as_deref() == Some("stats.LongString"))?;
        self.style(titre, css! { "font-size" => TITRE_PETITE })?;
        // titres longs coupés : place prise aux marges
        let &[info, photo, _, chiffre] = self.o.t.enfants(joueur).as_slice() else { return Err(absent("petite stat")) };
        self.style(info, css! { "width" => 26 })?;
        self.style(photo, css! { "margin-right" => 8 })?;
        self.style(chiffre, css! { "min-width" => 0, "margin-left" => 6 })?;
        self.p_laisser_passer(joueur);
        calque(&mut self.o, self.src, case, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
        let v = self.m_si(joueur, "hasPlayer", false, vec![])?;
        let v = etendu(&mut self.o, v)?;
        let ev = self.p_fiche_joueur();
        bouton_plein(&mut self.o, self.src, v, &format!("{PREFIXE}Fiche"), ev)?;
        self.o.t.deplacer(joueur, case, None)?; // au-dessus du voile
        self.k_clics()
    }

    /// une récompense, aussi haute que sa liste le demande : photo (logo d'une équipe), récompense, gagnant, club ; clic = page
    /// de la récompense, nom = fiche
    fn k_prix(&mut self, photo: f64, titre: &str, nom: &str) -> Result<()> {
        let racine = self.o.t.racine().ok_or_else(|| absent(LIGNE_PRIX))?;
        vider(&mut self.o.t, racine);
        let r = self.copier(LIGNE_PRIX, "ligne de récompense", racine, vec![], |t, r| typ(t, r) == "ComponentElement")?;
        fixer_classes(&mut self.o.t, r, &[]);
        let contenu = self.du_nom(Some(r), "RowContent")?;
        self.o.t.retirer(contenu);
        regles_effets(&mut self.o, r, "")?;
        self.style(r, css! { "flex-grow" => 1, "min-height" => PRIX_MIN })?;
        let css = css! {
            "flex-grow" => 1, "margin-bottom" => 6, "align-self" => "stretch", "overflow" => "hidden", "border-radius" => CARTE_ARRONDI,
            "background-color" => SOUS_CASE,
        };
        let case = self.boite(r, css, &[&classe("carte")])?;
        let prix = self.remap(case, &[("award", "binding", T_PRIX), ("team", "winner.Team", EQUIPE)], pl())?;
        let css = css! { "flex-direction" => "row", "align-items" => "center", "padding-left" => 10, "padding-right" => 12 };
        let maps = [("binding", "winner.Person", TYPE_PERSONNE), ("person", "winner.Person", TYPE_PERSONNE)];
        let ligne = self.remap(prix, &maps, fus(pl(), css))?;
        let css = css! { "width" => photo, "height" => photo, "flex-shrink" => 0, "margin-right" => 12 };
        let image = self.boite(ligne, css, &[])?;
        let v = self.m_si(image, "person", false, vec![])?;
        self.q_photo(v, photo)?;
        let v = self.m_si(image, "person", true, vec![])?;
        self.q_logo(v, photo)?;
        let col = self.colonne(ligne, fus(sp(), css! { "overflow" => "hidden", "justify-content" => "center" }))?;
        self.texte_lie("award.Name", col, &[titre, "global-text-secondary", "content-no-wrap", "content-ellipsis"], css! { "flex-shrink" => 0 })?;
        let gros = [nom, "global-text-primary", "content-no-wrap", "content-ellipsis"];
        let mut noms = Vec::new();
        for (inverse, info) in [(false, INFO_JOUEUR), (true, INFO_STAFF)] {
            let v = self.m_si(col, "person", false, vec![])?;
            let v = self.m_si(v, "binding.IsPlayer", inverse, vec![])?;
            let lg = self.rangee(v, css! { "align-items" => "center" })?;
            let css = css! { "margin-right" => 4, "align-self" => "center" };
            self.cellule(lg, info.0, info.1, &[("binding", "binding", TYPE_PERSONNE)], css)?;
            noms.push(self.texte_lie("binding.Name", lg, &gros, css! { "flex-shrink" => 1, "min-width" => 0 })?);
        }
        let v = self.m_si(col, "person", true, vec![])?;
        self.texte_lie("team.Name", v, &gros, vec![])?;
        let v = self.m_si(ligne, "person", false, css! { "align-self" => "center", "max-width" => pct(40.0) })?;
        let maps = [("club", "binding.club", CLUB), ("primarytext", "binding.club.ShortName", 0)];
        self.cellule(v, CLUB_CELLULE.0, CLUB_CELLULE.1, &maps, vec![])?;
        self.p_laisser_passer(prix);
        let ev = self.p_fiche_joueur();
        self.k_nom_cliquable(noms[0], ev)?; // l'écran ouvert est celui d'un joueur
        calque(&mut self.o, self.src, case, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
        let ev = autre_chemin(self.vers_ecran(vue::LIGUE, PRIX_FM)?, PRIX_FM, "binding")?;
        self.k_clic(case, "Prix", ev)
    }
}

// ------------------------------------------------------------------------------------------------- pose
/// hauteur exigée par la page (compositions « Large » ; les autres en demandent déjà 6) ; elle s'étire ensuite jusqu'en bas
pub fn grilles(a: &mut [Atelier], o: &[Option<Atelier>], retirer: bool, _classique: bool) -> Result<Vec<String>> {
    let (a, orig) = (&mut a[0], origine(o, 0)?);
    let (mut vues, mut n) = (0, 0);
    let site = |c: &Value| matches!(txt(c, "m_elementID").as_str(), vue::LIGUE | vue::COUPE | ENTETE);
    let entier = |c: &Value, p: &[&str]| va(c, p).and_then(Value::as_i64).unwrap_or(0);
    for (pid, _) in orig.noms().into_iter().filter(|(_, n)| n.starts_with("CompetitionSite")) {
        let de_fm = orig.lire(pid)?;
        if de_fm.get("m_gridBreakpoint").and_then(Value::as_i64) != Some(3) {
            continue;
        }
        let grands = |l: &[Value]| -> Vec<usize> {
            l.iter().enumerate().filter(|(_, c)| site(c) && entier(c, &["m_maxSize", "y"]) >= 100).map(|(i, _)| i).collect()
        };
        let mut comps = de_fm.get("m_gridComponents").and_then(Value::as_list).map(<[Value]>::to_vec).unwrap_or_default();
        let ici = grands(&comps);
        if ici.is_empty() {
            continue;
        }
        vues += 1;
        if !retirer {
            for i in ici {
                let c = &mut comps[i];
                poser(c, &["m_minSize", "y"], Value::Int(RANGEES));
                poser(c, &["m_location", "height"], Value::Int(RANGEES));
                for g in c.get_mut("m_gridElementConfigs").and_then(Value::as_list_mut).into_iter().flatten() {
                    poser(g, &["Size", "y"], Value::Int(RANGEES));
                }
            }
        }
        let mut tt = a.lire(pid)?;
        tt.set("m_gridComponents", Value::List(comps));
        n += usize::from(poser_si(a, pid, tt)?);
    }
    if vues == 0 && !retirer {
        return Err(absent("grilles de la page"));
    }
    Ok(if n > 0 { vec![format!("grilles de la page : {n}")] } else { vec![] })
}

fn marque(t: &Modele) -> bool {
    a_prefixe(t, vue::PREFIXE) || a_prefixe(t, PREFIXE)
}

const MODELES: [&str; 10] = [vue::LIGUE, vue::COUPE, EQUIPES_CASE, ENTETE, STAR.0, SUITE.0, MINI.0, PRIX.0, GRAND.0, ANCIEN];

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let src = c.sources()?;
    let nom = c.version(PREFIXE, VERSION);
    let mut ecrits = Vec::new();
    let mut page = |modele: &'static str, libre: bool, faire: &dyn Fn(&mut P) -> Result<()>| -> Result<()> {
        let mut o = c.original(modele, &marque)?;
        // les morceaux de l'écran d'avant (équipe de la semaine, records)
        let rate = match modele {
            vue::LIGUE => vue::ligue(c.l, &mut o)?.1,
            vue::COUPE => vue::coupe(c.l, &mut o)?.1,
            _ => None,
        };
        if let Some(e) = rate {
            return Err(Error(format!("{modele} : {e}")));
        }
        let mut p = P { remap_de: Some(RAPPORT), ..P::new(o, &src, c, PREFIXE) };
        faire(&mut p)?;
        if libre {
            let r = p.o.t.racine().and_then(|r| p.o.t.enfants(r).first().copied()).ok_or_else(|| absent(modele))?;
            nommer(&mut p.o.t, r, &nom);
        }
        ecrits.extend(ecrire(p.o, Some(&src))?);
        Ok(())
    };
    page(STAR.0, true, &|p| p.k_star())?;
    page(SUITE.0, true, &|p| p.k_suite())?;
    page(MINI.0, true, &|p| p.k_mini())?;
    page(PRIX.0, true, &|p| p.k_prix(46.0, "body-sm", "body-md-strong"))?;
    page(GRAND.0, true, &|p| p.k_prix(84.0, "body-md", "heading-md"))?;
    page(EQUIPES_CASE, true, &|p| p.k_scores())?;
    page(vue::LIGUE, false, &|p| p.k_championnat(&nom))?;
    page(vue::COUPE, false, &|p| p.k_coupe(&nom))?;
    page(ENTETE, false, &|p| p.k_entete(&nom))?;
    ecrits.extend(c.remettre(&[ANCIEN], &marque)?.2);
    let (ok, mut msgs, autres) = vue::appliquer(c.l)?;
    ecrits.extend(autres);
    msgs.insert(0, "vue d'ensemble des compétitions : championnat, coupe, en-tête".into());
    Ok((ok, msgs, ecrits))
}

pub fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    let (_, mut msgs, mut ecrits) = c.remettre(&MODELES, &marque)?;
    let (m, e) = vue::retirer(c)?;
    msgs.extend(m);
    ecrits.extend(e);
    Ok((true, msgs, ecrits))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// longueurs refaites autour du chemin remplacé
    #[test]
    fn chemin_de_l_evenement() {
        let bloc = |c: &str| [&(c.len() as i32 + 3).to_le_bytes()[..], &[1, 1, c.len() as u8], c.as_bytes()].concat();
        let ev = |c: &str| {
            let corps = [&[7u8, 7][..], &bloc(c), &[9]].concat();
            let o = [&[0u8, 1, 2, 3, 4][..], &(corps.len() as i32).to_le_bytes(), &corps].concat();
            mapv(vec![("m_bytes", liste_octets(&o))])
        };
        let neuf = autre_chemin(ev("comp.Prix"), "comp.Prix", "binding").unwrap();
        assert_eq!(neuf.get("m_bytes").and_then(octets), ev("binding").get("m_bytes").and_then(octets));
        assert!(autre_chemin(ev("autre"), "comp.Prix", "binding").is_err());
    }
}
