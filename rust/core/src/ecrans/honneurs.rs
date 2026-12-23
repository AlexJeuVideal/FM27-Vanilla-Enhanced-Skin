//! Club > Historique > Honneurs, en cartes (essai Python essai_honneurs v1, maquette 2A) :
//!   [ couleur du club : Salle des trophées, totaux                                       ]
//!   [ Compétitions gagnées : cartes sur plusieurs lignes | Pas encore gagnées (2es, 3es) ]
//! Modèles : ClubHistoryHonoursBlock ; ClubSiteClubNewsCard (une carte) et AwardDropdownRow (une ligne), cités par rien.

use super::histoire::{bords, souple, BLANC, DORE, ECART, GRIS, GRIS_LIGNE, HONNEURS, MARGE, NOM_LIGNE, T_HONNEUR, VOILE};
use super::portail::GAUCHE_A_DROITE;
use super::prets::RAPPORT;
use super::profil_entraineur::Element;
use super::*;
use crate::salle_trophees as st;

const VERSION: i64 = 2;
const BANDEAU: f64 = 70.0;
/// px, « Pas encore gagnées »
const COLONNE: f64 = 400.0;
/// Grand, Moyen, Petit : largeur, hauteur, image.
/// shortcut: largeurs fixes pour 2560 x 1440 (5 cartes, 2 rangées) ; fenêtre plus petite = moins de cartes par ligne, centrées
const CARTES: [(f64, f64, f64); 3] = [(338.0, 480.0, 180.0), (356.0, 515.0, 200.0), (406.0, 575.0, 230.0)];
const PREFIXE: &str = "UIPickerHonneurs";
const PAGE: &str = "ClubHistoryHonoursBlock";
const CARTE: Element = ("ClubSiteClubNewsCard", "feafd82777195a84aa513bc26d0245cf", "row", T_HONNEUR);
const LIGNE: Element = ("AwardDropdownRow", "2aeecb8696463d64ca6305661b96c147", "row", T_HONNEUR);
const MODELES: [&str; 3] = [PAGE, CARTE.0, LIGNE.0];

