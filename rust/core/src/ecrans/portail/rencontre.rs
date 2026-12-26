//! Portail, haut du bloc central : le match en vedette (onglets « Prochain match » / « Autres confrontations », photo du
//! stade en fond) et la frise « Calendrier » (3 derniers résultats, 4 prochains matchs).

use super::super::profil_entraineur::Element;
use super::*;
use crate::club_page_bas::{muter_arguments, photo_club};
use crate::salle_trophees as st;
use crate::stade_match::vers_domicile;
use crate::uiargs::{build_args, parse_args};

const JOUES: i32 = 3;
const A_VENIR: i32 = 4;
const HAUT_CARTE: f64 = 136.0;
const HAUT_BANDEAU: f64 = 24.0;
/// px, largeur d'une carte de la frise (min, max) : elles se partagent toute la rangée
const CARTE: (f64, f64) = (122.0, 260.0);
const LOGO: f64 = 92.0;
const LOGO_CARTE: f64 = 36.0;
const LOGO_COMP: f64 = 18.0;
/// opacité de la couleur du club au bord de la tuile, puis fondu
pub(crate) const FORCE_CLUB: f64 = 0.45;
/// opacité de la photo du stade derrière le match
const FORCE_STADE: f64 = 0.30;
/// bandeau d'une carte : opacité en haut, puis à son bord bas (de là, fondu jusqu'en bas de la carte)
const COMP_HAUT: f64 = 0.62;
const COMP_FONDU: f64 = 0.38;
const ACCENT: [f64; 4] = [0.98, 0.65, 0.15, 1.0];
pub(crate) const VERT: [f64; 4] = [0.16, 0.60, 0.34, 1.0];
pub(crate) const NUL: [f64; 4] = [0.42, 0.46, 0.54, 1.0];
pub(crate) const ROUGE: [f64; 4] = [0.76, 0.25, 0.25, 1.0];

/// une carte de la frise ; une pastille V / N / D
pub(super) const CASE: Element = ("TeamCell", "204cd9d792ebd254aa65507568bf56df", "fixture", RENCONTRE);
pub(super) const FORME: Element = ("LastMatchOpponentFlagCell", "4e887f33a864a924fbfb0c42590bd0ab", "teamform", 0);
/// tuile de FM avec onglets (TabGroup)
const ONGLETS: &str = "ClubBoardCompactBlock";
const RECOIT: &str = "fixture.HomeTeam.";
const CAPACITES: (&str, &str) = ("fixture.Stadium.TotalCapacity", "fixture.HomeTeam.Club.MainTeam.Stadium.TotalCapacity");
/// écrans ouverts = l'événement d'un bouton de FM, copié tel quel (tuile, écran)
pub(crate) type Lien = (&'static str, &'static str);
const RAPPORT_ADVERSAIRE: Lien = ("TeamOrOppositionReportTile_2x1", "b96211c5068254e4287314ac009797f1");
pub(crate) const RAPPORT_MATCH: Lien = ("MatchReportTile_2x1", "8923361ae681cbd4eba58f5555d22432");
const APERCU_MATCH: Lien = ("MatchPreviewTile_2x1", "ca3db2b94a68cd84f87322527f5c1f17");
const PROGRAMME: &str = "373351a1f7249424eb22205fc799d1b9";
pub(crate) const CELLULE_COMP: (&str, &str) = ("comp-cell-medium", "161320dc4f4610e459ca7955319dcc29");
/// GradientDirection
const HAUT_EN_BAS: i64 = 0;
pub(crate) const GAUCHE_A_DROITE: i64 = 1;
pub(crate) const DROITE_A_GAUCHE: i64 = 13;
const FRISE: &str = "uipicker-portail-frise-v3";

fn octets_chemin(c: &str) -> Vec<u8> {
    [&[1u8, c.len() as u8], c.as_bytes()].concat()
}

/// ce modèle inclus ouvre-t-il l'écran guid ?
fn vers(t: &Modele, r: i64, guid: &str) -> bool {
    let surcharges = t.elem(r).and_then(|e| e.get("m_SerializedDataOverride")).and_then(Value::as_list).unwrap_or(&[]);
    surcharges.iter().any(|s| {
        va(s, &["m_SerializedData", "rid"])
            .and_then(Value::as_i64)
            .and_then(|rid| t.reference(rid))
            .and_then(|x| va(x, &["data", "Events", "m_bytes"]))
            .and_then(octets)
            .is_some_and(|b| contient(&b, guid))
    })
}

