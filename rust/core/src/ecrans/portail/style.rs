//! Portail : styles de FM pour nos ajouts (couleurs des tableaux, menu de compétition sans pavé gris).

use super::*;

/// lignes de liste : nos classes, couleurs des tableaux de FM (suivent le thème)
pub(crate) const ALTERNEE: &str = "uipicker-portail-fm-v2-alternee";
pub(crate) const CHOISIE: &str = "uipicker-portail-fm-v2-choisie";
pub(crate) const SURVOL: &str = "uipicker-portail-fm-v2-survol";
const MENU: &str = "uipicker-portail-fm-v2-menu";
/// px, nom de compétition ; au-delà « … »
const NOM_MAX: f64 = 260.0;
const RAYON_ID: i64 = 262147;
const GAUCHE: i64 = 131099;
const DROITE: i64 = 131100;
const GRANDIR: i64 = 131084;

impl P<'_> {
    /// à appeler une fois par modèle avant d'utiliser ALTERNEE, CHOISIE ou q_menu_propre ; un 2e appel ne fait rien
    pub(crate) fn q_regles_fm(&mut self) -> Result<()> {
        let regles = self.o.f.valeur.get("m_Rules").and_then(Value::as_list).unwrap_or(&[]);
        let deja = regles
            .iter()
            .flat_map(|r| r.get("m_ComplexSelectors").and_then(Value::as_list).unwrap_or(&[]))
            .flat_map(|c| c.get("m_Selectors").and_then(Value::as_list).unwrap_or(&[]))
            .flat_map(|s| s.get("m_Parts").and_then(Value::as_list).unwrap_or(&[]))
            .any(|p| txt(p, "m_Value") == MENU);
        if deja {
            return Ok(());
        }
        let racine = self.q_racine()?;
        brancher_feuille(&mut self.o, racine);
        let (menu, survol) = (format!(".{MENU}"), format!(".{SURVOL}:hover"));
        const SANS_BORD: &str = ".si-dropdown-no-border"; // le bouton, pas la liste ouverte
        for (etapes, props) in [
            (vec![(format!(".{ALTERNEE}"), false)], vec![(FOND_ID, var("--data-tables-background-odd"))]),
            (vec![(survol, false)], vec![(FOND_ID, var("--data-tables-background-hover"))]),
            (vec![(format!(".{CHOISIE}"), false)], vec![(FOND_ID, var("--data-tables-background-selected"))]),
            (
                vec![(menu.clone(), false), (SANS_BORD.into(), false), (".si-dropdown__selection-field".into(), false)],
                vec![
                    (FOND_ID, var("--colours-alpha-light-4")),
                    (GRANDIR, vec![(2, Value::Float(0.0))]),
                    (RAYON_ID, var("--buttons-global-radius-small")),
                    (GAUCHE, var("--global-padding-small")),
                    (DROITE, var("--global-padding-small")),
                ],
            ),
            (
                vec![(menu, false), (SANS_BORD.into(), false), (".si-dropdown__selection-field:hover".into(), false)],
                vec![(FOND_ID, var("--colours-alpha-light-8"))],
            ),
        ] {
            let etapes: Vec<(&str, bool)> = etapes.iter().map(|(s, d)| (s.as_str(), *d)).collect();
            regle(&mut self.o, &etapes, props, None, 0)?;
        }
        Ok(())
    }

    /// CompetitionNameVisible : logo + nom + chevron, voile léger, plus clair au survol. Liste, clic et choix de FM intacts
    pub(super) fn q_menu_propre(&mut self, menu: i64, a_droite: bool) -> Result<()> {
        let cadre = self.o.t.enfants(menu).first().copied().ok_or_else(|| absent("menu de compétition"))?;
        let liste = self.q_sous(menu, "menu de compétition", |t, r| typ(t, r) == "SIDropdown")?;
        let nom = self.du_nom(Some(liste), "label")?;
        let chevron = self.du_nom(Some(liste), "trailing-icon")?;
        self.q_regles_fm()?;
        let cede = || css! { "flex-shrink" => 1, "min-width" => 0 };
        self.style(menu, cede())?;
        sans_marges(&mut self.o.t, cadre);
        self.style(cadre, fus(css! { "height" => 25 }, cede()))?; // 25 px : minimum de .si-dropdown
        ajouter_classes(&mut self.o.t, cadre, &[MENU]);
        // .si-dropdown garde ses 200 px au moins : la liste ouverte a la même largeur qu'avant
        poser_classes(&mut self.o.t, liste, &["si-dropdown-no-border"]);
        let cote = if a_droite { "flex-end" } else { "flex-start" };
        self.style(liste, css! { "justify-content" => cote, "align-self" => cote })?;
        let mut r = nom;
        while r != liste {
            // du texte au bouton : chacun peut rétrécir, sinon le nom long pousse le chevron dehors
            self.style(r, cede())?;
            r = self.o.t.parent_de(r).ok_or_else(|| absent("menu de compétition"))?;
        }
        let classes = [
            "heading-xsmall-14px", "global-text-primary", "margin-right-global-gap-small", "sitext-hover-cursor", "content-no-wrap",
            "content-ellipsis",
        ];
        poser_classes(&mut self.o.t, nom, &classes);
        self.style(nom, css! { "max-width" => NOM_MAX })?;
        if let Some(p) = self.o.t.parent_de(nom) {
            sans_marges(&mut self.o.t, p);
        }
        let logo = self.o.t.enfants(liste)[0];
        self.style(logo, css! { "flex-shrink" => 0 })?;
        sans_marges(&mut self.o.t, chevron);
        Ok(())
    }
}
