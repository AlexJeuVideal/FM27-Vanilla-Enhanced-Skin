//! Centre médical > Blessures actuelles, version moderne (essai Python v5) : la liste des blessés (tableau de FM) et la
//! fiche du blessé choisi en tuiles. Grand : le bloc prend toute la page ; blessés, dessous joueurs à risque | saison et
//! retours récents, à droite la fiche et le bilan par joueur. Moyen et Petit : fiche en bandeau sous la liste.
//! Modèle : MedicalCentreCurrentInjuriesBlock ; grille : MedicalCentreCurrentInjuriesReport (Grand seulement).
//! Pas de version classique du skin : retiré = l'écran de FM.

use super::club::MOT_AUTO;
use super::prets::RAPPORT;
use super::*;

const VERSION: i64 = 9;
/// px, Grand
const LARGEUR_FICHE: f64 = 440.0;
const PHOTO: f64 = 48.0;
/// px, une ligne de la fiche
const LIGNE: f64 = 36.0;
/// px, hauteur minimum de la courbe de la saison
const COURBE: f64 = 180.0;
/// liste des blessés : en-tête du tableau + 1 ligne, une ligne (celle de FM), lignes au plus avant de défiler (Grand)
const LISTE_BASE: f64 = 40.0;
const LISTE_LIGNE: f64 = 52.0;
const LISTE_MAX: i32 = 8;
/// px, « sous surveillance » : jamais plus petite
const RETOURS_MIN: f64 = 150.0;

pub const BUNDLES: &[&str] = &[crate::finances_tuile_unique::TUILES_BUNDLE];
const MODELE: &str = "MedicalCentreCurrentInjuriesBlock";
const ENSEMBLE: &str = "MedicalCentreCurrentInjuriesReportGridCompositionSet";
const RETOURS: &str = "SquadRecentlyReturnedTile_4x4";
const RISQUE: &str = "SquadInjuryRiskAssessmentTile_8x4";
const PREFIXE: &str = "UIPickerMedical";
/// écrit par le tableau de FM (SelectedItemsBinding)
const CHOIX: &str = "Person";
const GRANDE_FENETRE: &str = "app.GridBreakpointIsLarge";
/// type du match de retour visé (colonne « injury-target-return-fixture »)
const RENCONTRE: i64 = 1718188148;
/// cellules du tableau de FM -> GUID
const DETAIL: (&str, &str) = ("PlayerInjuryDetailedCell", "aca1152b4d3045544b3967dd015ce70c");
const GRAVITE: (&str, &str) = ("PlayerInjurySeverityCell", "b60e68835814cef44ae585f05788388d");
const SOINS: (&str, &str) = ("PlayerInjuryTreatmentCell", "62c0e55ee64be7d49a386fd0b92c5fe9");
const DATE: (&str, &str) = ("DateCell_BreakpointDependent", "43991811b4788964bbc52e4efa26d08c");
const MATCH: (&str, &str) = ("FixtureOpponentLogoNameDate", "7c9f04630a8f11548a93d1c2f22d175f");
const RISQUE_JOUEUR: (&str, &str) = ("PlayerInjuryRiskIconTextCell", "1b525242115a41c988fb1c50fa6cc40f");
const GRIS: [&str; 2] = ["body-sm", "global-text-secondary"];

fn souple() -> Css {
    css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "min-height" => 0 }
}

