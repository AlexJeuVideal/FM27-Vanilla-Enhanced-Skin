//! Avant-match refait (essai Python essai_avant_match v3) :
//!   [ bandeau : stade, équipes, heure ; date, compétition, stade, météo, arbitre                                   ]
//!   [ onze probable | forme, confrontations, pronostic des supporters, joueurs à surveiller, absents | onze probable ]
//! Fenêtre étroite : le centre passe en deux onglets. Page MatchPreviewCard ; le cadre de FM (titre, retour, fermer) est gardé.
//! Données : seulement celles que FM lit déjà pour les DEUX équipes. Lignes de nos listes = 4 modèles cités par rien.

use super::histoire::{souple, EQUIPE, GRIS, GRIS_LIGNE};
use super::match_commun::*;
use super::portail::{NUL, RAPPORT_MATCH, ROUGE, VERT};
use super::prets::RAPPORT;
use super::profil_entraineur::Element;
use super::*;
use crate::hierarchie::OP_SUP;

const VERSION: i64 = 4;
const ECART: f64 = 12.0;
/// px, à gauche et à droite de la page
const MARGE: f64 = 16.0;
const HAUT_BANDEAU: f64 = 202.0;
const COTE_PHOTO: f64 = 40.0;
/// %, largeur d'un onze probable
const COTE: f64 = 23.0;
/// maillots et noms sur le terrain
const AGRANDI: f64 = 1.3;
/// px, une ligne de forme ou de confrontation
const LIGNE: f64 = 28.0;
/// px, tableau des confrontations de FM : en-tête et deux équipes
const BILAN: f64 = 88.0;
const HAUT_CLASSEMENT: f64 = 146.0;
const HAUT_JOUEURS: f64 = 190.0;
const HAUT_ABSENTS: f64 = 148.0;
/// lignes de forme : place gardée, puis au plus (au-delà, défile)
const FORME: (f64, f64) = (3.0, 5.0);
/// confrontations visibles en Grand, Moyen, Petit
const RENCONTRES: [f64; 3] = [5.0, 8.0, 12.0];

const PREFIXE: &str = "UIPickerAvantMatch";
const MODELE: &str = "MatchPreviewCard";
const ENTETE: &str = "MatchPreviewCardHeader";
const BLOC: &str = "MatchPreviewBlock";
const RENCONTRE: i64 = 1718188148;
/// type de newsitem
const ARTICLE: i64 = 1852404845;
/// l'équipe qui reçoit, pour colorer les confrontations de son point de vue
const VUE: &str = "equipevue";
const CLASSEMENT: (&str, &str) = ("CompetitionsLeagueTableStagesTile_4x2", "1322c6e0711650d41aa08f3087838c91");
const FORME_DOM: Element = ("DbLanguageValuePairDropdownRow", "712d3beb070a168468134c8c098e5c16", "fixture", RENCONTRE);
const FORME_EXT: Element = ("DbNationalityValuePairDropdownRow", "bd9286a8e15df1a45a584b3f0dde733e", "fixture", RENCONTRE);
const CONFRONTATION: Element = ("DbSumCityTextRow", "5bf247696938337488b0fccaa5236fba", "fixture", RENCONTRE);
/// joueur du onze (le nom n'y est plus coupé)
const JOUEUR: Element = ("DBSummaryNationSelectedRow", "0c72bb4854924a44395d4da2c398074e", "position", 0);
const MODELES: [&str; 5] = [MODELE, FORME_DOM.0, FORME_EXT.0, CONFRONTATION.0, JOUEUR.0];
const FORT_NOM: [&str; 4] = ["body-md-strong", "global-text-primary", "content-no-wrap", "content-ellipsis"];
const TEXTE_LIGNE: [&str; 4] = ["body-sm", "global-text-primary", "content-no-wrap", "content-ellipsis"];

fn colonne() -> Css {
    fus(pleine(), css! { "flex-direction" => "column" })
}

/// hauteur = celle du contenu
fn libre() -> Css {
    css! { "flex-grow" => 1, "flex-shrink" => 0, "flex-basis-auto" => 2 }
}

