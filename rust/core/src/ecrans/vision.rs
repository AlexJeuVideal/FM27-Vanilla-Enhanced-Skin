//! Club > Vision du club et supporters sur une page (essai Python essai_vision_supporters v2) :
//!   [ Confiance des dirigeants : jauge, avis, points forts / critiques | Confiance des supporters : jauge, avis, 5 notes ]
//!   [ Objectifs des dirigeants (vision, culture)                       | Attentes des supporters (vision, culture)       ]
//!   [ Plan sur 5 saisons (onglets de FM)                               | Abonnés, rivaux, culture, influence             ]
//! Jauges et barres : un segment = un niveau des tables de FM (classe posée par FM selon la note), aucun calcul.
//! Modèles : ClubVisionBlock_20x8 seul sur la page ; ClubVisionRowFullLarge (un objectif) et ClubVisionRowMedium (une ligne
//! du plan), cités par rien.

use super::histoire::{souple, BLANC, ECART, EQUIPE, GRIS, GRIS_LIGNE, MARGE};
use super::portail::regle;
use super::prets::RAPPORT;
use super::profil_entraineur::Element;
use super::*;
use crate::finances_tuile_unique::{une_seule, TUILES_BUNDLE};
use crate::pouces::chemin_arg;
use crate::staff::path_arg;

const VERSION: i64 = 3;
/// rangées du haut et du bas : % de la page, entre deux bornes en px ; les listes prennent le reste
const HAUT: (f64, f64, f64) = (22.5, 224.0, 244.0);
const BAS: (f64, f64, f64) = (18.6, 170.0, 204.0);
/// px, jauge en demi-cercle
const RAYON_JAUGE: f64 = 88.0;
const EPAISSEUR: f64 = 22.0;
/// px, un segment des barres
const SEGMENT: (f64, f64) = (24.0, 8.0);
/// px, hauteur d'une ligne d'objectif, largeur de son état
const LIGNE: f64 = 42.0;
const ETAT: f64 = 190.0;
/// px, un objectif du plan
const LARGEUR_PLAN: f64 = 344.0;
const LIGNE_PLAN: f64 = 34.0;
const FOND_LIGNE: [f64; 4] = [1.0, 1.0, 1.0, 0.04];
const VIDE: [f64; 4] = [1.0, 1.0, 1.0, 0.13];
const VERT: [f64; 4] = [0.20, 0.66, 0.34, 1.0];
const CITRON: [f64; 4] = [0.46, 0.70, 0.24, 1.0];
const JAUNE: [f64; 4] = [0.78, 0.62, 0.14, 1.0];
const ORANGE: [f64; 4] = [0.84, 0.46, 0.16, 1.0];
const ROUGE: [f64; 4] = [0.79, 0.27, 0.26, 1.0];
/// « en cours » : la couleur de FM
const VIOLET: [f64; 4] = [0.68, 0.45, 0.85, 1.0];

pub const BUNDLES: &[&str] = &[TUILES_BUNDLE];
const PREFIXE: &str = "UIPickerVisionClub";
const MODELE: &str = "ClubVisionBlock_20x8";
const T_OBJECTIF: i64 = 1668706162;
const T_CONFIANCE: i64 = 1696616310;
const OBJECTIF: Element = ("ClubVisionRowFullLarge", "360e7db5007ae48498a62f5e06cf1ed4", "clubvision", T_OBJECTIF);
const PLAN: Element = ("ClubVisionRowMedium", "d6dce2de22e57f345b9018038fb10541", "clubvision", T_OBJECTIF);
const MODELES: [&str; 3] = [MODELE, OBJECTIF.0, PLAN.0];
const CONFIANCE: &str = "Club.MainTeam.TeamConfidence";
const DIRIGEANTS: (&str, &str) = ("ClubBoardTile_4x2", "faf77e4c3bf09ef4c8312e637c0018a8");
const SUPPORTERS: (&str, &str) = ("ClubSupportersTile_4x2", "0bc05f9601b07db468b6ec7078a417db");
const INFOS: &str = "ClubSupportersInfoBlock";
/// opérateur ≠ de FM
const NE_PAS: i32 = 5;
/// VisionObjectiveProgress : pas d'état (FM cache la pastille)
const SANS_ETAT: i32 = 16;