impl P<'_> {
    pub(super) fn m_si(&mut self, parent: i64, chemin: &str, inverse: bool, css: Css) -> Result<i64> {
        let v = self.si(parent, chemin, inverse)?;
        self.style(v, fus(css! { "align-self" => "stretch" }, css))?;
        Ok(v)
    }

    fn m_page(&mut self, nom: &str) -> Result<()> {
        let corps = self.du_nom(None, "Body")?;
        let titre = self.du_nom(None, "CurrentInjuriesTitleFrame")?;
        let tableau = self.du_nom(None, "CurrentInjuriesSwitch")?;
        let enfants = self.o.t.enfants(corps);
        let actions = enfants.iter().copied().find(|k| typ(&self.o.t, *k) == "SIVisible").filter(|_| enfants.len() == 3);
        let actions = actions.ok_or_else(|| absent(format!("{MODELE} : parties de la page")))?;
        let cadre = self.du_nom(None, "MedicalCentreBindingExpect")?;
        garder_classes(&mut self.o.t, cadre, |c| !c.starts_with("siblock"));
        let racine = self.o.t.racine().and_then(|r| self.o.t.enfants(r).first().copied()).ok_or_else(|| absent(MODELE))?;
        regles_effets(&mut self.o, racine, "")?;
        self.style(corps, css! { "min-width" => 0, "min-height" => 0, "flex-shrink" => 1 })?;

        let page = self.boite_en(corps, fus(souple(), css! { "flex-direction" => "row", "align-self" => "stretch" }), &[], nom, None)?;
        sd_set(&mut self.o.t, page, "name_UxmlAttributeFlags", Value::Int(1));
        let gauche = self.colonne(page, souple())?;
        // à la hauteur du nombre de blessés ; prend toute la place quand le bas n'est pas affiché (Moyen, Petit)
        let css = css! { "margin-bottom" => 0, "flex-grow" => 1, "flex-shrink" => 1, "min-width" => 0, "min-height" => 0 };
        let tu = self.tuile(gauche, css)?;
        self.o.t.deplacer(titre, tu, None)?;
        garder_classes(&mut self.o.t, titre, |c| !c.starts_with("margin-"));
        self.style(titre, css! { "margin-bottom" => 8, "align-self" => "stretch" })?;
        let texte = self.du_nom(None, "CurrentInjuriesTitleText")?;
        self.o.t.set_classes(texte, STYLE_TITRE.iter().map(|c| c.to_string()).collect());
        let zone = self.zone_selon_nombre(tu, "Team.CurrentInjuryListCount", LISTE_BASE, LISTE_LIGNE, LISTE_MAX)?;
        self.style(zone, css! { "flex-grow" => 1, "min-height" => LISTE_BASE + 3.0 * LISTE_LIGNE })?;
        self.o.t.deplacer(tableau, zone, None)?;
        self.style(tableau, plein())?;
        let table = self.du_nom(None, "NearingReturnTable")?; // le premier blessé est choisi d'office
        sd_set(&mut self.o.t, table, "DefaultSelectFirstElement", Value::Int(1));
        sd_set(&mut self.o.t, table, "DefaultSelectFirstElement_UxmlAttributeFlags", Value::Int(1));

        // Grand : sous la liste, joueurs à risque et saison
        let css = fus(souple(), css! { "flex-grow" => 12, "margin-top" => TUILE_ECART }); // presque tout le reste
        let v = self.m_si(gauche, GRANDE_FENETRE, false, css)?;
        let bas = self.boite(v, fus(souple(), css! { "flex-direction" => "row", "align-self" => "stretch" }), &[])?;
        let css = css! { "margin-bottom" => 0, "margin-right" => TUILE_ECART, "overflow" => "hidden" };
        let tu = self.tuile(bas, fus(souple(), css))?;
        self.m_risques(tu)?;
        let droite = self.boite(bas, fus(souple(), css! { "flex-direction" => "column", "align-self" => "stretch" }), &[])?;
        let tu = self.tuile(droite, css! { "margin-bottom" => TUILE_ECART, "padding" => 12, "overflow" => "hidden", "flex-grow" => 1 })?;
        self.m_bilan(tu)?;
        let tu = self.tuile(droite, fus(souple(), css! { "margin-bottom" => 0, "padding" => 12, "overflow" => "hidden", "min-height" => RETOURS_MIN }))?;
        self.m_retours(tu)?;

        // Moyen et Petit : bandeau sous la liste
        let v = self.m_si(gauche, CHOIX, false, css! { "flex-shrink" => 0 })?;
        let v = self.m_si(v, GRANDE_FENETRE, true, css! { "margin-top" => TUILE_ECART })?;
        let copie = self.o.t.cloner(actions, v, None)?;
        self.m_fiche(v, copie, false)?;
        // Grand : colonne à droite
        let v = self.m_si(page, CHOIX, false, css! { "flex-shrink" => 0 })?;
        let css = css! { "width" => LARGEUR_FICHE, "margin-left" => TUILE_ECART, "flex-grow" => 1, "min-height" => 0 };
        let v = self.m_si(v, GRANDE_FENETRE, false, css)?;
        let zone = self.defile(v, None)?;
        self.style(zone, css! { "flex-grow" => 0 })?; // à sa hauteur : le bilan par joueur suit, sans trou
        self.m_fiche(zone, actions, true)?;
        let css = css! { "margin-top" => TUILE_ECART, "margin-bottom" => 0, "min-height" => 120, "overflow" => "hidden" };
        let tu = self.tuile(v, fus(souple(), css))?;
        self.m_tableau("SquadInjuryPlayerSummaryTile_4x6", tu)
    }

    // ---------- le reste de la page (Grand)
    /// tableau d'une tuile de FM ; dans la tuile il ignore la souris (elle est un bouton), ici non (molette)
    fn m_tableau(&mut self, modele: &str, parent: i64) -> Result<()> {
        let r = self.copier(modele, "tableau", parent, souple(), |t, r| typ(t, r) == "StreamedTable")?;
        sd_set(&mut self.o.t, r, "SetIgnorePickingMode", Value::Int(0));
        sd_set(&mut self.o.t, r, "SetIgnorePickingMode_UxmlAttributeFlags", Value::Int(1));
        Ok(())
    }

    fn m_risques(&mut self, tu: i64) -> Result<()> {
        let tete = self.rangee(tu, css! { "align-items" => "center", "margin-bottom" => 4 })?;
        self.copier(RISQUE, "icône", tete, vec![], |t, r| t.classes(r).iter().any(|c| c == "game-concepts-injury-risk_medium"))?;
        self.texte_lie("Team.PlayersAtRiskShortString", tete, &STYLE_TITRE, vec![])?;
        self.texte_lie("Team.ExhaustedAndRecurringInjuriesString", tu, &GRIS, css! { "margin-bottom" => 8, "white-space" => "normal" })?;
        self.m_tableau(RISQUE, tu)
    }

    /// page Résumé de la saison : gravités et courbe des blessures
    pub(super) fn m_bilan(&mut self, tu: i64) -> Result<()> {
        const CLASSE: &str = "medicial-injury-history-state4";
        let r = self.copier("MedicalCentreSeasonSummaryInjuriesBlock", "saison", tu, css! { "flex-shrink" => 0 }, |t, r| {
            t.classes(r).iter().any(|c| c == CLASSE)
        })?;
        let tout = self.o.t.parcours(Some(r));
        for x in &tout {
            // tout s'étirait (flex-grow de FM) : chaque partie à sa hauteur, la courbe prend le reste
            garder_classes(&mut self.o.t, *x, |c| c != CLASSE && c != "flex-grow-class");
        }
        let gravites = self.cherche(Some(r), "gravités", |t, x| typ(t, x) == "BindingVariables")?;
        self.style(gravites, css! { "margin-top" => 8, "margin-bottom" => 10, "flex-shrink" => 0 })?;
        for x in tout {
            if self.o.t.nom(x) == "axis_container" {
                // 160 px chez FM : la courbe, plus haute, y était coupée
                self.style(x, css! { "height-auto" => MOT_AUTO, "min-height" => COURBE + 8.0, "flex-grow" => 1, "flex-shrink" => 0 })?;
                let mut p = x;
                while p != r {
                    p = self.o.t.parent_de(p).ok_or_else(|| absent("courbe de la saison"))?;
                    self.style(p, css! { "flex-grow" => 1 })?;
                }
            }
            if typ(&self.o.t, x) == "FMLineChart" {
                self.style(x, css! { "height-auto" => MOT_AUTO, "min-height" => COURBE, "flex-grow" => 1, "flex-shrink" => 1, "min-width" => 0 })?;
            }
        }
        Ok(())
    }

    /// tuile « Revenu récemment » de FM : son titre, l'état des tests d'avant-match, son tableau
    fn m_retours(&mut self, tu: i64) -> Result<()> {
        let (s, r) = self.trouver(RETOURS, "titre", |t, r| {
            t.classes(r).iter().any(|c| c == "game-concepts-injury-recently-returned_medium")
        })?;
        let r = s.t.parent_de(r).and_then(|p| s.t.parent_de(p)).ok_or_else(|| absent(format!("{RETOURS} : titre")))?;
        self.greffer(&s, r, tu, css! { "flex-shrink" => 0, "margin-bottom" => 8 })?;
        self.m_tableau(RETOURS, tu)
    }

    // ---------- la fiche
    fn m_fiche(&mut self, parent: i64, actions: i64, colonne: bool) -> Result<()> {
        let maps = [("player", CHOIX, TYPE_PERSONNE), ("binding", CHOIX, TYPE_PERSONNE), ("person", CHOIX, TYPE_PERSONNE)];
        let sens = if colonne { "column" } else { "row" };
        let rm = self.remap(parent, &maps, css! { "align-self" => "stretch", "flex-direction" => sens, "flex-shrink" => 0 })?;
        for i in 0..4 {
            let ecart = if i == 3 { 0.0 } else { TUILE_ECART };
            let tu = if colonne {
                self.tuile(rm, css! { "margin-bottom" => ecart, "padding" => 14 })?
            } else {
                self.tuile(rm, fus(souple(), css! { "margin-bottom" => 0, "margin-right" => ecart }))?
            };
            match i {
                0 => self.m_joueur(tu, actions)?,
                1 => self.m_blessure(tu)?,
                2 => self.m_retour(tu)?,
                _ => self.m_saison(tu)?,
            }
        }
        Ok(())
    }

    /// « i » | photo + nom, âge et postes ; clic = fiche du joueur ; actions de FM dessous
    fn m_joueur(&mut self, tu: i64, actions: i64) -> Result<()> {
        let zone = self.boite(tu, css! { "align-self" => "stretch", "flex-shrink" => 0 }, &[&classe("carte")])?;
        let lg = self.rangee(zone, css! { "align-items" => "center" })?;
        let tete = self.nomme(RAPPORT, "VisualElement-Header", lg, souple())?;
        let photo = self.cherche(Some(tete), "photo du joueur", |t, r| t.template_alias(r) == "thumbnails-alt-person-picture")?;
        self.style(photo, css! { "width" => PHOTO, "height" => PHOTO, "flex-shrink" => 0 })?;
        calque(&mut self.o, self.src, zone, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
        let nom = self.cherche(Some(tete), "nom du joueur", |t, r| renvoie(t, r, None, Some("player.Name")))?;
        let place = self.o.t.parent_de(nom).ok_or_else(|| absent("nom du joueur"))?;
        self.style(place, css! { "flex-shrink" => 1, "min-width" => 0 })?;
        let ligne = self.rangee(place, css! { "align-items" => "center" })?;
        let i = crate::hierarchie::index_de(&self.o.t, place, nom);
        self.o.t.deplacer(ligne, place, Some(i))?;
        self.p_info(ligne)?;
        self.o.t.deplacer(nom, ligne, None)?;
        self.style(nom, css! { "flex-shrink" => 1, "min-width" => 0 })?;
        let (ev, fiche) = (self.p_fiche_joueur(), format!("{PREFIXE}Fiche"));
        for r in self.o.t.parent_de(photo).into_iter().chain([nom]) {
            bouton_plein(&mut self.o, self.src, r, &fiche, ev.clone())?; // cellules opaques au clic : un bouton à elles
        }
        self.p_laisser_passer(lg);
        let b = bouton_plein(&mut self.o, self.src, zone, &fiche, ev)?;
        let i = crate::hierarchie::index_de(&self.o.t, zone, lg);
        self.o.t.deplacer(b, zone, Some(i))?;
        self.o.t.deplacer(actions, tu, None)?;
        for r in self.o.t.parcours(Some(actions)) {
            garder_classes(&mut self.o.t, r, |c| !c.starts_with("margin-top"));
        }
        self.style(actions, css! { "margin-top" => 8, "flex-grow" => 0 })
    }

    /// libellé à gauche ; rend la case de droite
    fn m_ligne(&mut self, tu: i64, libelle: &str) -> Result<i64> {
        let css = css! { "align-items" => "center", "justify-content" => "space-between", "min-height" => LIGNE, "flex-shrink" => 0 };
        let lg = self.rangee(tu, css)?;
        self.texte_fixe(libelle, lg, &GRIS, css! { "margin-right" => 10, "flex-shrink" => 0 })?;
        self.rangee(lg, css! { "align-items" => "center", "justify-content" => "flex-end", "flex-shrink" => 1, "min-width" => 0 })
    }

    fn m_valeur(&mut self, tu: i64, libelle: &str, chemin: &str) -> Result<()> {
        let c = self.m_ligne(tu, libelle)?;
        self.texte_lie(chemin, c, &["body-sm-strong", "global-text-primary"], vec![])?;
        Ok(())
    }

    fn m_case(&mut self, tu: i64, libelle: &str, cellule: (&str, &str), map: (&str, &str, i64)) -> Result<()> {
        let c = self.m_ligne(tu, libelle)?;
        self.cellule(c, cellule.0, cellule.1, &[map], vec![])?;
        Ok(())
    }

    fn m_blessure(&mut self, tu: i64) -> Result<()> {
        let maps = [
            ("injuryimagefront", "player.currentinjury.injuryimagefront", 0),
            ("injuryimageback", "player.currentinjury.injuryimageback", 0),
            ("injurydescription", "player.currentinjury.injurydescription", 0),
            ("injurytimemissed", "player.currentinjury.InjuryDuration", 0),
        ];
        self.cellule(tu, DETAIL.0, DETAIL.1, &maps, css! { "margin-bottom" => 4 })?;
        let l = self.tx("Gravité", "Severity");
        self.m_case(tu, &l, GRAVITE, ("injuryseverity", "player.currentinjury.InjurySeverity", 0))?;
        let l = self.tx("Soins", "Treatment");
        self.m_case(tu, &l, SOINS, ("injurytreatment", "player.currentinjury.InjuryTreatment", 0))
    }

    fn m_retour(&mut self, tu: i64) -> Result<()> {
        let l = self.tx("Retour prévu", "Expected return");
        self.m_valeur(tu, &l, "player.currentinjury.InjuryDurationLong")?;
        let l = self.tx("Match visé", "Target match");
        self.m_case(tu, &l, MATCH, ("binding", "player.injurytargetedreturnfixture", RENCONTRE))?;
        let l = self.tx("Blessé le", "Injured on");
        self.m_case(tu, &l, DATE, ("value", "player.currentinjury.InjuryDate", 0))?;
        let l = self.tx("Risque", "Risk");
        self.m_case(tu, &l, RISQUE_JOUEUR, ("binding", CHOIX, TYPE_PERSONNE))
    }

    fn m_saison(&mut self, tu: i64) -> Result<()> {
        let l = self.tx("Blessures cette saison", "Injuries this season");
        self.m_valeur(tu, &l, "player.injuriesthisseason")?;
        let l = self.tx("Saison dernière", "Last season");
        self.m_valeur(tu, &l, "player.injurieslastseason")?;
        let l = self.tx("Temps manqué", "Time missed");
        self.m_valeur(tu, &l, "player.injuriestimemissed.displayvalue")
    }
}

fn marque(t: &Modele) -> bool {
    a_prefixe(t, PREFIXE)
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let nom = c.version(PREFIXE, VERSION);
    if a_nom(&c.actuel(MODELE)?.t, &nom) {
        return Ok((true, vec!["Centre médical moderne : déjà posé".into()], vec![]));
    }
    let src = c.sources()?;
    let mut p = P { remap_de: Some(RAPPORT), ..P::new(c.original(MODELE, &marque)?, &src, c, PREFIXE) };
    p.m_page(&nom)?;
    Ok((true, vec!["Centre médical moderne : posé".into()], ecrire(p.o, Some(&src))?))
}

pub fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    c.remettre(&[MODELE], &marque)
}

pub fn autres(a: &mut [Atelier], o: &[Option<Atelier>], retirer: bool, _classique: bool) -> Result<Vec<String>> {
    // Grand seulement : en Moyen / Petit la page ne montre ni les risques ni la saison, les tuiles du bas y restent
    let orig = o[0].as_ref().ok_or_else(|| absent("grille d'origine"))?;
    Ok(crate::finances_tuile_unique::une_seule(&mut a[0], orig, retirer, ENSEMBLE, MODELE, "-Large")?.1)
}
