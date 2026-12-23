//! Club > Historique > Vue d'ensemble, version moderne (essai Python essai_histoire_ensemble v2) :
//!   [ club : stade fondu dans la couleur du club | salle des trophées, totaux, « Ouvrir la salle » ]
//!   [ frise : courbe du championnat de FM + comparaison                                             ]
//!   [ Records | Meilleur onze + meilleure note | Événements marquants | Entraîneurs                  ]
//! Construit par-dessus la page de club_histoire v8, refaite en mémoire : ses blocs sont déplacés, pas refaits.
//! CityOfBirthSelectionDropdownRow (modèle de FM cité par rien) = un trophée.
//! `Club.LeagueHistory` reste vide pendant une partie (vu en jeu) : pas de cases de saisons sous la courbe.
//! Les méthodes `h_` servent aussi à honneurs.rs et club_ensemble.rs.

use super::portail::GAUCHE_A_DROITE;
use super::prets::RAPPORT;
use super::profil_entraineur::Element;
use super::*;
use crate::club_histoire as ch;
use crate::salle_trophees as st;
use crate::staff::path_arg;

const VERSION: i64 = 3;
pub(super) const ECART: f64 = 12.0;
pub(super) const MARGE: f64 = 14.0;
/// px, rangée du haut
const HAUT: f64 = 336.0;
/// % de la largeur
const PART_CLUB: f64 = 30.0;
/// voile noir sur la couleur du club : texte blanc lisible sur un club clair
pub(super) const VOILE: f64 = 0.30;
/// couleur du club : opacité à gauche / à droite
pub(super) const FONDU: (f64, f64) = (1.0, 0.10);
const COURBE: f64 = 124.0;
const CARTE: f64 = 196.0;
const IMAGE: f64 = 128.0;
/// barre de défilement
const BARRE: f64 = 14.0;
pub(super) const DORE: [f64; 4] = [0.96, 0.77, 0.26, 1.0];
pub(super) const BLANC: [f64; 4] = [1.0, 1.0, 1.0, 1.0];
pub(super) const BLANC_DOUX: [f64; 4] = [1.0, 1.0, 1.0, 0.80];

const PREFIXE: &str = "UIPickerEnsembleHistoire";
const BASE: &str = "UIPickerHistoire-v8";
const HONNEURS_CHEMIN: &str = "teamcontainer.HistoryHonours.HistoryHonoursList";
pub(super) const CHEMIN_EQUIPE: &str = "teamcontainer.MainTeam";
pub(super) const EQUIPE: i64 = 1145176088;
pub(super) const CLUB: i64 = 1145176067;
pub(super) const T_HONNEUR: i64 = 1850369140;
const TROPHEE: Element = ("CityOfBirthSelectionDropdownRow", "8b252955033da3b49be66c87700130c4", "row", T_HONNEUR);
const COURBE_FM: &str = "ClubHistoryBlock";
pub(super) const HONNEURS: &str = "ClubHistoryHonours_4x4";
const NOTE: &str = "ClubHistoryBestXI_4x2";

pub(super) const GRIS: [&str; 2] = ["body-sm", "global-text-secondary"];
pub(super) const GRIS_LIGNE: [&str; 4] = ["body-sm", "global-text-secondary", "content-no-wrap", "content-ellipsis"];
pub(super) const NOM_LIGNE: [&str; 4] = ["body-md-strong", "global-text-primary", "content-no-wrap", "content-ellipsis"];

pub(crate) fn souple() -> Css {
    css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "min-height" => 0 }
}

pub(super) fn bords() -> Css {
    css! { "left" => 0, "right" => 0, "top" => 0, "bottom" => 0 }
}

/// (donnée de teamcontainer.HistoryHonours, français, anglais) ; FM ne compte là que ses « major honours »
pub(super) const TOTAUX: [(&str, &str, &str); 3] = [
    ("AllHonoursCount", "titres majeurs", "major honours"),
    ("LeagueWinnersCount", "championnats", "league titles"),
    ("CupWinnersCount", "coupes", "cups"),
];