impl P<'_> {
    fn b_bloc(&mut self, parent: i64, css: Css) -> Result<i64> {
        let base = css! { "margin-bottom" => 0, "overflow" => "hidden" };
        self.tuile(parent, fus(fus(pleine(), base), css))
    }

    fn b_entete(&mut self, tu: i64, titre: &str) -> Result<i64> {
        let css = css! { "align-items" => "center", "justify-content" => "space-between", "margin-bottom" => 8, "min-height" => 20 };
        let tete = self.rangee(tu, css)?;
        self.texte_fixe(titre, tete, &STYLE_TITRE, css! { "flex-shrink" => 0 })?;
        Ok(tete)
    }

    /// à droite d'un titre, en gris
    fn b_droite(&mut self, tete: i64, chemin: &str) -> Result<()> {
        let css = css! { "flex-shrink" => 1, "min-width" => 0, "margin-left" => 8, "text-align" => "middle-right" };
        self.texte_lie(chemin, tete, &GRIS_LIGNE, css)?;
        Ok(())
    }

    /// la même chose pour les deux équipes, en miroir, un trait entre elles ; rend (rangée, ses deux moitiés)
    fn b_deux(&mut self, parent: i64) -> Result<(i64, [i64; 2])> {
        let rg = self.w_ligne(parent, vec![])?;
        let gauche = self.remap(rg, &[("team", DOM, EQUIPE)], fus(colonne(), css! { "padding-right" => 14 }))?;
        let css = css! { "padding-left" => 14, "border-left-width" => 1, "border-color" => TUILE_LISERE };
        let droite = self.remap(rg, &[("team", EXT, EQUIPE)], fus(colonne(), css))?;
        Ok((rg, [gauche, droite]))
    }

    /// notre liste, qui défile, ou « No matches played yet » de FM quand elle est vide ; rend la zone qui défile
    fn b_liste(&mut self, parent: i64, chemin: &str, ligne: Element, sens: &str) -> Result<i64> {
        const RESEAU: &str = "PreviousMeetingsTile_4x4";
        let sw = self.copier(RESEAU, "liste ou texte", parent, pleine(), |t, r| typ(t, r) == "BindableSwitchElement")?;
        let f = self.o.t.sd_mut(sw).and_then(|d| va_mut(d, &["Binding", "m_visualFunction"])).ok_or_else(|| absent(RESEAU))?;
        *f = crate::staff::path_arg(f, chemin)?;
        let enfants = self.o.t.enfants(sw);
        let table = enfants.iter().copied().find(|&k| typ(&self.o.t, k) == "StreamedTable").filter(|_| enfants.len() == 2);
        self.o.t.retirer(table.ok_or_else(|| absent(format!("{RESEAU} : texte et tableau")))?);
        let b = self.boite(sw, fus(colonne(), css! { "overflow" => "hidden" }), &[])?;
        let zone = self.defile(b, None)?;
        // hauteur libre : sans elle, FM tasse toutes les lignes dans la place
        let css = css! { "flex-direction" => sens, "flex-wrap" => "nowrap", "flex-shrink" => 0, "align-self" => "stretch" };
        self.y_liste_de(zone, chemin, ligne, css)?;
        Ok(zone)
    }

    // ---------- le bandeau
    fn b_bandeau(&mut self, parent: i64) -> Result<()> {
        let css = css! { "padding" => 0, "margin-bottom" => ECART, "height" => HAUT_BANDEAU, "align-self" => "stretch", "overflow" => "hidden" };
        let tu = self.tuile(parent, css)?;
        self.w_fond(tu)?;
        let haut = self.w_ligne(tu, css! { "align-items" => "center", "padding-left" => 20, "padding-right" => 20 })?;
        self.w_equipe(haut, DOM, 1.0, Self::b_equipe)?;
        let css = css! { "flex-shrink" => 0, "align-items" => "center", "min-width" => 190, "margin-left" => 18, "margin-right" => 18 };
        let c = self.colonne(haut, css)?;
        // l'heure ; match joué : le score, cliquable s'il est revoyable (aiguillage de l'en-tête de FM)
        let sw = self.copier(ENTETE, "heure ou score", c, vec![], |t, r| aiguille(t, r, "fixture.HasResult"))?;
        self.textes(sw, css! { "font-size" => 56, "text-align" => "middle-center" })?;
        self.w_equipe(haut, EXT, 1.0, Self::b_equipe)?;
        self.b_infos(tu)
    }

    /// place au classement, entraîneur
    fn b_equipe(&mut self, c: i64) -> Result<()> {
        let css = css! { "flex-direction" => "row", "align-items" => "center", "max-width" => pct(100.0), "margin-top" => 4 };
        let lg = self.boite(c, css, &[])?;
        self.texte_lie("team.LeaguePositionString", lg, &FORT, css! { "margin-right" => 8, "flex-shrink" => 0 })?;
        self.w_info(lg, "team.Manager", None, INFO_STAFF)?;
        self.texte_lie("team.Manager.Name", lg, &GRIS_LIGNE, css! { "flex-shrink" => 1, "min-width" => 0 })?;
        Ok(())
    }

    /// stade (ou « Unknown Stadium »), météo (avant le match), arbitre et cartons (ou « Not assigned yet ») : morceaux de FM
    fn b_infos(&mut self, tu: i64) -> Result<()> {
        let lg = self.w_infos(tu)?;
        let texte = self.tx("Date", "Date");
        let v = self.w_case(lg, &texte)?;
        let css = css! { "flex-shrink" => 1, "min-width" => 0 };
        self.texte_de("MatchPreviewDetailsBlock", "Saturday 5th April 2027", v, &FORT_LIGNE, css)?;
        self.texte_lie("fixture.KickoffTime", v, &FORT, css! { "margin-left" => 6, "flex-shrink" => 0 })?;
        self.w_competition(lg)?;
        let texte = self.tx("Stade", "Stadium");
        let c = self.w_case(lg, &texte)?;
        let rm = self.remap(c, &[("competition", "fixture.Competition", COMPETITION)], vec![])?;
        let x = self.copier(ENTETE, "stade", rm, vec![], |t, r| aiguille(t, r, "fixture.Stadium"))?;
        self.b_fort(x);
        let texte = self.tx("Météo", "Weather");
        let c = self.w_case(lg, &texte)?;
        let x = self.nomme(ENTETE, "WeatherVisible", c, vec![])?;
        self.b_fort(x);
        let v = self.hi_si(lg, "config.HasMatchOfficialsInfo", false, souple())?;
        let texte = self.tx("Arbitre", "Referee");
        let c = self.w_case(v, &texte)?;
        let x = self.copier(ENTETE, "arbitre", c, vec![], |t, r| aiguille(t, r, "fixture.MatchReferee"))?;
        self.b_fort(x);
        Ok(())
    }

    fn b_fort(&mut self, racine: i64) {
        for r in self.o.t.parcours(Some(racine)) {
            if typ(&self.o.t, r) == "SIText" {
                garder_classes(&mut self.o.t, r, |c| c.starts_with("padding-left"));
                ajouter_classes(&mut self.o.t, r, &FORT_LIGNE);
            }
        }
    }

    // ---------- les tuiles
    /// équipe type prévue par FM ; terrain debout, attaque en haut
    fn b_onze(&mut self, parent: i64, chemin: &str, css: Css) -> Result<()> {
        let base = css! { "width" => pct(COTE), "flex-shrink" => 0, "align-self" => "stretch" };
        let rm = self.remap(parent, &[("team", chemin, EQUIPE)], fus(base, css))?;
        let tu = self.b_bloc(rm, vec![])?;
        let titre = self.tx("ONZE PROBABLE", "PREDICTED XI");
        let tete = self.b_entete(tu, &titre)?;
        self.b_droite(tete, "team.Manager.PreferredFormationString")?;
        // sans ces variables, un logo de club au lieu de chaque joueur
        let v = self.w_variables(tu, &[("inpossession", "Bool|1|"), ("isTeamSpecific", "Bool|1|")], css! { "flex-direction" => "column" })?;
        const ONZE: &str = "SeasonPreview_TeamPredictedLineupBlock";
        let v = self.copier(ONZE, "onze ou texte", v, pleine(), |t, r| typ(t, r) == "BindableSwitchElement")?;
        let terrain = self.hi_sous(v, "terrain", |t, r| typ(t, r) == "FMTacticsPanel")?;
        let &[_, plein] = self.o.t.enfants(v).as_slice() else { return Err(absent(format!("{ONZE} : terrain"))) };
        let cadre = self.boite(v, pleine(), &[])?; // rien de coupé : un nom long dépasse un peu du bord du terrain
        self.o.t.deplacer(terrain, cadre, None)?;
        self.o.t.retirer(plein);
        for k in ["Orientation", "FlipPositions"] {
            sd_set(&mut self.o.t, terrain, k, Value::Int(0)); // 0 = debout
            sd_set(&mut self.o.t, terrain, &format!("{k}_UxmlAttributeFlags"), Value::Int(1));
        }
        if let Some(sd) = self.o.t.sd_mut(terrain) {
            poser(sd, &["PositionTemplateAsset", "m_AssetGUID"], Value::from(JOUEUR.1));
        }
        regle_vide(&mut self.o.t, terrain);
        self.w_zoomer(terrain, AGRANDI)
    }

    /// derniers matchs dans la compétition | son classement (tuile de FM) ; hauteur = celle de l'onglet ouvert
    /// (team.FixtureList, toutes compétitions, reste vide sur cette page)
    fn b_forme(&mut self, parent: i64) -> Result<()> {
        let tu = self.b_bloc(parent, css! { "margin-bottom" => ECART })?;
        self.style(tu, fus(libre(), css! { "flex-grow" => 0 }))?;
        let b = self.boite(tu, pleine(), &[])?;
        let noms = [self.tx("Forme", "Form"), self.tx("Classement", "Table")];
        let css = css! { "position" => "absolute", "top" => 0, "left" => 0, "height" => 28, "align-items" => "center" };
        let pages = self.q_onglets(b, &noms, css, 34.0)?;
        let rm = self.remap(pages[0], &[("competition", "fixture.Competition", COMPETITION)], colonne())?;
        let (rg, moities) = self.b_deux(rm)?;
        for (p, ligne) in moities.into_iter().zip([FORME_DOM, FORME_EXT]) {
            let z = self.b_liste(p, "team.RecentFormFixtures", ligne, "column")?;
            self.style(z, css! { "min-height" => FORME.0 * LIGNE, "max-height" => FORME.1 * LIGNE })?;
            let mut r = z;
            while let Some(haut) = self.o.t.parent_de(r) {
                r = haut;
                if r == tu {
                    break;
                }
                if self.o.t.parent_de(r) != Some(rg) {
                    self.style(r, libre())?; // les deux moitiés, côte à côte, gardent leur largeur
                }
                if typ(&self.o.t, r) == "TabGroup" {
                    self.style(r, css! { "position" => "relative" })?;
                }
            }
        }
        self.style(pages[1], fus(libre(), css! { "min-height" => HAUT_CLASSEMENT }))?;
        let maps = [("isonmainscreen", "const.True", 0), ("team", DOM, EQUIPE), ("comp", "fixture.Competition", COMPETITION)];
        let rm = self.cellule(pages[1], CLASSEMENT.0, CLASSEMENT.1, &maps, pleine())?;
        let c = *self.o.t.enfants(rm).last().ok_or_else(|| absent("classement"))?;
        self.style(c, pleine())
    }

    fn b_confrontations(&mut self, parent: i64, defile: &str) -> Result<()> {
        let tu = self.b_bloc(parent, css! { "flex-grow" => 5, "margin-right" => ECART })?;
        let titre = self.tx("DERNIÈRES CONFRONTATIONS", "PREVIOUS MEETINGS");
        self.b_entete(tu, &titre)?;
        // bilan : tableau de FM (joués, victoires, nuls, défaites), rien s'ils ne se sont jamais joués
        let maps = [("team", DOM, EQUIPE), ("teamrequestingreport", EXT, EQUIPE)];
        let rm = self.remap(tu, &maps, css! { "align-self" => "stretch", "flex-shrink" => 0, "margin-bottom" => 6 })?;
        let v = self.hi_si(rm, "fixture.ContextTeam.PreviousMeetings.LastFixture", false, vec![])?;
        let b = self.boite(v, css! { "height" => BILAN }, &[])?;
        self.copier("PreviousMeetingHeadToHeadBlock", "bilan", b, pleine(), |t, r| typ(t, r) == "StreamedTable")?;
        let maps = [("team", EXT, EQUIPE), ("teamrequestingreport", EXT, EQUIPE), (VUE, DOM, EQUIPE)];
        let rm = self.remap(tu, &maps, colonne())?;
        // FM les donne de la plus ancienne à la plus récente ; hauteur selon l'affichage : b_page
        let z = self.b_liste(rm, "Fixture.HomeTeam.PreviousMeetings.PreviousMeetingsTeamFixtureList", CONFRONTATION, "column-reverse")?;
        self.hi_nommer(z, defile);
        Ok(())
    }

    /// les votes des supporters, puis l'article d'avant-match (clic : l'article)
    fn b_pronostic(&mut self, parent: i64) -> Result<()> {
        let tu = self.b_bloc(parent, css! { "flex-grow" => 4 })?;
        let titre = self.tx("PRONOSTIC DES SUPPORTERS", "FANS' PREDICTION");
        let tete = self.b_entete(tu, &titre)?;
        self.b_droite(tete, "fixture.odds.FansVotedString")?;
        let v = self.hi_si(tu, "fixture.odds", false, css! { "flex-shrink" => 0 })?;
        for nom in ["HomeTeam", "DrawOdds", "AwayTeam"] {
            let css = css! { "align-items" => "center", "align-self" => "stretch", "min-height" => 26 };
            let rg = self.nomme(BLOC, nom, v, css)?;
            let textes: Vec<i64> = self.o.t.enfants(rg).into_iter().filter(|&r| typ(&self.o.t, r) == "SIText").collect();
            let &[qui, part] = textes.as_slice() else { return Err(absent(format!("{BLOC} : #{nom}"))) };
            self.style(qui, css! { "width" => pct(34.0), "flex-shrink" => 0 })?; // barres alignées
            self.style(part, css! { "width" => 46, "flex-shrink" => 0, "text-align" => "middle-right" })?;
        }
        let v = self.hi_si(tu, "fixture.odds", true, css! { "flex-shrink" => 0 })?;
        self.texte_de(BLOC, "(Data is invalid currently)", v, &GRIS, vec![])?;

        const UNE: &str = "fixture.MatchPreviewHeadline";
        let v = self.hi_si(tu, UNE, false, pleine())?;
        let rm = self.remap(v, &[("newsitem", UNE, ARTICLE)], colonne())?;
        let css = css! {
            "margin-top" => 8, "padding-top" => 8, "border-top-width" => 1, "border-color" => TUILE_LISERE, "overflow" => "hidden",
        };
        let cadre = self.boite(rm, fus(colonne(), css), &[])?;
        let d = self.defile(cadre, None)?;
        let css = css! { "flex-direction" => "column", "flex-shrink" => 0, "align-self" => "stretch" };
        let z = self.boite(d, css, &[&classe("carte")])?;
        let texte = self.tx("À la une", "Headline");
        self.texte_fixe(&texte, z, &GRIS, css! { "flex-shrink" => 0 })?;
        let css = css! { "white-space" => "normal", "flex-shrink" => 0 };
        self.texte_lie("newsitem.NewsTitleString", z, &["heading-md", "global-text-primary"], css)?;
        self.texte_lie("newsitem.NewsBodyString", z, &GRIS, css! { "white-space" => "normal", "margin-top" => 4 })?;
        calque(&mut self.o, self.src, z, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
        let ev = self.vers_ecran("NewsTileStatic_4x4", "newsitem.NewsItemAction")?; // le clic de la tuile d'article de FM
        bouton_plein(&mut self.o, self.src, z, &format!("{PREFIXE}-article"), ev)?;
        Ok(())
    }

    fn b_joueurs(&mut self, parent: i64, css: Css) -> Result<()> {
        let tu = self.b_bloc(parent, css)?;
        let titre = self.tx("JOUEURS À SURVEILLER", "PLAYERS TO WATCH");
        let tete = self.b_entete(tu, &titre)?;
        let texte = self.tx("Saison en cours", "Current season");
        self.texte_fixe(&texte, tete, &GRIS, vec![])?;
        let (_, moities) = self.b_deux(tu)?;
        for (cote, a_gauche) in moities.into_iter().zip([true, false]) {
            for (donnee, libelle, note) in [
                ("team.TopGoalscorerPlayer", self.tx("buts", "goals"), false),
                ("team.MostAssistsPlayer", self.tx("passes", "assists"), false),
                ("team.HighestAverageRatingPlayer", self.tx("note moyenne", "avg rating"), true),
            ] {
                let v = self.hi_si(cote, donnee, false, souple())?;
                self.b_joueur(v, donnee, &libelle, note, a_gauche)?;
            }
        }
        Ok(())
    }

    /// photo, nom et poste | chiffre et ce qu'il mesure ; en miroir à l'extérieur
    fn b_joueur(&mut self, parent: i64, chemin: &str, libelle: &str, note: bool, a_gauche: bool) -> Result<()> {
        let (joueur, valeur) = (format!("{chemin}.Player"), format!("{chemin}.StatValue"));
        let rm = self.remap(parent, &[("person", &joueur, TYPE_PERSONNE)], pleine())?;
        let (sens, cote) = if a_gauche { ("row", "flex-start") } else { ("row-reverse", "flex-end") };
        let rg = self.w_ligne(rm, css! { "align-items" => "center", "flex-direction" => sens })?;
        self.w_photo(rg, &joueur, COTE_PHOTO, vec![])?;
        let c = self.colonne(rg, fus(souple(), css! { "margin-left" => 10, "margin-right" => 10, "align-items" => cote }))?;
        let lg = self.boite(c, css! { "flex-direction" => "row", "align-items" => "center", "max-width" => pct(100.0) }, &[])?;
        self.w_info(lg, &joueur, None, INFO_JOUEUR)?;
        self.texte_lie("person.Name", lg, &FORT_NOM, css! { "flex-shrink" => 1, "min-width" => 0 })?;
        self.texte_de("NotablePlayerProfile", "Value", c, &GRIS_LIGNE, css! { "max-width" => pct(100.0) })?;
        let c = self.colonne(rg, css! { "flex-shrink" => 0, "min-width" => 84, "align-items" => "center" })?;
        if note {
            self.cellule(c, NOTE.0, NOTE.1, &[("binding", &valeur, 0)], vec![])?;
        } else {
            self.texte_lie(&valeur, c, &["heading-xl", "global-text-primary"], css! { "font-size" => 20 })?;
        }
        self.texte_fixe(libelle, c, &GRIS, vec![])?;
        Ok(())
    }

    /// liste de FM (icône blessé, touché, suspendu, indisponible ou en sélection, puis le texte) ; elle défile
    fn b_absents(&mut self, parent: i64, css: Css) -> Result<()> {
        let tu = self.b_bloc(parent, css)?;
        let titre = self.tx("BLESSÉS ET SUSPENDUS", "INJURED AND SUSPENDED");
        self.b_entete(tu, &titre)?;
        let (_, moities) = self.b_deux(tu)?;
        for cote in moities {
            let r = self.copier(BLOC, "nouvelles de l'équipe", cote, pleine(), |t, r| {
                typ(t, r) == "StreamedObjectList" && t.liaison(r, "Binding").as_deref() == Some("Fixture.TeamNewsLong")
            })?;
            poser_classes(&mut self.o.t, r, &[]);
            sd_set(&mut self.o.t, r, "SetIgnorePickingMode", Value::Int(0)); // sinon la molette ne la fait pas défiler
        }
        Ok(())
    }

    // ---------- assemblage
    fn b_match(&mut self, parent: i64, defile: &str) -> Result<()> {
        self.b_forme(parent)?;
        let rg = self.w_ligne(parent, vec![])?;
        self.b_confrontations(rg, defile)?;
        self.b_pronostic(rg)
    }

    /// la page, dessinée une fois par taille d'affichage (ZOOM)
    fn b_page(&mut self, nom: &str) -> Result<()> {
        let grille = self.w_cadre("FigmaBaseToolTemplate", "FigmaBaseToolTemplate", "ScalableBindableGridLayoutElement")?;
        let place = self.o.t.parent_de(grille).ok_or_else(|| absent("grille de la page"))?;
        self.o.t.retirer(grille);
        let racine = self.hi_racine()?;
        regles_effets(&mut self.o, racine, "")?;
        let css = css! { "margin-left" => MARGE, "margin-right" => MARGE, "margin-top" => ECART, "margin-bottom" => ECART };
        let cadre = self.boite(place, fus(pleine(), css), &[])?;
        let (sw, cases) = self.w_aiguillage(cadre, MODE_AFFICHAGE, ZOOM.len(), pleine())?;
        sd_set(&mut self.o.t, sw, "name", Value::from(nom));
        let page = self.colonne(cases[2], souple())?;
        let defile = format!("{nom}-defile");

        self.b_bandeau(page)?;
        let bas = self.w_ligne(page, vec![])?;
        self.b_onze(bas, DOM, css! { "margin-right" => ECART })?;
        let centre = self.colonne(bas, pleine())?;
        self.b_onze(bas, EXT, css! { "margin-left" => ECART })?;
        let (_, fenetres) = self.w_aiguillage(centre, "app.GridBreakpointIsLarge", 2, souple())?;
        let &[petit, large] = fenetres.as_slice() else { return Err(absent("fenêtres")) };
        for case in [petit, large] {
            self.style(case, souple())?;
        }
        let haut = |px: f64| css! { "margin-top" => ECART, "flex-grow" => 0, "flex-shrink" => 0, "flex-basis" => px };
        self.b_match(large, &defile)?;
        self.b_joueurs(large, haut(HAUT_JOUEURS))?;
        self.b_absents(large, haut(HAUT_ABSENTS))?;
        let b = self.boite(petit, pleine(), &[])?;
        let noms = [self.tx("Le match", "The match"), self.tx("Les joueurs", "The players")];
        let css = css! { "position" => "absolute", "top" => 0, "left" => 0, "height" => 32, "align-items" => "center" };
        let pages = self.q_onglets(b, &noms, css, 40.0)?;
        self.b_match(pages[0], &defile)?;
        self.b_joueurs(pages[1], css! { "margin-top" => 0 })?;
        self.b_absents(pages[1], css! { "margin-top" => ECART })?;

        self.un_seul_mode(page)?;
        for ((z, case), n) in ZOOM.into_iter().zip(cases).zip(RENCONTRES) {
            let p = if z.is_some() { self.o.t.cloner(page, case, None)? } else { page };
            for r in self.o.t.parcours(Some(p)) {
                if self.o.t.nom(r) == defile {
                    self.style(r, css! { "max-height" => n * LIGNE })?;
                }
            }
            self.w_zoomer(p, z.unwrap_or(1.0))?;
        }
        Ok(())
    }

    // ---------- nos lignes de liste
    /// joueur du onze de FM, « i » avant le nom ; le nom n'est plus coupé (FM : « … » pour un pixel de trop)
    fn b_modele_joueur(&mut self, nom: &str) -> Result<()> {
        let racine = self.o.t.racine().ok_or_else(|| absent(JOUEUR.0))?;
        vider(&mut self.o.t, racine);
        const FM: &str = "_data_display-overview-pitch-indicator-large-teamlineup";
        let r = self.copier(FM, "joueur du terrain", racine, vec![], |t, r| typ(t, r) == "BindingRoot")?;
        self.hi_nommer(r, nom);
        let texte = self.du_nom(Some(r), "text")?;
        let lien = self.o.t.parent_de(texte).filter(|&l| typ(&self.o.t, l) == "NavigableLink").ok_or_else(|| absent(format!("{FM} : nom")))?;
        let rang = self.o.t.parent_de(lien).ok_or_else(|| absent(format!("{FM} : nom")))?;
        self.w_info(rang, "position.Player", None, INFO_JOUEUR)?;
        self.o.t.deplacer(lien, rang, None)?; // le « i » passe devant le nom
        self.style(rang, css! { "align-items" => "center", "max-width" => 240, "flex-shrink" => 0, "overflow" => "visible" })?;
        self.style(lien, css! { "flex-shrink" => 0, "overflow" => "visible" })?;
        garder_classes(&mut self.o.t, texte, |c| !["content-ellipsis", "align-self-stretch", "flex-grow-class"].contains(&c));
        ajouter_classes(&mut self.o.t, texte, &["content-no-wrap"]);
        self.style(texte, css! { "flex-shrink" => 0, "overflow" => "visible" })
    }

    fn b_modele_ligne(&mut self, e: Element, nom: &str) -> Result<()> {
        let r = self.y_ligne_vide(e, nom)?;
        regle_vide(&mut self.o.t, r);
        regles_effets(&mut self.o, r, "")?;
        let css = css! {
            "height" => LIGNE, "align-self" => "stretch", "flex-shrink" => 0, "flex-direction" => "row", "align-items" => "center",
            "border-top-width" => 1, "border-color" => TUILE_LISERE,
        };
        let z = self.boite(r, css, &[])?;
        if e.0 == CONFRONTATION.0 { self.b_confrontation(z)? } else { self.b_ligne_forme(z, e.0 == FORME_DOM.0)? }
        // clic : le rapport du match (jamais pendant un match, comme FM)
        let v = self.hi_si(z, "game.IsViewingMatch", true, vec![])?;
        let support = etendu(&mut self.o, v)?;
        self.q_bouton(z, support, "forme", RAPPORT_MATCH)
    }

    /// V / N / D, logo et adversaire, lieu | score ; en miroir à l'extérieur
    fn b_ligne_forme(&mut self, z: i64, a_gauche: bool) -> Result<()> {
        let (rang, sens) = if a_gauche { ("row", "middle-left") } else { ("row-reverse", "middle-right") };
        self.style(z, css! { "flex-direction" => rang })?;
        self.q_resultat(z)?;
        let css = css! { "flex-shrink" => 0, "margin-left" => 8, "margin-right" => 8 };
        let rm = self.remap(z, &[("team", "fixture.TeamOpponent", EQUIPE)], css)?;
        self.q_logo(rm, 20.0)?;
        let css = css! { "flex-shrink" => 1, "min-width" => 0, "text-align" => sens };
        self.texte_lie("fixture.TeamOpponent.Name", z, &TEXTE_LIGNE, css)?;
        self.texte_lie("fixture.MatchVenueShort", z, &GRIS, css! { "flex-shrink" => 0, "margin-left" => 6, "margin-right" => 6 })?;
        self.boite(z, css! { "flex-grow" => 1 }, &[])?;
        self.texte_lie("fixture.ResultLinkableNoSpaces", z, &FORT, css! { "flex-shrink" => 0 })?;
        Ok(())
    }

    /// date | domicile, score (vert : gagné par l'équipe qui reçoit cette fois), extérieur | compétition
    fn b_confrontation(&mut self, z: i64) -> Result<()> {
        const DATE: &str = "PreviousMeetingsTileRow_4x2";
        let x = self.texte_de(DATE, "01/11/24", z, &GRIS_LIGNE, css! { "width" => 74, "flex-shrink" => 0 })?;
        let f = self.o.t.sd_mut(x).and_then(|d| va_mut(d, &["TextBinding", "m_visualFunction"])).ok_or_else(|| absent(DATE))?;
        let avec_longueur = |c: &str| [&[c.len() as u8], c.as_bytes()].concat();
        let (ancien, neuf) = (avec_longueur("row.FixtureDate"), avec_longueur("fixture.FixtureDate"));
        let mut args = arguments_de(f)?;
        let mut n = 0;
        for a in args.iter_mut() {
            let (b, k) = remplacer_octets(a, &ancien, &neuf);
            *a = b;
            n += k;
        }
        if n != 1 {
            return Err(absent(format!("{DATE} : date")));
        }
        poser_arguments(f, &args);
        self.texte_lie("fixture.HomeTeam.Name", z, &TEXTE_LIGNE, fus(souple(), css! { "text-align" => "middle-right" }))?;
        let css = css! { "width" => 52, "height" => 20, "flex-shrink" => 0, "margin-left" => 8, "margin-right" => 8 };
        let score = self.remap(z, &[("team", VUE, EQUIPE)], css)?;
        // valeurs : voir q_resultat
        let v = self.b_resultat(score, OP_SUP, 0)?;
        let victoire = self.b_resultat(v, OP_INF_EGAL, 8)?;
        self.b_couleur(victoire, VERT)?;
        for (n, couleur) in [(11, VERT), (9, NUL), (10, ROUGE)] {
            let v = self.b_resultat(score, OP_EGAL, n)?;
            self.b_couleur(v, couleur)?;
        }
        let css = fus(plein(), css! { "text-align" => "middle-center", "color" => [1.0, 1.0, 1.0, 1.0] });
        self.texte_lie("fixture.ResultLinkableNoSpaces", score, &["body-sm-strong", "global-text-primary", "content-no-wrap"], css)?;
        self.texte_lie("fixture.AwayTeam.Name", z, &TEXTE_LIGNE, fus(souple(), css! { "text-align" => "middle-left" }))?;
        let css = css! { "width" => 90, "flex-shrink" => 0, "text-align" => "middle-right" };
        self.texte_lie("fixture.Competition.ShortName", z, &GRIS_LIGNE, css)?;
        Ok(())
    }

    fn b_resultat(&mut self, parent: i64, op: i32, n: i32) -> Result<i64> {
        let v = self.si_entier(parent, "fixture.ResultType", op, n)?;
        etendu(&mut self.o, v)
    }

    fn b_couleur(&mut self, parent: i64, couleur: [f64; 4]) -> Result<()> {
        calque(&mut self.o, self.src, parent, "", css! { "background-color" => couleur, "border-radius" => 2 }, &[])?;
        Ok(())
    }
}

fn marque(t: &Modele) -> bool {
    a_prefixe(t, PREFIXE)
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let nom = c.version(PREFIXE, VERSION);
    let mut pose = true;
    for m in MODELES {
        pose &= a_nom(&c.actuel(m)?.t, &nom);
    }
    if pose {
        return Ok((true, vec!["Avant-match moderne : déjà posé".into()], vec![]));
    }
    let src = c.sources()?;
    let mut ecrits = Vec::new();
    for m in MODELES {
        let mut p = P { remap_de: Some(RAPPORT), ..P::new(c.original(m, &marque)?, &src, c, PREFIXE) };
        match m {
            MODELE => p.b_page(&nom)?,
            _ if m == JOUEUR.0 => p.b_modele_joueur(&nom)?,
            _ => {
                let e = [FORME_DOM, FORME_EXT, CONFRONTATION].into_iter().find(|e| e.0 == m).ok_or_else(|| absent(m))?;
                p.b_modele_ligne(e, &nom)?
            }
        }
        ecrits.extend(ecrire(p.o, Some(&src))?);
    }
    Ok((true, vec!["Avant-match moderne : posé".into()], ecrits))
}

pub fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    c.remettre(&MODELES, &marque)
}