/// niveaux de FM, du plus bas au plus haut : (classe posée par FM, couleur) ; « undecided » = aucun segment
type Niveaux = &'static [(&'static str, [f64; 4])];
const NOTES_DIRIGEANTS: Niveaux = &[
    ("feedback-grades-circle-outline-colour-f", ROUGE),
    ("feedback-grades-circle-outline-colour-e", ROUGE),
    ("feedback-grades-circle-outline-colour-d", ORANGE),
    ("feedback-grades-circle-outline-colour-c-minus", JAUNE),
    ("feedback-grades-circle-outline-colour-c", JAUNE),
    ("feedback-grades-circle-outline-colour-c-plus", JAUNE),
    ("feedback-grades-circle-outline-colour-b-minus", CITRON),
    ("feedback-grades-circle-outline-colour-b", CITRON),
    ("feedback-grades-circle-outline-colour-b-plus", CITRON),
    ("feedback-grades-circle-outline-colour-a-minus", VERT),
    ("feedback-grades-circle-outline-colour-a", VERT),
    ("feedback-grades-circle-outline-colour-a-plus", VERT),
];
const NOTES_SUPPORTERS: Niveaux = &[
    ("feedback-grades-circle-outline-colour-f", ROUGE),
    ("feedback-grades-circle-outline-colour-e", ROUGE),
    ("feedback-grades-circle-outline-colour-d", ORANGE),
    ("feedback-grades-circle-outline-colour-c-minus", JAUNE),
    ("feedback-grades-circle-outline-colour-c", JAUNE),
    ("feedback-grades-circle-outline-colour-b-minus", CITRON),
    ("feedback-grades-circle-outline-colour-b-plus", CITRON),
    ("scaling-icon-grades-circle-outline-colour-b", CITRON),
    ("feedback-grades-circle-outline-colour-a-plus", VERT),
];
const PROGRES: [(&str, usize, [f64; 4]); 6] = [
    ("club-vision-background-colour-negative", 1, ROUGE),
    ("club-vision-background-colour-slightly-negative", 2, ORANGE),
    ("club-vision-background-colour-neutral", 3, JAUNE),
    ("club-vision-background-colour-progress", 3, VIOLET),
    ("club-vision-background-colour-slightly-positive", 4, CITRON),
    ("club-vision-background-colour-positive", 5, VERT),
];
const TABLE_DIRIGEANTS: &str = "878bd4082e6c7914a91fcc451f6c2289";
const TABLE_SUPPORTERS: &str = "bbee6d451d2d5114e8afd4f7d0dd6333";
const TABLE_PROGRES: &str = "62c121a57887058418a276de3b3fcc88";
/// notes des supporters : bloc de FM, droit de la voir, phrase
const NOTES: [(&str, &str, &str); 5] = [
    ("ClubVision", "team.club.CanViewClubVision", "SupporterVisionString"),
    ("Match", "team.CanViewManagerPerformanceMatches", "SupporterMatchString"),
    ("Squad", "team.CanViewManagerPerformanceSquad", "SupporterSquadConfidenceString"),
    ("Tactics", "team.CanViewManagerPerformanceTactics", "SupporterTacticsString"),
    ("Recruitment", "team.CanViewManagerPerformanceRecruitment", "SupporterTransferConfidenceOverallSummaryText"),
];
const TEXTE: [&str; 2] = ["body-md", "global-text-primary"];
const FORT: [&str; 2] = ["body-md-strong", "global-text-primary"];

fn etire() -> Css {
    fus(souple(), css! { "align-self" => "stretch" })
}

fn segments(cle: &str, nombre: usize) -> Vec<String> {
    (1..=nombre).map(|k| format!("uipicker-vision-v{VERSION}-{cle}{k}")).collect()
}

fn est_choix(t: &Modele, r: i64) -> bool {
    typ(t, r) == "BindableSwitchElement" && t.enfants(r).iter().map(|&k| typ(t, k)).eq(["SIText", "StreamedTable"])
}