impl P<'_> {
    // ---------- briques communes aux pages du club
    pub(super) fn hi_sous(&self, racine: i64, quoi: &str, pred: impl Fn(&Modele, i64) -> bool) -> Result<i64> {
        self.cherche(Some(racine), quoi, pred)
    }

    pub(crate) fn hi_racine(&self) -> Result<i64> {
        self.o.t.racine().and_then(|r| self.o.t.enfants(r).first().copied()).ok_or_else(|| absent("racine"))
    }

    /// texte de FM -> style du titre des tuiles de FM ; `texte` : à la place du sien
    pub(super) fn hi_titre(&mut self, x: i64, texte: Option<&str>) {
        poser_classes(&mut self.o.t, x, &STYLE_TITRE);
        if let (Some(texte), Some(sd)) = (texte, self.o.t.sd_mut(x)) {
            fixer_texte(sd, texte);
        }
    }

    /// la zone ouvre la page de la tuile de FM `modele` : son événement, tel quel (voile au survol)
    pub(super) fn hi_ouvre(&mut self, zone: i64, modele: &str) -> Result<()> {
        let s = self.source(modele)?;
        let ev = s
            .t
            .toutes_refs()
            .filter_map(|r| va(r, &["data", "Events"]))
            .find(|e| e.get("m_bytes").and_then(octets).is_some_and(|b| !b.is_empty()))
            .filter(|e| e.get("m_bytes").and_then(octets).is_some_and(|b| contient(&b, "teamcontainer")))
            .cloned()
            .ok_or_else(|| absent(format!("{modele} : bouton")))?;
        ajouter_classes(&mut self.o.t, zone, &[&classe("carte")]);
        calque(&mut self.o, self.src, zone, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
        let rm = self.remap(zone, &[("team", CHEMIN_EQUIPE, EQUIPE)], vec![])?; // lu par la tuile du onze
        let support = etendu(&mut self.o, rm)?;
        bouton_plein(&mut self.o, self.src, support, &format!("{}-{modele}", self.prefixe), ev)?;
        Ok(())
    }

    /// le titre `x`, à la même place, cliquable
    pub(super) fn hi_titre_lien(&mut self, x: i64, modele: &str) -> Result<()> {
        let parent = self.o.t.parent_de(x).ok_or_else(|| absent("titre"))?;
        let rang = self.o.t.enfants(parent).iter().position(|&k| k == x);
        let css = css! {
            "flex-shrink" => 0, "align-self" => "flex-start", "padding" => 4, "margin-right" => 10, "border-radius" => CARTE_ARRONDI,
        };
        let zone = self.boite_en(parent, css, &[], "", rang)?;
        self.o.t.deplacer(x, zone, None)?;
        regle_vide(&mut self.o.t, x);
        self.hi_titre(x, None);
        self.hi_ouvre(zone, modele)
    }

    pub(super) fn hi_sans_cadre(&mut self, r: i64) {
        garder_classes(&mut self.o.t, r, |c| !c.starts_with("siblock"));
    }

    /// (longueur, nombre) « 12 titres majeurs  3 championnats  5 coupes »
    pub(super) fn hi_totaux(&mut self, ligne: i64, nombre: &[&str], libelle: (&[&str], Css), ecarts: (f64, f64)) -> Result<()> {
        for (chemin, fr, en) in TOTAUX {
            let css = css! { "color" => DORE, "margin-right" => ecarts.0 };
            self.texte_lie(&format!("teamcontainer.HistoryHonours.{chemin}"), ligne, nombre, css)?;
            let texte = self.tx(fr, en);
            self.texte_fixe(&texte, ligne, libelle.0, fus(libelle.1.clone(), css! { "margin-right" => ecarts.1 }))?;
        }
        Ok(())
    }

    /// la même page dans les 3 tailles : plus grande que sa place puis réduite d'autant
    pub(super) fn hi_tailles(&mut self, tout: i64, nom: &str) -> Result<i64> {
        let parent = self.o.t.parent_de(tout).ok_or_else(|| absent("page"))?;
        let sw = self.aiguillage(None, parent, nom)?;
        fixer_classes(&mut self.o.t, sw, &["flex-grow-class"]);
        for z in ZOOM {
            let case = self.boite(sw, vec![], &["flex-grow-class"])?;
            let c = self.o.t.cloner(tout, case, None)?;
            if let Some(z) = z {
                self.reduire(c, z, z, vec![])?;
                self.echelle(c, z, z)?;
            }
        }
        self.o.t.retirer(tout);
        Ok(sw)
    }

    /// SIVisible sur une donnée directe, sur toute la largeur
    pub(crate) fn hi_si(&mut self, parent: i64, chemin: &str, inverse: bool, css: Css) -> Result<i64> {
        let v = self.si(parent, chemin, inverse)?;
        self.style(v, fus(css! { "align-self" => "stretch" }, css))?;
        Ok(v)
    }

    /// image d'une compétition ; ids 1 à 7 = continents : FM montrerait leur logo
    pub(super) fn hi_image(&mut self, cadre: i64, taille: f64) -> Result<()> {
        let (logo, logo_r) = self.trouver(st::SOURCE_LOGO, "SIImage", st::est_logo)?;
        let v = self.si_entier(cadre, "row.Competition.UniqueId", st::OP_SUPERIEUR, st::ID_MAX_CONTINENT)?;
        st::image(&mut self.o, &logo, logo_r, v, taille)
    }

    /// nom de la compétition, sur une ligne -> la bulle au survol
    pub(super) fn hi_nom_survol(&mut self, parent: i64, largeur: f64) -> Result<i64> {
        let (survol, survol_r) = self.trouver(st::SOURCE_SURVOL, "zone de survol", st::est_survol)?;
        let (zone, bulle) = st::zone_survol(self.c.l, &mut self.o, &survol, survol_r, parent, 22.0)?;
        let css = css! { "text-align" => "middle-center", "flex-shrink" => 0, "max-width" => largeur };
        self.texte_lie("row.Competition.Name", zone, &NOM_LIGNE, css)?;
        bulle.ok_or_else(|| absent("bulle de survol"))
    }

    // ---------- la page
    fn hi_page(&mut self, nom: &str) -> Result<()> {
        let tout = self.cherche(None, BASE, |t, r| t.nom(r).starts_with(BASE))?;
        let parties = || absent("parties de club_histoire");
        let enf = |s: &Self, r: i64| s.o.t.enfants(r);
        let &[vieux, rang] = enf(self, tout).as_slice() else { return Err(parties()) };
        let morceaux = enf(self, vieux);
        if morceaux.len() < 3 {
            return Err(parties());
        }
        let (fiche, bande) = (morceaux[morceaux.len() - 3], morceaux[morceaux.len() - 1]);
        // devant : la photo du stade et son voile (absents sans photo)
        let stade = (morceaux.len() == 5).then(|| morceaux[0]);
        let defile = self.hi_sous(bande, "défilement des trophées", |t, r| typ(t, r) == "SIScrollView")?;
        let &[g, m, d] = enf(self, rang).as_slice() else { return Err(absent("colonnes de club_histoire")) };
        let (&[records], &[onze], &[evenements, entraineurs]) = (enf(self, g).as_slice(), enf(self, m).as_slice(), enf(self, d).as_slice())
        else {
            return Err(absent("colonnes de club_histoire"));
        };
        self.hi_nommer(tout, nom);
        let racine = self.hi_racine()?;
        regles_effets(&mut self.o, racine, "")?;

        let haut = self.rangee(tout, css! { "height" => HAUT })?;
        self.hi_club(haut, stade, fiche)?;
        let css = css! { "margin-bottom" => 0, "padding" => MARGE, "overflow" => "hidden" };
        let tu = self.tuile(haut, fus(souple(), css.clone()))?;
        self.hi_salle(tu, defile)?;
        let tu = self.tuile(tout, fus(css.clone(), css! { "margin-top" => ECART }))?;
        self.hi_frise(tu)?;
        let css_bas = css! { "flex-direction" => "row", "align-self" => "stretch", "margin-top" => ECART };
        let bas = self.boite(tout, fus(souple(), css_bas), &[])?;
        let tu = self.tuile(bas, vec![])?;
        self.o.t.deplacer(records, tu, None)?;
        for (i, k) in [tu, onze, evenements, entraineurs].into_iter().enumerate() {
            self.o.t.deplacer(k, bas, None)?;
            self.hi_sans_cadre(k);
            let gauche = if i > 0 { ECART } else { 0.0 };
            self.habiller(k, fus(fus(souple(), css.clone()), css! { "margin-top" => 0, "margin-left" => gauche }))?;
            match i {
                0 => self.hi_records(k)?,
                1 => self.hi_onze(k)?,
                2 => self.hi_evenements(k)?,
                _ => {
                    let x = *enf(self, k).first().ok_or_else(|| absent("entraîneurs"))?;
                    self.hi_titre_lien(x, "ClubManagerHistoryTile_4x4")?;
                }
            }
        }
        self.o.t.retirer(vieux);
        self.o.t.retirer(rang);
        self.hi_tailles(tout, &format!("{PREFIXE}Zoom"))?;
        Ok(())
    }

    pub(crate) fn hi_nommer(&mut self, r: i64, nom: &str) {
        sd_set(&mut self.o.t, r, "name", Value::from(nom));
        sd_set(&mut self.o.t, r, "name_UxmlAttributeFlags", Value::Int(1));
    }

    /// photo du stade, couleur du club pleine à gauche puis fondue, infos par-dessus
    fn hi_club(&mut self, haut: i64, stade: Option<i64>, fiche: i64) -> Result<()> {
        let css = css! {
            "width" => pct(PART_CLUB), "padding" => 0, "margin-bottom" => 0, "margin-right" => ECART, "overflow" => "hidden",
        };
        let tu = self.tuile(haut, css)?;
        if let Some(s) = stade {
            self.o.t.deplacer(s, tu, None)?;
        }
        let rm = self.remap(tu, &[("club", "teamcontainer.MainTeam.Club", CLUB)], vec![])?;
        let zone = etendu(&mut self.o, rm)?;
        self.q_degrade(zone, "club.TitlebarBackgroundColour", GAUCHE_A_DROITE, FONDU, bords())?;
        calque(&mut self.o, self.src, tu, "", css! { "background-color" => [0.0, 0.0, 0.0, VOILE] }, &[])?;
        let css = css! {
            "align-self" => "stretch", "flex-direction" => "column", "padding" => 18, "justify-content" => "space-between",
        };
        let corps = self.boite(tu, fus(souple(), css), &[])?;
        self.o.t.deplacer(fiche, corps, None)?;
        let css = css! {
            "flex-grow" => 1, "flex-shrink" => 1, "justify-content" => "space-between", "flex-direction" => "column",
            "margin-bottom" => 16,
        };
        self.style(fiche, css)?;
        for x in self.o.t.parcours(Some(fiche)) {
            if typ(&self.o.t, x) == "SIText" {
                let doux = self.o.t.classes(x).iter().any(|c| c == "global-text-secondary");
                self.style(x, css! { "color" => if doux { BLANC_DOUX } else { BLANC } })?;
            }
        }
        let nom = self.du_nom(Some(fiche), "ClubInfoNameText")?;
        poser_classes(&mut self.o.t, nom, &["heading-xxl", "content-no-wrap", "content-ellipsis"]);
        let css = css! {
            "color" => BLANC, "white-space" => "normal", "max-width" => pct(75.0), "max-height" => 54, "overflow" => "hidden",
            "flex-shrink" => 0,
        };
        self.texte_lie("teamcontainer.BackgroundFirstSentence", corps, &["body-sm"], css)?;
        Ok(())
    }

    fn hi_salle(&mut self, tu: i64, defile: i64) -> Result<()> {
        let tete = self.rangee(tu, css! { "align-items" => "center", "margin-bottom" => 6 })?;
        let b = self.boite(tete, css! { "flex-grow" => 1 }, &[])?;
        let texte = self.tx("Salle des trophées", "Trophy room");
        self.texte_fixe(&texte, b, &STYLE_TITRE, vec![])?;
        self.hi_totaux(tete, &["body-md-strong"], (&GRIS, vec![]), (5.0, 14.0))?;
        let css = css! {
            "flex-shrink" => 0, "padding" => 8, "border-radius" => CARTE_ARRONDI, "background-color" => [1.0, 1.0, 1.0, 0.08],
        };
        let b = self.boite(tete, css, &[])?;
        let texte = self.tx("Ouvrir la salle", "Open the room");
        self.texte_fixe(&texte, b, &["body-sm-strong", "global-text-primary"], vec![])?;
        self.hi_ouvre(b, HONNEURS)?;
        self.nomme(HONNEURS, "EmptyVisible", tu, vec![])?; // liste vide : le texte de FM

        // le défilement horizontal de club_histoire, avec nos cartes
        let d = self.o.t.cloner(defile, tu, None)?;
        let w = self.hi_sous(d, "liste des trophées", |t, r| typ(t, r) == "WrappedObjectList")?;
        let sd = self.o.t.sd_mut(w).ok_or_else(|| absent("liste des trophées"))?;
        let lien = path_arg(sd.get("VisualFuncBinding").unwrap_or(&Value::None), HONNEURS_CHEMIN)?;
        sd.set("VisualFuncBinding", lien);
        sd.set("ItemParamName", Value::from(TROPHEE.2));
        sd.set(
            "ItemTemplate",
            mapv(vec![("m_AssetGUID", Value::from(TROPHEE.1)), ("m_SubObjectName", Value::from("")), ("m_SubObjectType", Value::from(""))]),
        );
        self.style(d, css! { "height" => HAUT - 2.0 * MARGE - 60.0 + BARRE, "flex-shrink" => 0, "width" => pct(100.0) })
    }

    /// bloc « Histoire » de FM (courbe, comparaison, branche des sélections) sans son texte, monté dans la carte du club
    fn hi_frise(&mut self, tu: i64) -> Result<()> {
        let css = css! { "flex-grow" => 0, "flex-shrink" => 0 };
        let bloc = self.copier(COURBE_FM, "bloc", tu, css, |t, r| typ(t, r) == "ComponentElement")?;
        self.du_nom(Some(bloc), "Background")?;
        let courbe = self.du_nom(Some(bloc), "Chart")?;
        let cadre = self.o.t.parent_de(courbe).ok_or_else(|| absent("courbe"))?;
        for k in self.o.t.enfants(cadre) {
            if k != courbe {
                self.o.t.retirer(k);
            }
        }
        fixer_classes(&mut self.o.t, cadre, &[]);
        let club = self.du_nom(Some(courbe), "Club")?;
        let &[tete, _, legende] = self.o.t.enfants(club).as_slice() else { return Err(absent("parties de la courbe")) };
        for x in [club, tete, legende] {
            regle_vide(&mut self.o.t, x);
        }
        self.style(tete, css! { "align-items" => "center", "margin-bottom" => 6 })?;
        let x = *self.o.t.enfants(tete).first().ok_or_else(|| absent("titre de la courbe"))?;
        let texte = self.tx("Frise des saisons", "Season timeline");
        self.hi_titre(x, Some(&texte));
        regle_vide(&mut self.o.t, x);
        self.o.t.deplacer(legende, tete, Some(1))?; // « équipe, place actuelle » : à côté du titre, une rangée de gagnée
        self.style(legende, css! { "flex-grow" => 1, "margin-left" => 20 })?;
        for nom in ["Club", "Nation"] {
            let z = self.du_nom(Some(courbe), nom)?;
            let g = self.hi_sous(z, "courbe", |t, r| typ(t, r) == "FMLineChart")?;
            let css = css! { "height" => COURBE, "min-height" => COURBE, "flex-shrink" => 0, "margin-bottom" => 0, "margin-top" => 0 };
            self.style(g, css)?;
        }
        Ok(())
    }

    // ---------- le bas : blocs de club_histoire
    fn hi_records(&mut self, tu: i64) -> Result<()> {
        let cadre = self.hi_sous(tu, "cadre des records", |t, r| t.classes(r).iter().any(|c| c == "siblock-border"))?;
        self.hi_sans_cadre(cadre);
        let c = self.hi_sous(tu, "records", |t, r| typ(t, r) == "ComponentElement")?;
        self.style(c, css! { "flex-shrink" => 1, "min-width" => 0 })?;
        let tete = self.du_nom(Some(cadre), "Header")?;
        let x = self.hi_sous(tete, "titre des records", |t, r| typ(t, r) == "SIText")?;
        self.hi_titre_lien(x, "ClubHistoryRecordsTile_4x4")
    }

    fn hi_onze(&mut self, tu: i64) -> Result<()> {
        let tete = self.du_nom(Some(tu), "top-frame")?;
        let x = self.hi_sous(tete, "titre du onze", |t, r| typ(t, r) == "SIText")?;
        self.hi_titre_lien(x, "ClubHistoryBestXI_4x4")?;
        self.style(tete, css! { "margin-bottom" => 6 })?;
        let v = self.hi_si(tete, "teamcontainer.AllTimeBestXIBestAveRating", false, vec![])?;
        let rm = self.remap(v, &[("team", CHEMIN_EQUIPE, EQUIPE)], vec![])?;
        let note = self.nomme(NOTE, "best-ave-rating", rm, vec![])?;
        fixer_classes(&mut self.o.t, note, &[]);
        self.style(note, css! { "flex-direction" => "row", "align-items" => "center", "margin-top" => 4 })?;
        let x = self.du_nom(Some(note), "best-rating-text")?;
        poser_classes(&mut self.o.t, x, &GRIS_LIGNE);
        self.style(x, css! { "margin-right" => 8, "margin-bottom" => 0, "flex-shrink" => 1 })
    }

    fn hi_evenements(&mut self, tu: i64) -> Result<()> {
        let x = *self.o.t.enfants(tu).first().ok_or_else(|| absent("événements"))?;
        self.hi_titre_lien(x, "ClubHistoryLandmarks_2x2")?;
        let tableau = self.hi_sous(tu, "tableau des événements", |t, r| typ(t, r) == "StreamedTable")?;
        let menu = self.o.t.parent_de(tableau).and_then(|p| self.o.t.enfants(p).first().copied());
        self.style(menu.ok_or_else(|| absent("menu des événements"))?, css! { "flex-shrink" => 0 }) // menu « Tous » écrasé par la liste
    }

    /// image, nombre, nom (toutes les années au survol), années sur 2 lignes ; compétitions gagnées seulement
    fn hi_trophee(&mut self, nom: &str) -> Result<()> {
        let r = self.y_ligne_vide(TROPHEE, nom)?;
        let v = self.si_entier(r, "row.Winners.Count", st::OP_SUPERIEUR, 0)?;
        let css = css! { "width" => CARTE, "flex-shrink" => 0, "flex-direction" => "column", "align-items" => "center", "padding" => 6 };
        let c = self.boite(v, css, &[])?;
        let css = css! { "width" => IMAGE, "height" => IMAGE, "flex-shrink" => 0, "margin-bottom" => 4 };
        let cadre = self.boite(c, css, &[])?;
        self.hi_image(cadre, IMAGE)?;
        let css = css! { "height" => 2, "align-self" => "stretch", "flex-shrink" => 0, "background-color" => [1.0, 1.0, 1.0, 0.25] };
        self.boite(c, css, &[])?;
        let css = css! { "text-align" => "middle-center", "flex-shrink" => 0, "color" => DORE, "margin-top" => 4 };
        self.texte_lie("row.Winners.Count", c, &["heading-xl"], css)?;
        let bulle = self.hi_nom_survol(c, CARTE - 12.0)?;
        let b = self.boite(bulle, css! { "padding" => 8 }, &[])?;
        self.texte_lie("row.Winners.Years", b, &["body-sm", "global-text-primary"], vec![])?;
        let b = self.boite(c, css! { "height" => 34, "flex-shrink" => 0, "overflow" => "hidden" }, &[])?;
        let css = css! { "text-align" => "upper-center", "white-space" => "normal", "width" => CARTE - 16.0 };
        self.texte_lie("row.Winners.Years", b, &GRIS, css)?;
        Ok(())
    }
}