/// texte fixe dans les surcharges d'un modèle inclus
pub(crate) fn texte_inclus(t: &mut Modele, r: i64, texte: &str) {
    let surcharges = t.elem(r).and_then(|e| e.get("m_SerializedDataOverride")).and_then(Value::as_list).unwrap_or(&[]);
    let rids: Vec<i64> = surcharges.iter().filter_map(|s| va(s, &["m_SerializedData", "rid"]).and_then(Value::as_i64)).collect();
    for rid in rids {
        if let Some(sd) = t.reference_mut(rid).and_then(|x| x.get_mut("data")).filter(|d| d.get("TextBinding").is_some()) {
            fixer_texte(sd, texte);
        }
    }
}

impl P<'_> {
    // ---------- briques
    /// voile au survol sur `zone`, bouton invisible sur `support` (contexte lu par l'événement)
    pub(crate) fn q_bouton(&mut self, zone: i64, support: i64, nom: &str, lien: Lien) -> Result<()> {
        let carte = classe("carte");
        if !self.o.t.classes(zone).contains(&carte) {
            ajouter_classes(&mut self.o.t, zone, &[&carte]);
            calque(&mut self.o, self.src, zone, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
        }
        let ev = self.vers_ecran(lien.0, lien.1)?;
        bouton_plein(&mut self.o, self.src, support, &format!("{PREFIXE}Match-{nom}"), ev)?;
        Ok(())
    }

    /// logo du club ou drapeau, selon `team` ; TeamIcon64px de FM à la taille voulue
    pub(crate) fn q_logo(&mut self, parent: i64, taille: f64) -> Result<()> {
        let css = css! {
            "width" => taille, "height" => taille, "flex-shrink" => 0, "justify-content" => "center", "align-items" => "center",
        };
        let b = self.boite(parent, css, &[])?;
        let r = self.copier("TeamIcon64px", "logo", b, vec![], |t, r| typ(t, r) == "BindingExpect")?;
        poser_classes(&mut self.o.t, r, &[]);
        for x in self.o.t.parcours(Some(r)) {
            if self.o.t.template_alias(x) == "ClubIcon" {
                poser_classes(&mut self.o.t, x, &["siimage"]);
                self.style(x, css! { "width" => taille, "height" => taille })?;
            }
        }
        Ok(())
    }

    pub(crate) fn q_pastille(&mut self, parent: i64, lettre: &str, couleur: [f64; 4], css: Css) -> Result<()> {
        let base = css! {
            "width" => 22, "height" => 22, "border-radius" => 2, "flex-shrink" => 0, "align-items" => "center",
            "justify-content" => "center", "background-color" => couleur,
        };
        let b = self.boite(parent, fus(base, css), &[])?;
        self.texte_fixe(lettre, b, &["body-sm-strong"], css! { "color" => [1.0, 1.0, 1.0, 1.0], "text-align" => "middle-center" })?;
        Ok(())
    }

    /// victoire, nul, défaite
    pub(crate) fn q_lettres(&self) -> [String; 3] {
        [self.tx("V", "W"), self.tx("N", "D"), self.tx("D", "L")]
    }

    /// « mer. 17 mars » : le texte de FM (jour abrégé, jour et mois) sur fixture.FixtureDate
    fn q_date(&mut self, parent: i64, classes: &[&str], css: Css) -> Result<()> {
        self.texte_de("FixtureRow", "Day MM:DD", parent, classes, css)?;
        Ok(())
    }

    // ---------- le match en vedette
    /// le dégradé de la barre de FM : une couleur (chemin), opacité début / fin
    pub(crate) fn q_degrade(&mut self, zone: i64, couleur: &str, sens: i64, force: (f64, f64), css: Css) -> Result<()> {
        let (s, r) = self.trouver("SecondaryNavigationBar", "dégradé du club", |t, r| {
            t.nom(r) == "Club" && t.sd(r).is_some_and(|d| d.get("BindGradientFunc").is_some())
        })?;
        let g = self.o.t.cloner_externe(&s.t, r, zone, None)?;
        vider(&mut self.o.t, g);
        self.o.t.retirer_styles(g);
        poser_classes(&mut self.o.t, g, &[]);
        let sd = self.o.t.sd_mut(g).ok_or_else(|| absent("dégradé du club"))?;
        let mut f = path_arg(sd.get("BindGradientFunc").unwrap_or(&Value::None), couleur)?;
        let mut args = arguments_de(&f)?;
        if args.len() < 3 {
            return Err(absent("dégradé du club : opacités"));
        }
        args[1] = valeur(&args[1], &(force.0 as f32).to_le_bytes())?;
        args[2] = valeur(&args[2], &(force.1 as f32).to_le_bytes())?;
        poser_arguments(&mut f, &args);
        sd.set("BindGradientFunc", f);
        sd.set("name", Value::from(""));
        mettre(&mut self.o.t, g, "GradientDirection", Value::Int(sens));
        sans_clic(&mut self.o.t, g);
        self.style(g, fus(css! { "position" => "absolute" }, css))
    }

    /// fondu aux couleurs du club `chemin`
    pub(crate) fn q_couleur_club(&mut self, tu: i64, chemin: &str, sens: i64, force: (f64, f64), css: Css) -> Result<()> {
        let rm = self.remap(tu, &[("club", chemin, CLUB)], vec![])?;
        let zone = etendu(&mut self.o, rm)?;
        let base = css! { "top" => 0, "bottom" => 0, "width" => pct(45.0), "border-radius" => TUILE_ARRONDI };
        self.q_degrade(zone, "club.TitlebarBackgroundColour", sens, force, fus(base, css))
    }

    /// logo au bord, nom, place au classement et forme (5 derniers matchs, toutes compétitions)
    fn q_equipe_match(&mut self, rangee: i64, chemin: &str, a_gauche: bool) -> Result<()> {
        let css = css! { "flex-direction" => "row", "align-items" => "center" };
        let rm = self.remap(rangee, &[("team", chemin, EQUIPE)], fus(souple(), css))?;
        if a_gauche {
            self.q_logo(rm, LOGO)?;
        }
        let (cote, texte) = if a_gauche { ("flex-start", "middle-left") } else { ("flex-end", "middle-right") };
        let marge = if a_gauche { css! { "margin-left" => 14 } } else { css! { "margin-right" => 14 } };
        let c = self.colonne(rm, fus(fus(souple(), css! { "align-items" => cote }), marge))?;
        let texte = || css! { "max-width" => pct(100.0), "text-align" => texte };
        self.texte_lie("team.Name", c, &GROS_LIGNE, fus(texte(), css! { "font-size" => 26 }))?;
        self.texte_lie("team.Description", c, &GRIS_LIGNE, fus(texte(), css! { "margin-top" => 2, "margin-bottom" => 8 }))?;
        let b = self.boite(c, css! { "height" => 22, "flex-shrink" => 0 }, &[])?;
        self.y_liste_de(b, "team.RecentFormValuesAllComps", FORME, css! { "flex-direction" => "row", "flex-wrap" => "nowrap" })?;
        if !a_gauche {
            self.q_logo(rm, LOGO)?;
        }
        Ok(())
    }

    /// onglets de FM : un clic change le contenu sur place, le 1er est ouvert ; rend une page par nom, sous `haut` px :
    /// les pages, dessinées après les boutons, ne leur prennent pas le clic
    pub(crate) fn q_onglets(&mut self, parent: i64, noms: &[String], css_boutons: Css, haut: f64) -> Result<Vec<i64>> {
        let tg = self.copier(ONGLETS, "onglets", parent, vec![], |t, r| typ(t, r) == "TabGroup")?;
        poser_classes(&mut self.o.t, tg, &[]);
        let css = css! { "position" => "absolute", "left" => 0, "right" => 0, "top" => 0, "bottom" => 0, "flex-direction" => "column" };
        self.style(tg, css)?;
        let boutons = self.du_nom(Some(tg), "TabButtons")?;
        let contenu = self.du_nom(Some(tg), "TabsContent")?;
        self.style(boutons, css_boutons)?;
        let css = css! { "width" => pct(100.0), "margin-top" => haut, "flex-direction" => "column" };
        self.style(contenu, fus(souple(), css))?;
        while self.o.t.enfants(boutons).len() < noms.len() {
            let dernier = self.o.t.enfants(boutons).last().copied().ok_or_else(|| absent(format!("{ONGLETS} : boutons")))?;
            self.o.t.cloner(dernier, boutons, None)?;
        }
        for (i, b) in self.o.t.enfants(boutons).into_iter().enumerate() {
            match noms.get(i) {
                Some(n) => texte_inclus(&mut self.o.t, b, n),
                None => self.o.t.retirer(b),
            }
        }
        vider(&mut self.o.t, contenu);
        // jamais en absolu : FM change la position au clic (page à 0 de haut, tout tassé)
        let css = || css! { "width" => pct(100.0), "overflow" => "hidden", "flex-direction" => "column" };
        noms.iter().map(|_| self.boite(contenu, fus(souple(), css()), &[])).collect()
    }

    /// le bloc « Compétition » de FM tel quel, sur la compétition du prochain match au lieu de celle du menu
    fn q_confrontations(&mut self, page: i64) -> Result<()> {
        let col = || css! { "align-self" => "stretch", "flex-direction" => "column" };
        let css = fus(col(), css! { "padding-left" => 14, "padding-right" => 14, "padding-bottom" => 10 });
        let rm = self.remap(page, &[("comp", "fixture.Competition", COMPETITION)], fus(souple(), css))?;
        let rm = self.remap(rm, &[("year", "comp.CurrentYear.PropertyValue", 0)], fus(souple(), col()))?;
        self.nomme(BLOC, "HasStagesBindableSwitch", rm, vec![])?;
        Ok(())
    }

    /// photo du stade du club qui reçoit (la même que la page Club), très pâle ; club sans photo, terrain neutre ou autre
    /// stade (capacité différente) : rien
    pub(crate) fn q_stade(&mut self, parent: i64, force: f64) -> Result<i64> {
        let v = visible_identique(&mut self.o, self.src, parent, CAPACITES.0, CAPACITES.1, "")?;
        let chez_lui = etendu(&mut self.o, v)?;
        let im = photo_club(self.c.l, &mut self.o.t, &mut self.o.f, chez_lui, Some(0))?.ok_or_else(|| absent("photo du stade"))?;
        vers_domicile(&mut self.o.t, im, RECOIT)?;
        sans_clic(&mut self.o.t, im);
        self.style(im, css! { "opacity" => force })?;
        Ok(chez_lui)
    }

    pub(super) fn q_match(&mut self, parent: i64) -> Result<()> {
        let tu = self.tuile(parent, fus(souple(), css! { "margin-bottom" => 0, "padding" => 0, "overflow" => "hidden" }))?;
        // `fixture` = le nom que lisent les textes de FM recopiés ; vide sans match : seul le titre reste
        let col = || css! { "align-self" => "stretch", "flex-direction" => "column" };
        let rm = self.remap(tu, &[("fixture", "team.NextFixture", RENCONTRE)], fus(souple(), col()))?;
        let v = self.m_si(rm, "team.NextFixture", false, vec![])?;
        let zone = etendu(&mut self.o, v)?;
        let noms = [self.tx("Prochain match", "Next match"), self.tx("Autres confrontations", "Other fixtures")];
        let css = css! {
            "position" => "absolute", "top" => 8, "right" => 14, "height" => 36, "align-items" => "center", "padding-left" => 6,
            "padding-right" => 6, "border-radius" => CARTE_ARRONDI, "background-color" => [1.0, 1.0, 1.0, 0.12],
        };
        let &[page, autres] = self.q_onglets(zone, &noms, css, 0.0)?.as_slice() else { return Err(absent("onglets")) };
        // stade et couleurs : dans « Prochain match » seulement, jusqu'en haut de la tuile ; les boutons passent donc après
        let boutons = self.du_nom(Some(zone), "TabButtons")?;
        let groupe = self.o.t.parent_de(boutons).ok_or_else(|| absent("onglets"))?;
        self.o.t.deplacer(boutons, groupe, None)?;
        for p in [page, autres] {
            self.style(p, css! { "padding-top" => 52 })?;
        }
        let b = self.boite(page, vec![], &[])?;
        let fond = etendu(&mut self.o, b)?;
        self.q_stade(fond, FORCE_STADE)?;
        let force = (FORCE_CLUB, 0.0);
        self.q_couleur_club(fond, "fixture.HomeTeam.ClubForObjectLookupData", GAUCHE_A_DROITE, force, css! { "left" => 0 })?;
        self.q_couleur_club(fond, "fixture.AwayTeam.ClubForObjectLookupData", DROITE_A_GAUCHE, force, css! { "right" => 0 })?;
        self.q_confrontations(autres)?;
        let corps = self.boite(page, fus(fus(souple(), col()), css! { "padding" => 14, "padding-top" => 0 }), &[])?;
        let css = css! { "flex-direction" => "row", "align-items" => "center", "align-self" => "stretch" };
        let lg = self.boite(corps, fus(souple(), css), &[])?;
        self.q_equipe_match(lg, "fixture.HomeTeam", true)?;
        let css = css! { "flex-shrink" => 0, "align-items" => "center", "margin-left" => 16, "margin-right" => 16, "min-width" => 180 };
        let c = self.colonne(lg, css)?;
        self.texte_lie("team.NextMatchDaysText", c, &GRIS, vec![])?;
        self.texte_lie("fixture.KickoffTime", c, &GROS_LIGNE, css! { "font-size" => 48, "text-align" => "middle-center" })?;
        self.q_date(c, &GRIS, vec![])?;
        self.texte_lie("team.NextMatchLocationString", c, &FORT, css! { "margin-top" => 4 })?;
        self.texte_lie("fixture.Stadium.NameForComp", c, &GRIS_LIGNE, css! { "max-width" => 320, "text-align" => "middle-center" })?;
        self.q_equipe_match(lg, "fixture.AwayTeam", false)?;

        let adversaire = [("team", "fixture.TeamOpponent", EQUIPE)];
        let adverse = self.remap(corps, &adversaire, css! { "align-self" => "center", "flex-shrink" => 0 })?;
        let v = self.m_si(adverse, "team.HasTeamReport", false, vec![])?;
        let css = css! {
            "flex-direction" => "row", "align-items" => "center", "padding" => 8, "border-radius" => CARTE_ARRONDI,
            "background-color" => [1.0, 1.0, 1.0, 0.08],
        };
        let f = self.boite(v, css, &[])?;
        let texte = self.tx("Formation adverse :", "Opposition formation:");
        self.texte_fixe(&texte, f, &GRIS, css! { "margin-right" => 6 })?;
        self.texte_lie("team.MostUsedFormation", f, &FORT, vec![])?;

        // toute la tuile ouvre le rapport sur l'adversaire (devant le contenu : les noms de FM sont des liens)
        let s = self.remap(page, &adversaire, vec![])?;
        let support = etendu(&mut self.o, s)?;
        self.q_bouton(page, support, "adversaire", RAPPORT_ADVERSAIRE)?;
        self.q_apercu(page, adverse)?;

        // l'en-tête par-dessus le bouton, transparent à la souris
        let css = css! {
            "position" => "absolute", "left" => 0, "right" => 0, "top" => 0, "height" => 52, "flex-direction" => "row",
            "align-items" => "center", "padding-left" => 14, "padding-right" => 14,
        };
        let tete = self.boite(rm, css, &[])?;
        let titre = self.tx("PROCHAIN MATCH", "NEXT MATCH");
        self.texte_fixe(&titre, tete, &STYLE_TITRE, css! { "flex-shrink" => 0, "color" => [1.0, 1.0, 1.0, 1.0] })?;
        let v = self.m_si(tete, "team.NextFixture", false, fus(souple(), css! { "justify-content" => "center" }))?;
        let lg = self.boite(v, css! { "flex-direction" => "row", "align-items" => "center" }, &[])?;
        let css = css! { "flex-direction" => "row", "align-items" => "center", "margin-left" => 14, "flex-shrink" => 1, "min-width" => 0 };
        let p = self.boite(lg, css, &[])?;
        let maps = [("comp", "fixture.Competition", COMPETITION), ("primarytext", "fixture.Competition.Name", 0)];
        self.cellule(p, CELLULE_COMP.0, CELLULE_COMP.1, &maps, vec![])?;
        // le tour : FM demande la variable stringtype = nocomp (sinon il répète la compétition)
        let tour = self.copier("UpcomingMatchBlock", "tour", p, css! { "margin-left" => 8 }, |t, r| typ(t, r) == "BindingVariables")?;
        for x in self.o.t.parcours(Some(tour)) {
            if typ(&self.o.t, x) == "SIText" {
                poser_classes(&mut self.o.t, x, &FORT_LIGNE);
            }
        }
        self.p_laisser_passer(tete);
        Ok(())
    }

    /// match à venir : tout le bloc ouvre l'avant-match ; la pastille « Formation adverse » garde le rapport sur l'adversaire
    fn q_apercu(&mut self, page: i64, adverse: i64) -> Result<()> {
        let v = self.m_si(page, "fixture.HasResult", true, vec![])?;
        let v = etendu(&mut self.o, v)?;
        self.q_bouton(page, v, "apercu", APERCU_MATCH)?;
        // calque de la même taille que la pastille, au même endroit : copie aux textes invisibles
        let css = css! {
            "position" => "absolute", "left" => 14, "right" => 14, "bottom" => 14, "flex-direction" => "column", "align-items" => "center",
        };
        let bas = self.boite(v, css, &[])?;
        sans_clic(&mut self.o.t, bas);
        let copie = self.o.t.cloner(adverse, bas, None)?;
        for x in self.o.t.parcours(Some(copie)) {
            sans_clic(&mut self.o.t, x);
            if typ(&self.o.t, x) == "SIText" {
                self.style(x, css! { "opacity" => 0 })?;
            }
        }
        let visible = self.cherche(Some(copie), "pastille de l'adversaire", |t, r| typ(t, r) == "SIVisible")?;
        let cadre = *self.o.t.enfants(visible).first().ok_or_else(|| absent("pastille de l'adversaire"))?;
        self.style(cadre, css! { "background-color" => [0.0, 0.0, 0.0, 0.0] })?;
        self.q_bouton(cadre, cadre, "rapport-adversaire", RAPPORT_ADVERSAIRE)
    }

    // ---------- la frise
    pub(super) fn q_calendrier(&mut self, parent: i64) -> Result<()> {
        let tu = self.tuile(parent, fus(souple(), css! { "margin-bottom" => 0, "padding" => 12, "overflow" => "hidden" }))?;
        let tete = self.rangee(tu, css! { "align-items" => "center", "justify-content" => "space-between", "margin-bottom" => 8 })?;
        let titre = self.tx("CALENDRIER", "FIXTURES");
        self.texte_fixe(&titre, tete, &STYLE_TITRE, css! { "flex-shrink" => 0 })?;
        let lien = self.copier(BLOC, "lien du programme", tete, vec![], |t, r| t.template_alias(r) == "title-link" && vers(t, r, PROGRAMME))?;
        let texte = self.tx("Tout le programme", "Full schedule");
        self.q_lien_discret(lien, Some(&texte))?;

        // Team.FixtureList suit previousamount / futureamount
        let variables = |t: &Modele, r: i64| t.sd(r).and_then(|d| d.get("ValueVariables")).and_then(Value::as_list).map(<[Value]>::to_vec).unwrap_or_default();
        let v = self.copier(BLOC, "fenêtre du programme", tu, vec![], |t, r| {
            typ(t, r) == "BindingVariables" && variables(t, r).iter().any(|x| txt(x, "m_name") == "previousamount")
        })?;
        vider(&mut self.o.t, v);
        fixer_classes(&mut self.o.t, v, &[]);
        self.style(v, pleine())?;
        let mut vars = variables(&self.o.t, v);
        for x in vars.iter_mut() {
            let n = match txt(x, "m_name").as_str() {
                "previousamount" => JOUES,
                "futureamount" => A_VENIR,
                _ => continue,
            };
            poser(x, &["m_scopeValue", "m_serializedData"], Value::from(format!("Int|{n}|")));
        }
        sd_set(&mut self.o.t, v, "ValueVariables", Value::List(vars));
        // centrée : si la fenêtre est étroite, ce sont les matchs les plus loin d'aujourd'hui qui sortent
        let css = css! {
            "flex-direction" => "row", "flex-wrap" => "nowrap", "align-self" => "stretch", "justify-content" => "center",
            "align-items" => "stretch", "overflow" => "hidden",
        };
        let w = self.y_liste_de(v, "Team.FixtureList", CASE, fus(css, souple()))?;
        // les cartes se partagent la largeur (l'élément de la liste est créé par FM : règle sur les enfants directs)
        poser_classes(&mut self.o.t, w, &[FRISE]);
        brancher_feuille(&mut self.o, w);
        let un = || vec![(2, Value::Float(1.0))];
        let props = vec![(131084, un()), (131085, un()), (131082, vec![px(0.0)]), (131097, vec![px(CARTE.0)]), (131095, vec![px(CARTE.1)])];
        regle(&mut self.o, &[(&format!(".{FRISE}"), false), ("*", true)], props, None, 0)
    }

    // ---------- les modèles libres
    /// valeurs de TeamFormBarChartDataCollection (barres de forme de FM) : 0 défaite, 2 nul, 3 victoire
    pub(super) fn q_forme_modele(&mut self) -> Result<()> {
        let r = self.q_ligne_vide(FORME, "forme")?;
        let [v, n, d] = self.q_lettres();
        for (val, lettre, couleur) in [(3, v, VERT), (2, n, NUL), (0, d, ROUGE)] {
            let c = self.si_entier(r, "teamform", OP_EGAL, val)?;
            self.q_pastille(c, &lettre, couleur, css! { "margin-right" => 5 })?;
        }
        Ok(())
    }

    fn q_ligne_vide(&mut self, e: Element, nom: &str) -> Result<i64> {
        let r = self.y_ligne_vide(e, &format!("{PREFIXE}Match-{nom}"))?;
        regle_vide(&mut self.o.t, r);
        Ok(r)
    }

    /// fixture.ResultType selon MatchResultDataCollection (icône de FM) : 1 à 8 et 11 victoire, 9 nul, 10 défaite
    pub(crate) fn q_resultat(&mut self, parent: i64) -> Result<()> {
        const TYPE: &str = "fixture.ResultType";
        let [v, n, d] = self.q_lettres();
        let c = self.si_entier(parent, TYPE, OP_SUP, 0)?;
        let c = self.si_entier(c, TYPE, OP_INF_EGAL, 8)?;
        self.q_pastille(c, &v, VERT, vec![])?;
        for (val, lettre, couleur) in [(11, &v, VERT), (9, &n, NUL), (10, &d, ROUGE)] {
            let c = self.si_entier(parent, TYPE, OP_EGAL, val)?;
            self.q_pastille(c, lettre, couleur, vec![])?;
        }
        Ok(())
    }

    fn q_logo_competition(&mut self, parent: i64) -> Result<()> {
        let (s, r) = self.trouver(st::SOURCE_LOGO, "logo de la compétition", |t, r| typ(t, r) == "SIImage")?;
        let im = self.o.t.cloner_externe(&s.t, r, parent, None)?;
        self.o.t.retirer_styles(im);
        if let Some(sd) = self.o.t.sd_mut(im) {
            muter_arguments(sd, b"GraphicsUtils+ResourceType", &mut |raw| {
                let mut args = parse_args(raw)?;
                for a in args.iter_mut() {
                    // l'image et les 3 couleurs des logos dessinés par FM
                    let j = arg_type(a)?.1;
                    let texte = String::from_utf8_lossy(&a[j..]).into_owned();
                    if let Some((_, suite)) = texte.split_once("comp.") {
                        *a = valeur(a, &octets_chemin(&format!("fixture.Competition.{suite}")))?;
                    }
                }
                Ok(build_args(&args))
            })?;
        }
        sans_clic(&mut self.o.t, im);
        self.style(im, css! { "width" => LOGO_COMP, "height" => LOGO_COMP, "flex-shrink" => 0, "margin-right" => 6 })
    }

    /// bandeau à la couleur de la compétition (logo, nom court, date, D / E), puis l'adversaire et le score
    pub(super) fn q_carte_modele(&mut self) -> Result<()> {
        let r = self.q_ligne_vide(CASE, "carte")?;
        regles_effets(&mut self.o, r, "")?;
        self.q_regles_fm()?;
        let css = css! {
            "align-self" => "stretch", "height" => HAUT_CARTE, "flex-shrink" => 0, "margin-left" => 3, "margin-right" => 3,
            "border-radius" => CARTE_ARRONDI, "flex-direction" => "column", "overflow" => "hidden",
        };
        let b = self.boite(r, css, &[style::ALTERNEE])?;
        let rangee = || css! { "flex-direction" => "row", "align-items" => "center" };
        let css = css! {
            "height" => HAUT_BANDEAU, "align-self" => "stretch", "flex-shrink" => 0, "padding-left" => 6, "padding-right" => 6,
            "overflow" => "hidden",
        };
        let bandeau = self.boite(b, fus(rangee(), css), &[])?;
        const COULEUR_COMP: &str = "fixture.Competition.SecondaryColor"; // la 1re est souvent du blanc
        let bords = || css! { "left" => 0, "right" => 0, "top" => 0, "bottom" => 0 };
        self.q_degrade(bandeau, COULEUR_COMP, HAUT_EN_BAS, (COMP_HAUT, COMP_FONDU), bords())?;
        self.q_logo_competition(bandeau)?;
        self.texte_lie("fixture.Competition.ShortName", bandeau, &FORT_LIGNE, fus(souple(), css! { "text-align" => "middle-left" }))?;
        self.q_date(bandeau, &PETIT_LIGNE, css! { "flex-shrink" => 0 })?;
        self.texte_lie("fixture.MatchVenueShort", bandeau, &FORT, css! { "margin-left" => 5, "flex-shrink" => 0 })?;

        let css = css! { "align-items" => "center", "justify-content" => "space-around", "padding" => 6 };
        let corps = self.boite(b, fus(pleine(), css), &[])?;
        self.q_degrade(corps, COULEUR_COMP, HAUT_EN_BAS, (COMP_FONDU, 0.0), bords())?;
        // `team` = l'adversaire pour le logo seulement : ailleurs dans la carte, c'est celui de la page
        let rm = self.remap(corps, &[("team", "fixture.TeamOpponent", EQUIPE)], css! { "flex-shrink" => 0 })?;
        self.q_logo(rm, LOGO_CARTE)?;
        let css = css! { "max-width" => pct(100.0), "text-align" => "middle-center" };
        self.texte_lie("fixture.TeamOpponent.Name", corps, &PETIT_LIGNE, css)?;
        let mut cases = [0; 2];
        for (i, case) in cases.iter_mut().enumerate() {
            let v = self.m_si(corps, "fixture.HasResult", i == 1, vec![])?;
            *case = self.boite(v, fus(rangee(), css! { "justify-content" => "center" }), &[])?;
        }
        let [joue, a_venir] = cases;
        self.texte_lie("fixture.ResultLinkableNoSpaces", joue, &GROS_LIGNE, css! { "font-size" => 20, "margin-right" => 8 })?;
        self.q_resultat(joue)?;
        self.texte_lie("fixture.KickoffTime", a_venir, &GROS_LIGNE, css! { "font-size" => 20 })?;

        // le prochain match : mêmes équipes et même compétition que team.NextFixture, pas encore joué ; après le bandeau,
        // qui cacherait le haut du cadre
        let v = self.m_si(b, "fixture.HasResult", true, vec![])?;
        let mut v = etendu(&mut self.o, v)?;
        for cote in ["HomeTeam", "AwayTeam", "Competition"] {
            let (x, y) = (format!("fixture.{cote}.UniqueId"), format!("team.NextFixture.{cote}.UniqueId"));
            let w = visible_identique(&mut self.o, self.src, v, &x, &y, "")?;
            v = etendu(&mut self.o, w)?;
        }
        let css = css! { "border-width" => 2, "border-color" => ACCENT, "background-color" => [ACCENT[0], ACCENT[1], ACCENT[2], 0.08] };
        calque(&mut self.o, self.src, v, "", css, &[])?;
        // clic : joué = rapport du match, à venir = avant-match
        for (inverse, nom, lien) in [(false, "rapport", RAPPORT_MATCH), (true, "apercu", APERCU_MATCH)] {
            let v = self.m_si(b, "fixture.HasResult", inverse, vec![])?;
            let support = etendu(&mut self.o, v)?;
            self.q_bouton(b, support, nom, lien)?;
        }
        Ok(())
    }
}