impl P<'_> {
    // ---------- briques
    fn v_fond(&mut self, etapes: &[(&str, bool)], couleur: [f64; 4]) -> Result<()> {
        regle(&mut self.o, etapes, vec![(FOND_ID, vec![(4, Value::from(couleur))])], None, 0)
    }

    /// « .classe de FM > .segment » pour chaque segment allumé
    fn v_niveau_couleur(&mut self, cl: &str, allumes: &[String], couleur: [f64; 4]) -> Result<()> {
        let cl = format!(".{cl}");
        allumes.iter().try_for_each(|s| self.v_fond(&[(&cl, false), (&format!(".{s}"), true)], couleur))
    }

    /// segments éteints : règle plus faible que celle des niveaux (une couleur intégrée la battrait)
    fn v_eteints(&mut self, classes: &[String]) -> Result<()> {
        classes.iter().try_for_each(|s| self.v_fond(&[(&format!(".{s}"), false)], VIDE))
    }

    /// argument « table de FM » recopié d'un morceau qui la cite
    fn v_table(&self, guid: &str) -> Result<Vec<u8>> {
        for m in [MODELE, "ClubVisionObjectiveProgressWidget"] {
            let s = self.source(m)?;
            for f in s.t.toutes_refs().filter_map(|x| va(x, &["data", "BindFunction"])) {
                let args = arguments_de(f).unwrap_or_default();
                if let Some(a) = args.iter().find(|a| contient(a, guid)) {
                    return Ok(a.clone());
                }
            }
        }
        Err(absent(format!("table {guid}")))
    }

    /// SIStyleSetter de FM : porte la classe de la table selon la valeur ; ses propres fond et bord sont effacés
    fn v_niveau(&mut self, parent: i64, table: &str, colonne: &str, chemin: &str, css: Css) -> Result<i64> {
        let manque = || absent("ScoutingReportBlock_Large : #GradeBackgroundColour");
        let table = self.v_table(table)?;
        let (s, r) = self.trouver("ScoutingReportBlock_Large", "#GradeBackgroundColour", |t, r| {
            t.nom(r) == "GradeBackgroundColour" && typ(t, r) == "SIStyleSetter"
        })?;
        let n = self.o.t.cloner_externe(&s.t, r, parent, None)?;
        vider(&mut self.o.t, n);
        fixer_classes(&mut self.o.t, n, &[]);
        regle_vide(&mut self.o.t, n);
        sd_set(&mut self.o.t, n, "name", Value::from(""));
        let f = self.o.t.sd_mut(n).and_then(|d| d.get_mut("BindFunction")).ok_or_else(manque)?;
        let mut args = arguments_de(f)?;
        let mut faits = 0;
        for a in args.iter_mut() {
            let ty = arg_type(a)?.0;
            *a = if ty.starts_with("SI.VisualScripting.AssetReferenceVisualArg") {
                table.clone()
            } else if ty.starts_with("SI.VisualScripting.StringVisualArg") {
                valeur(a, &chemin_arg(colonne))?
            } else if ty.starts_with("SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]") {
                valeur(a, &chemin_arg(chemin))?
            } else {
                continue;
            };
            faits += 1;
        }
        if faits != 3 {
            return Err(manque());
        }
        poser_arguments(f, &args);
        let base = css! { "background-color" => [0.0, 0.0, 0.0, 0.0], "border-width" => 0, "flex-shrink" => 0 };
        self.style(n, fus(base, css))?;
        Ok(n)
    }

    /// demi-cercle : un segment par niveau de FM ; la note en un mot au milieu
    fn v_jauge(&mut self, parent: i64, table: &str, chemin: &str, niveaux: Niveaux, cle: &str) -> Result<()> {
        let (n, milieu) = (niveaux.len() as f64, RAYON_JAUGE - EPAISSEUR / 2.0);
        let (large, haut) = (2.0 * RAYON_JAUGE + 8.0, RAYON_JAUGE + 22.0);
        let zone = self.boite(parent, css! { "width" => large, "height" => haut, "flex-shrink" => 0, "margin-right" => 20 }, &[])?;
        let css = css! { "position" => "absolute", "left" => 0, "top" => 0, "width" => large, "height" => haut };
        let arc = self.v_niveau(zone, table, "GradeIconBoardOutlineCircle", chemin, css)?;
        let pi = std::f64::consts::PI;
        let largeur = 2.0 * (RAYON_JAUGE - EPAISSEUR) * (pi / 2.0 / n).tan() - 1.0;
        let classes = segments(cle, niveaux.len());
        for (k, cl) in classes.iter().enumerate() {
            let a = pi * (k as f64 + 0.5) / n;
            let tourne = mapv(vec![("unit", Value::Int(5)), ("value", Value::Float(a.to_degrees() - 90.0))]);
            let css = css! {
                "position" => "absolute", "width" => largeur, "height" => EPAISSEUR, "border-radius" => 2,
                "left" => large / 2.0 - milieu * a.cos() - largeur / 2.0,
                "top" => RAYON_JAUGE + 4.0 - milieu * a.sin() - EPAISSEUR / 2.0, "rotate" => tourne,
            };
            let b = self.boite(arc, css, &[cl])?;
            sans_clic(&mut self.o.t, b);
        }
        for (k, (cl, couleur)) in niveaux.iter().enumerate() {
            self.v_niveau_couleur(cl, &classes[..=k], *couleur)?;
        }
        self.v_eteints(&classes)?;
        let css = css! {
            "position" => "absolute", "left" => 0, "right" => 0, "bottom" => 0, "align-items" => "center", "justify-content" => "flex-end",
        };
        let rm = self.remap(zone, &[("grade", chemin, 0)], css)?;
        let css = css! {
            "color" => BLANC, "text-align" => "middle-center", "white-space" => "normal",
            "max-width" => 2.0 * (RAYON_JAUGE - EPAISSEUR) - 4.0,
        };
        self.texte_si("PerformanceFeedbackTile_4x2", "note en un mot", rm, &["heading-md"], css, |sd| {
            let b = args_liaison(sd.get("TextBinding").unwrap_or(&Value::None));
            contient(&b, table) && contient(&b, "TextTranslation")
        })?;
        Ok(())
    }

    /// défilement vertical seulement : la barre horizontale de FM apparaît dès qu'une ligne dépasse
    fn v_defile(&mut self, parent: i64) -> Result<i64> {
        let n = self.defile(parent, None)?;
        sd_set(&mut self.o.t, n, "horizontalScrollerVisibility", Value::Int(crate::salle_trophees::BARRE_CACHEE));
        sd_set(&mut self.o.t, n, "horizontalScrollerVisibility_UxmlAttributeFlags", Value::Int(1));
        Ok(n)
    }

    fn v_carte(&mut self, parent: i64, css: Css) -> Result<i64> {
        self.tuile(parent, fus(css! { "margin-bottom" => 0, "padding" => MARGE, "overflow" => "hidden" }, css))
    }

    fn v_entete(&mut self, tu: i64, titre: &str) -> Result<i64> {
        let tete = self.rangee(tu, css! { "align-items" => "center", "min-height" => 28, "margin-bottom" => 6 })?;
        let b = self.boite(tete, css! { "flex-grow" => 1, "flex-shrink" => 1, "min-width" => 0 }, &[])?;
        self.texte_fixe(titre, b, &STYLE_TITRE, vec![])?;
        Ok(tete)
    }

    fn v_bouton(&mut self, tete: i64, texte: &str, ecran: (&'static str, &'static str)) -> Result<()> {
        let css = css! {
            "flex-shrink" => 0, "padding" => 6, "margin-left" => 8, "border-radius" => CARTE_ARRONDI,
            "background-color" => [1.0, 1.0, 1.0, 0.08],
        };
        let b = self.boite(tete, css, &[])?;
        self.texte_fixe(texte, b, &["body-sm-strong", "global-text-primary"], vec![])?;
        self.q_bouton(b, b, &format!("vision-{}", ecran.0), ecran)
    }

    // ---------- la page
    fn v_page(&mut self, nom: &str) -> Result<()> {
        let corps = self.du_nom(None, "Body")?;
        let anciens = self.o.t.enfants(corps);
        let racine = self.hi_racine()?;
        regles_effets(&mut self.o, racine, "")?;
        let page = self.boite(corps, etire(), &[])?;
        let tout = self.boite_en(page, fus(etire(), css! { "flex-direction" => "row", "overflow" => "hidden" }), &[], nom, None)?;
        let gauche = self.colonne(tout, etire())?;
        let v = self.hi_si(tout, "config.ShowSupporterFeedback", false, fus(souple(), css! { "margin-left" => ECART }))?;
        let droite = self.colonne(v, etire())?;
        let milieu = || fus(souple(), css! { "margin-top" => ECART });
        let borne = |(p, a, b): (f64, f64, f64)| css! { "height" => pct(p), "min-height" => a, "max-height" => b };
        let bas = || fus(borne(BAS), css! { "margin-top" => ECART });

        let tu = self.v_carte(gauche, borne(HAUT))?;
        self.v_dirigeants(tu)?;
        let tu = self.v_carte(gauche, milieu())?;
        let titre = self.tx("Objectifs des dirigeants", "Board objectives");
        self.v_objectifs(tu, &titre, 1)?;
        let tu = self.v_carte(gauche, bas())?;
        self.v_plan(tu)?;
        let tu = self.v_carte(droite, borne(HAUT))?;
        self.v_supporters(tu)?;
        let tu = self.v_carte(droite, milieu())?;
        let titre = self.tx("Attentes des supporters", "Supporter expectations");
        self.v_objectifs(tu, &titre, 2)?;
        let tu = self.v_carte(droite, bas())?;
        self.v_nos_supporters(tu)?;
        for k in anciens {
            self.o.t.retirer(k);
        }
        let zoom = self.hi_tailles(tout, &format!("{PREFIXE}Zoom"))?;
        self.style(zoom, etire())
    }

    fn v_dirigeants(&mut self, tu: i64) -> Result<()> {
        let titre = self.tx("Confiance des dirigeants", "Board confidence");
        let tete = self.v_entete(tu, &titre)?;
        let texte = self.tx("Dirigeants", "Board");
        self.v_bouton(tete, &texte, DIRIGEANTS)?;
        let actions = self.du_nom(None, "MakeBoardRequestButton")?; // liste « Actions » de FM : parler aux dirigeants, vision
        self.o.t.deplacer(actions, tete, None)?;
        self.style(actions, css! { "margin-left" => 8, "flex-shrink" => 0 })?;
        let corps = self.boite(tu, fus(etire(), css! { "flex-direction" => "row", "align-items" => "center" }), &[])?;
        self.v_jauge(corps, TABLE_DIRIGEANTS, &format!("{CONFIANCE}.BoardVisionGrade"), NOTES_DIRIGEANTS, "d")?;
        let cote = self.colonne(corps, etire())?;
        let css = css! { "white-space" => "normal", "margin-bottom" => 8, "flex-shrink" => 0 };
        self.texte_lie(&format!("{CONFIANCE}.BoardVisionString"), cote, &TEXTE, css)?;
        // points forts et critiques, lignes de FM ; une liste vide laisse toute la largeur à l'autre
        let listes = self.du_nom(Some(self.du_nom(None, "BoardFeedback")?), "Lists")?;
        let forts = self.du_nom(Some(listes), "HighlightsList")?;
        let critiques = self.du_nom(Some(listes), "CriticismList")?;
        let (sans, avec) = self.v_selon_liste(cote, &format!("{CONFIANCE}.BoardFeedbackCriticism"))?;
        let (vide, deux) = self.v_selon_liste(avec, &format!("{CONFIANCE}.BoardFeedbackHighlights"))?;
        for (parent, quoi) in [(sans, vec![forts]), (vide, vec![critiques]), (deux, vec![forts, critiques])] {
            let rang = self.boite(parent, fus(etire(), css! { "flex-direction" => "row" }), &[])?;
            for (i, k) in quoi.into_iter().enumerate() {
                let n = self.o.t.cloner(k, rang, None)?;
                self.style(n, fus(etire(), css! { "margin-left" => if i > 0 { ECART } else { 0.0 } }))?;
            }
        }
        Ok(())
    }

    /// aiguillage de FM sur une liste -> (boîte si elle est vide, boîte sinon)
    fn v_selon_liste(&mut self, parent: i64, chemin: &str) -> Result<(i64, i64)> {
        let fm = self.cherche(None, "aiguillage des listes", est_choix)?;
        let n = self.o.t.cloner_simple(fm, parent, None)?;
        fixer_classes(&mut self.o.t, n, &[]);
        regle_vide(&mut self.o.t, n);
        sd_set(&mut self.o.t, n, "name", Value::from(""));
        let f = self.o.t.sd_mut(n).and_then(|d| va_mut(d, &["Binding", "m_visualFunction"])).ok_or_else(|| absent("aiguillage des listes"))?;
        *f = path_arg(f, chemin)?;
        self.style(n, etire())?;
        Ok((self.boite(n, etire(), &[])?, self.boite(n, etire(), &[])?))
    }

    fn v_supporters(&mut self, tu: i64) -> Result<()> {
        let titre = self.tx("Confiance des supporters", "Supporter confidence");
        let tete = self.v_entete(tu, &titre)?;
        let texte = self.tx("Ouvrir les supporters", "Open supporters");
        self.v_bouton(tete, &texte, SUPPORTERS)?;
        let css = fus(etire(), css! { "flex-direction" => "row", "align-items" => "center" });
        let rm = self.remap(tu, &[("team", "Club.MainTeam", EQUIPE), ("teamconfidence", CONFIANCE, T_CONFIANCE)], css)?;
        self.v_jauge(rm, TABLE_SUPPORTERS, "teamconfidence.SupporterConfidenceOverallGrade", NOTES_SUPPORTERS, "s")?;
        let cote = self.colonne(rm, etire())?;
        let classes = [&TEXTE[..], &GRIS_LIGNE[2..]].concat();
        let css = css! { "margin-bottom" => 6, "flex-shrink" => 0 };
        self.texte_lie("teamconfidence.SupporterConfidenceOverallString", cote, &classes, css)?;
        for (bloc, droit, phrase) in NOTES {
            let v = self.hi_si(cote, droit, false, css! { "flex-shrink" => 0 })?;
            let rang = self.rangee(v, css! { "align-items" => "center", "height" => 25 })?;
            let css = css! { "width" => 128, "flex-shrink" => 0, "margin-bottom" => 0 };
            let note = self.copier("FeedbackPerformanceClubSupportersBlock", bloc, rang, css, |t, r| {
                typ(t, r) == "BindingRemapper" && t.parent_de(r).is_some_and(|p| t.nom(p) == bloc)
            })?;
            let g = self.du_nom(Some(note), "Grade")?;
            self.style(g, css! { "width" => 18, "height" => 18, "flex-shrink" => 0, "margin-right" => 6 })?;
            let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0 };
            let zone = self.boite(rang, css, &[])?;
            let chemin = format!("teamconfidence.{phrase}");
            self.texte_lie(&chemin, zone, &GRIS_LIGNE, vec![])?;
            self.v_bulle(zone, Some(&chemin))?; // phrase entière au survol
        }
        Ok(())
    }

    /// les deux listes de FM (onglets Vision et Culture) l'une sous l'autre ; qui : 1 dirigeants, 2 supporters
    fn v_objectifs(&mut self, tu: i64, titre: &str, qui: i32) -> Result<()> {
        self.v_entete(tu, titre)?;
        let zone = self.v_defile(tu)?;
        let etale = || css! { "flex-grow" => 0, "flex-shrink" => 0, "flex-direction" => "column", "align-self" => "stretch" };
        let onglets = self.du_nom(None, "Tab-Buttons")?;
        let haut = self.o.t.parent_de(onglets).and_then(|p| self.o.t.parent_de(p)).ok_or_else(|| absent("#Tab-Buttons"))?;
        let boutons = self.du_nom(Some(haut), "TabButtons")?;
        for (onglet, contenu) in [("Vision", "Expectations"), ("Culture", "Culture")] {
            let groupe = self.boite(zone, etale(), &[])?;
            let b = self.hi_sous(boutons, onglet, |t, r| t.nom(r) == onglet && typ(t, r) == "SIButton")?;
            let x = self.hi_sous(b, "titre de l'onglet", |t, r| typ(t, r) == "SIText")?;
            let x = self.o.t.cloner(x, groupe, None)?;
            fixer_classes(&mut self.o.t, x, &GRIS);
            self.sans_regle(x, css! { "flex-shrink" => 0, "margin-top" => 4, "margin-bottom" => 2 })?;
            let forme = || absent(format!("liste {contenu}"));
            let fm = self.cherche(None, contenu, |t, r| {
                typ(t, r) == "BindingVariables" && t.parent_de(r).and_then(|p| t.parent_de(p)).is_some_and(|p| t.nom(p) == contenu)
            })?;
            let v = self.o.t.cloner(fm, groupe, None)?;
            let variables = self.o.t.sd_mut(v).and_then(|d| d.get_mut("ValueVariables")).and_then(Value::as_list_mut).ok_or_else(forme)?;
            variables.push(mapv(vec![
                ("m_name", Value::from("visionobjectivesetter")),
                ("m_scopeValue", mapv(vec![("m_serializedData", Value::from(format!("Int|{qui}|").as_str()))])),
            ]));
            // enfant 0 : « aucune donnée », 1 : la liste
            let choix = self.o.t.enfants(v).first().copied().filter(|&k| est_choix(&self.o.t, k)).ok_or_else(forme)?;
            let table = self.o.t.enfants(choix)[1];
            self.o.t.retirer(table);
            let css = css! {
                "flex-direction" => "column", "flex-wrap" => "nowrap", "justify-content" => "flex-start", "align-items" => "stretch",
                "flex-grow" => 0, "flex-shrink" => 0, "align-self" => "stretch",
            };
            self.y_liste_de(choix, "Club.VisionObjectiveList", OBJECTIF, css)?;
            for k in [v, choix] {
                self.style(k, etale())?;
            }
        }
        Ok(())
    }

    /// titre et onglets des saisons de FM, puis les objectifs de la saison choisie
    fn v_plan(&mut self, tu: i64) -> Result<()> {
        let titre = self.du_nom(Some(self.du_nom(None, "5yearPlan")?), "Title")?;
        let titre = self.hi_sous(titre, "titre du plan", |t, r| typ(t, r) == "SIText")?;
        let bloc = self.du_nom(None, "Plan")?;
        let saisons = self.du_nom(Some(bloc), "Season-Selection")?;
        let table = self.hi_sous(bloc, "tableau du plan", |t, r| typ(t, r) == "StreamedTable")?;
        self.o.t.retirer(table);
        self.o.t.deplacer(bloc, tu, None)?;
        self.style(bloc, etire())?;
        self.o.t.deplacer(titre, saisons, Some(0))?;
        fixer_classes(&mut self.o.t, titre, &STYLE_TITRE);
        regle_vide(&mut self.o.t, titre);
        self.style(saisons, css! { "flex-shrink" => 0, "align-items" => "center", "margin-bottom" => 6 })?;
        let zone = self.v_defile(bloc)?;
        let css = css! { "flex-direction" => "row", "flex-wrap" => "wrap", "justify-content" => "flex-start", "flex-shrink" => 1 };
        self.y_liste_de(zone, "Club.VisionObjectiveList", PLAN, css)?;
        Ok(())
    }

    fn v_nos_supporters(&mut self, tu: i64) -> Result<()> {
        let titre = self.tx("Nos supporters", "Our supporters");
        self.v_entete(tu, &titre)?;
        let rang = self.boite(tu, fus(etire(), css! { "flex-direction" => "row" }), &[])?;
        let mut cases = [0; 4];
        for (i, c) in cases.iter_mut().enumerate() {
            // la culture (une phrase par objectif) est la plus large
            let css = css! { "flex-grow" => if i == 2 { 1.6 } else { 1.0 }, "margin-left" => if i > 0 { ECART } else { 0.0 } };
            *c = self.colonne(rang, fus(souple(), css))?;
        }
        let abonnes = self.nomme(INFOS, "season-tickets-holders", cases[0], vec![])?;
        let texte = self.tx("Rivaux", "Rivals");
        self.texte_fixe(&texte, cases[1], &GRIS, vec![])?;
        self.copier("TeamInfoDetailsBlock", "rivaux", cases[1], etire(), |t, r| {
            typ(t, r) == "BindableSwitchElement" && t.enfants(r).iter().any(|&k| t.nom(k) == "NotableRivalsList")
        })?;
        let b = self.boite(cases[2], css! { "flex-shrink" => 0, "margin-bottom" => 2 }, &[])?;
        let texte = self.tx("Culture", "Culture");
        self.texte_fixe(&texte, b, &GRIS, vec![])?;
        let d = self.v_defile(cases[2])?;
        self.texte_lie("Club.SupporterCulture", d, &FORT, css! { "white-space" => "normal", "flex-shrink" => 0 })?;
        let influence = self.nomme(INFOS, "supporters-influence", cases[3], vec![])?;
        for x in [abonnes, influence] {
            self.style(x, css! { "margin-bottom" => 0, "width" => pct(100.0), "min-width" => 0 })?;
        }
        Ok(())
    }

    // ---------- les deux modèles libres
    fn v_ligne_neuve(&mut self, e: Element, nom: &str) -> Result<i64> {
        let r = self.y_ligne_vide(e, nom)?;
        regles_effets(&mut self.o, r, "")?; // attache notre feuille à la ligne
        Ok(r)
    }

    fn v_icone(&mut self, parent: i64, cote: f64) -> Result<()> {
        let c = self.copier("ClubVisionObjectiveRow", "icône", parent, vec![], |t, r| typ(t, r) == "BindableSwitchElement")?;
        fixer_classes(&mut self.o.t, c, &[]);
        self.sans_regle(c, css! { "flex-shrink" => 0, "margin-right" => 10 })?;
        for k in self.o.t.enfants(c) {
            self.style(k, css! { "width" => cote, "height" => cote })?; // logo de la compétition, sinon icône de l'objectif
        }
        Ok(())
    }

    /// pastille de FM : icône, couleur et mot
    fn v_etat(&mut self, parent: i64, css: Css) -> Result<()> {
        let base = css! { "flex-shrink" => 0, "align-items" => "flex-end", "justify-content" => "center" };
        let b = self.boite(parent, fus(base, css), &[])?;
        self.copier("ClubVisionRowFull", "état", b, vec![], |t, r| t.template_alias(r) == "ClubVisionObjectiveProgressWidget")?;
        Ok(())
    }

    /// infobulle de FM : l'explication de l'objectif, ou le texte de `chemin`
    fn v_bulle(&mut self, parent: i64, chemin: Option<&str>) -> Result<()> {
        let n = self.copier("ClubVisionObjectiveRow", "infobulle", parent, vec![], |t, r| t.template_alias(r) == "StandardTextTooltip")?;
        let Some(chemin) = chemin else { return Ok(()) };
        let rid = self.o.t.elem(n).and_then(|e| e.get("m_SerializedDataOverride")).and_then(Value::as_list).and_then(|l| l.first());
        let rid = rid.and_then(|s| va(s, &["m_SerializedData", "rid"])).and_then(Value::as_i64);
        let b = rid.and_then(|r| self.o.t.reference_mut(r)).and_then(|x| va_mut(x, &["data", "TextBinding"]));
        poser(b.ok_or_else(|| absent("infobulle"))?, &["m_direct", "Path", "m_path"], Value::from(chemin));
        Ok(())
    }

    fn v_avec_etat(&mut self, parent: i64) -> Result<i64> {
        let v = self.si_entier(parent, "clubvision.VisionObjectiveProgress", NE_PAS, SANS_ETAT)?;
        self.style(v, css! { "flex-direction" => "row", "align-items" => "center", "flex-shrink" => 0 })?;
        Ok(v)
    }

    /// icône | objectif | importance (FM) | barre de 5 niveaux | état (FM)
    fn v_objectif(&mut self, nom: &str) -> Result<()> {
        let r = self.v_ligne_neuve(OBJECTIF, nom)?;
        let css = css! {
            "align-items" => "center", "min-height" => LIGNE, "margin-bottom" => 4, "padding-left" => 10, "padding-right" => 10,
            "border-radius" => CARTE_ARRONDI, "background-color" => FOND_LIGNE,
        };
        let c = self.rangee(r, css)?;
        self.v_icone(c, 28.0)?;
        let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "margin-right" => 10 };
        let zone = self.boite(c, css, &[])?;
        self.texte_lie("clubvision.VisionObjectiveName", zone, &FORT, css! { "white-space" => "normal" })?;
        self.v_bulle(zone, None)?;
        let v = self.v_avec_etat(c)?;
        self.copier("ClubVisionRowFull", "importance", v, css! { "margin-right" => 12 }, |t, r| club::renvoi(t, r, "VisionObjectiveImportance"))?;
        let css = css! { "flex-direction" => "row", "align-items" => "center" };
        let barre = self.v_niveau(v, TABLE_PROGRES, "BackgroundColourStyle", "clubvision.VisionObjectiveProgress", css)?;
        let classes = segments("p", 5);
        for cl in &classes {
            let css = css! { "width" => SEGMENT.0, "height" => SEGMENT.1, "margin-right" => 3, "flex-shrink" => 0, "border-radius" => 2 };
            let b = self.boite(barre, css, &[cl])?;
            sans_clic(&mut self.o.t, b);
        }
        for (cl, k, couleur) in PROGRES {
            self.v_niveau_couleur(cl, &classes[..k], couleur)?;
        }
        self.v_etat(v, css! { "min-width" => ETAT, "margin-left" => 8 })?; // un état plus long pousse la barre au lieu de la couvrir
        self.v_eteints(&classes)
    }

    /// icône | objectif | état
    fn v_objectif_plan(&mut self, nom: &str) -> Result<()> {
        let r = self.v_ligne_neuve(PLAN, nom)?;
        let css = css! { "align-items" => "center", "width" => LARGEUR_PLAN, "height" => LIGNE_PLAN, "padding-right" => 10 };
        let c = self.rangee(r, css)?;
        self.v_icone(c, 20.0)?;
        let css = css! {
            "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "margin-right" => 8,
            "max-height" => LIGNE_PLAN, "overflow" => "hidden",
        };
        let zone = self.boite(c, css, &[])?;
        self.texte_lie("clubvision.VisionObjectiveName", zone, &["body-sm", "global-text-primary"], css! { "white-space" => "normal" })?;
        self.v_bulle(zone, None)?;
        let v = self.v_avec_etat(c)?;
        self.v_etat(v, vec![])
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
        return Ok((true, vec!["Vision et supporters sur une page : déjà posés".into()], vec![]));
    }
    let src = c.sources()?;
    let mut ecrits = Vec::new();
    for m in MODELES {
        let mut p = P { remap_de: Some(RAPPORT), ..P::new(c.original(m, &marque)?, &src, c, PREFIXE) };
        match m {
            MODELE => p.v_page(&nom)?,
            _ if m == OBJECTIF.0 => p.v_objectif(&nom)?,
            _ => p.v_objectif_plan(&nom)?,
        }
        ecrits.extend(ecrire(p.o, Some(&src))?);
    }
    Ok((true, vec!["Vision et supporters sur une page : posés".into()], ecrits))
}

pub fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    c.remettre(&MODELES, &marque)
}

/// notre bloc seul sur la page, dans les 3 tailles
pub fn autres(a: &mut [Atelier], o: &[Option<Atelier>], retirer: bool, _classique: bool) -> Result<Vec<String>> {
    let orig = o[0].as_ref().ok_or_else(|| absent("grille d'origine"))?;
    Ok(une_seule(&mut a[0], orig, retirer, "ClubVisionCardGridCompositionSet", "ClubVisionBlock", "")?.1)
}