impl P<'_> {
    /// défilement vertical > liste
    fn k_defile(&mut self, parent: i64, chemin: &str, e: Element, css: Css) -> Result<()> {
        let (s, r) = self.trouver("ClubSiteBlock", "défilement", |t, r| typ(t, r) == "SIScrollView")?;
        let d = self.o.t.cloner_externe(&s.t, r, parent, None)?;
        vider(&mut self.o.t, d);
        fixer_classes(&mut self.o.t, d, &[]);
        for (k, v) in [
            ("name", Value::from("")),
            ("mode", Value::Int(0)),
            ("horizontalScrollerVisibility", Value::Int(st::BARRE_CACHEE)),
            ("verticalScrollerVisibility", Value::Int(st::BARRE_AUTO)),
        ] {
            sd_set(&mut self.o.t, d, k, v);
            sd_set(&mut self.o.t, d, &format!("{k}_UxmlAttributeFlags"), Value::Int(1));
        }
        self.style(d, fus(souple(), css! { "align-self" => "stretch" }))?;
        self.y_liste_de(d, chemin, e, css)?;
        Ok(())
    }

    fn k_page(&mut self, nom: &str) -> Result<()> {
        let cadre = self.du_nom(None, "Frame")?;
        let liste = self.hi_sous(cadre, "palmarès", |t, r| typ(t, r) == "StreamedObjectList")?;
        let chemin = self
            .o
            .t
            .sd(liste)
            .and_then(|d| va(d, &["Binding", "m_direct", "Path", "m_path"]))
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| absent("palmarès : liaison"))?;
        vider(&mut self.o.t, cadre);
        self.hi_sans_cadre(cadre);
        let tout = self.boite(cadre, fus(souple(), css! { "flex-direction" => "column", "align-self" => "stretch" }), &[])?;
        self.hi_nommer(tout, nom);

        let css = css! { "height" => BANDEAU, "padding" => 0, "margin-bottom" => ECART, "overflow" => "hidden" };
        let bandeau = self.tuile(tout, css)?;
        let zone = self.boite(bandeau, vec![], &[])?;
        let zone = etendu(&mut self.o, zone)?;
        self.q_degrade(zone, "teamcontainer.TitlebarBackgroundColour", GAUCHE_A_DROITE, (1.0, 0.6), bords())?;
        calque(&mut self.o, self.src, bandeau, "", css! { "background-color" => [0.0, 0.0, 0.0, VOILE] }, &[])?;
        let r = self.rangee(bandeau, fus(souple(), css! { "align-items" => "center", "padding" => MARGE }))?;
        let texte = self.tx("Salle des trophées", "Trophy room");
        self.texte_fixe(&texte, r, &["heading-xxl"], css! { "color" => BLANC, "margin-right" => 40 })?;
        self.hi_totaux(r, &["heading-xl"], (&["body-md"], css! { "color" => BLANC }), (8.0, 40.0))?;

        let corps = self.boite(tout, fus(souple(), css! { "flex-direction" => "row", "align-self" => "stretch" }), &[])?;
        let css = css! { "margin-bottom" => 0, "padding" => MARGE, "overflow" => "hidden" };
        let g = self.tuile(corps, fus(fus(souple(), css.clone()), css! { "margin-right" => ECART }))?;
        let texte = self.tx("Compétitions gagnées", "Competitions won");
        self.texte_fixe(&texte, g, &STYLE_TITRE, css! { "margin-bottom" => 8, "flex-shrink" => 0 })?;
        self.nomme(HONNEURS, "EmptyVisible", g, vec![])?; // liste vide : le texte de FM
        // club avec seulement des 2es ou 3es places : sans ça, un grand vide
        let v = self.si_entier(g, "teamcontainer.HistoryHonours.AllHonoursCount", OP_EGAL, 0)?;
        let texte = self.tx("Aucun titre majeur pour l'instant", "No major honours yet");
        self.texte_fixe(&texte, v, &GRIS, css! { "margin-bottom" => 8 })?;
        let css_cartes = css! { "flex-direction" => "row", "flex-wrap" => "wrap", "justify-content" => "center", "flex-shrink" => 1 };
        self.k_defile(g, &chemin, CARTE, css_cartes)?;

        let d = self.tuile(corps, fus(css, css! { "width" => COLONNE }))?;
        let texte = self.tx("Pas encore gagnées", "Not won yet");
        self.texte_fixe(&texte, d, &STYLE_TITRE, css! { "flex-shrink" => 0 })?;
        let texte = self.tx("2es et 3es places, avec les années", "2nd and 3rd places, with the years");
        self.texte_fixe(&texte, d, &GRIS, css! { "margin-bottom" => 8, "flex-shrink" => 0 })?;
        self.k_defile(d, &chemin, LIGNE, css! { "flex-direction" => "column", "flex-wrap" => "nowrap", "flex-shrink" => 1 })?;
        self.hi_tailles(tout, &format!("{PREFIXE}Zoom"))?;
        Ok(())
    }

    /// 2e et 3e places : nombre et années, seulement s'il y en a
    fn k_places(&mut self, parent: i64, centre: bool, hauteur: Option<f64>) -> Result<()> {
        let (aligne, cote) = if centre { ("upper-center", "center") } else { ("upper-left", "flex-start") };
        for (chemin, fr, en) in [("RunnersUp", "2e place :", "2nd place:"), ("ThirdPlace", "3e place :", "3rd place:")] {
            let v = self.si_entier(parent, &format!("row.{chemin}.Count"), st::OP_SUPERIEUR, 0)?;
            let r = self.rangee(v, css! { "justify-content" => cote, "margin-top" => 4 })?;
            let texte = self.tx(fr, en);
            self.texte_fixe(&texte, r, &["body-sm", "global-text-primary"], css! { "margin-right" => 4 })?;
            self.texte_lie(&format!("row.{chemin}.Count"), r, &["body-sm-strong", "global-text-primary"], vec![])?;
            let mut css = css! { "overflow" => "hidden", "flex-shrink" => 0 };
            if let Some(h) = hauteur {
                css.extend(css! { "max-height" => h });
            }
            let b = self.boite(v, css, &[])?;
            let css = css! { "text-align" => aligne, "white-space" => "normal" };
            self.texte_lie(&format!("row.{chemin}.Years"), b, &GRIS, css)?;
        }
        Ok(())
    }

    fn k_carte(&mut self, nom: &str) -> Result<()> {
        let r = self.y_ligne_vide(CARTE, nom)?;
        let gagne = self.si_entier(r, "row.Winners.Count", st::OP_SUPERIEUR, 0)?;
        let centre = || css! { "text-align" => "middle-center", "flex-shrink" => 0 };
        for (mode, (large, haut, image)) in CARTES.into_iter().enumerate() {
            let v = self.si_entier(gagne, MODE_AFFICHAGE, OP_EGAL, mode as i32)?;
            let css = css! {
                "width" => large, "height" => haut, "flex-shrink" => 0, "flex-direction" => "column", "align-items" => "center",
                "padding" => 8, "margin-right" => 5, "margin-left" => 5, "margin-bottom" => 10, "overflow" => "hidden",
                "border-radius" => CARTE_ARRONDI, "border-width" => 1, "border-color" => TUILE_LISERE,
                "background-color" => [DORE[0], DORE[1], DORE[2], 0.07],
            };
            let c = self.boite(v, css, &[])?;
            let cadre = self.boite(c, css! { "width" => image, "height" => image, "flex-shrink" => 0 }, &[])?;
            self.hi_image(cadre, image)?;
            let css = css! { "height" => 2, "align-self" => "stretch", "flex-shrink" => 0, "background-color" => [1.0, 1.0, 1.0, 0.35] };
            self.boite(c, css, &[])?;
            self.texte_lie("row.Winners.Count", c, &["heading-xl"], fus(centre(), css! { "color" => DORE, "margin-top" => 4 }))?;
            let bulle = self.hi_nom_survol(c, large - 24.0)?;
            let b = self.boite(bulle, css! { "padding" => 8 }, &[])?;
            self.texte_lie("row.Winners.Years", b, &["body-sm", "global-text-primary"], vec![])?;
            self.k_places(b, false, None)?;
            self.texte_lie("row.StageName", c, &GRIS_LIGNE, fus(centre(), css! { "max-width" => pct(100.0) }))?;
            let corps = self.boite(c, css! { "width" => large - 40.0, "flex-shrink" => 0 }, &[])?;
            let b = self.boite(corps, css! { "max-height" => 54, "overflow" => "hidden", "flex-shrink" => 0 }, &[])?;
            self.texte_lie("row.Winners.Years", b, &GRIS, css! { "text-align" => "upper-center", "white-space" => "normal" })?;
            self.k_places(corps, true, Some(36.0))?;
        }
        Ok(())
    }

    fn k_ligne(&mut self, nom: &str) -> Result<()> {
        let r = self.y_ligne_vide(LIGNE, nom)?;
        let v = self.si_entier(r, "row.Winners.Count", OP_EGAL, 0)?;
        let css = css! {
            "width" => COLONNE - 2.0 * MARGE - 20.0, "flex-shrink" => 0, "flex-direction" => "column", "margin-bottom" => 10,
        };
        let c = self.boite(v, css, &[])?;
        self.texte_lie("row.Competition.Name", c, &NOM_LIGNE, css! { "max-width" => pct(100.0) })?;
        self.texte_lie("row.StageName", c, &GRIS_LIGNE, css! { "max-width" => pct(100.0) })?;
        self.k_places(c, false, None)?;
        let css = css! { "height" => 1, "align-self" => "stretch", "margin-top" => 8, "background-color" => [1.0, 1.0, 1.0, 0.1] };
        self.boite(c, css, &[])?;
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
        return Ok((true, vec!["Honneurs du club en cartes : déjà posés".into()], vec![]));
    }
    let src = c.sources()?;
    let mut ecrits = Vec::new();
    for m in MODELES {
        let mut p = P { remap_de: Some(RAPPORT), ..P::new(c.original(m, &marque)?, &src, c, PREFIXE) };
        match m {
            PAGE => p.k_page(&nom)?,
            _ if m == CARTE.0 => p.k_carte(&nom)?,
            _ => p.k_ligne(&nom)?,
        }
        ecrits.extend(ecrire(p.o, Some(&src))?);
    }
    Ok((true, vec!["Honneurs du club en cartes : posés".into()], ecrits))
}

pub fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    c.remettre(&MODELES, &marque)
}