fn marque(t: &Modele) -> bool {
    a_prefixe(t, PREFIXE)
}

/// la page de club_histoire v8, refaite en mémoire (mêmes textes que `action_club_histoire`)
fn classique(c: &Contexte) -> Result<Ouvert> {
    let tx = ch::Textes {
        suffixe: c.suffixe.clone(),
        titre_records: (c.tx)("Records", "Records"),
        titre_onze: (c.tx)("Meilleur onze", "Best XI"),
        titre_evenements: (c.tx)("Événements marquants", "Club landmarks"),
        titre_entraineurs: (c.tx)("Entraîneurs", "Managers"),
    };
    let cartes = a_prefixe(&c.actuel("CareerMilestoneYearRow")?.t, "UIPickerCarteTrophee");
    ch::construite(c.l, &tx, cartes)
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let nom = c.version(PREFIXE, VERSION);
    if a_nom(&c.actuel(ch::MODELE)?.t, &nom) && a_nom(&c.actuel(TROPHEE.0)?.t, &nom) {
        return Ok((true, vec!["Histoire du club moderne : déjà posée".into()], vec![]));
    }
    let src = c.sources()?;
    let mut ecrits = Vec::new();
    for (o, page) in [(classique(c)?, true), (c.original(TROPHEE.0, &marque)?, false)] {
        let mut p = P { remap_de: Some(RAPPORT), ..P::new(o, &src, c, PREFIXE) };
        if page { p.hi_page(&nom)? } else { p.hi_trophee(&nom)? }
        ecrits.extend(ecrire(p.o, Some(&src))?);
    }
    Ok((true, vec!["Histoire du club moderne : posée".into()], ecrits))
}

/// classique : la page de club_histoire ; sinon celle de FM
pub fn retirer(c: &Contexte, avec_classique: bool) -> Result<Pose> {
    let (ok, mut msgs, mut ecrits) = c.remettre(&[TROPHEE.0], &marque)?;
    if marque(&c.actuel(ch::MODELE)?.t) {
        let o = if avec_classique { classique(c)? } else { c.original(ch::MODELE, &marque)? };
        ecrits.extend(ecrire(o, None)?);
        msgs.push("Histoire du club : page d'avant remise".into());
    }
    Ok((ok, msgs, ecrits))
}
