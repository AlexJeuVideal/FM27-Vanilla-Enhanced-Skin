//! Club > Finances > Vue d'ensemble, version moderne (essai Python v3) : mêmes données, mêmes clics et même place que
//! finances_tuile_unique, chaque partie dans sa carte, plus de traits.
//! Modèle : FinanceOverviewGraphsBlock, refait depuis la page de finances_tuile_unique (elle-même refaite depuis l'original).
//! graphes_finances repasse après (SUIVANTS), moderne comme classique.

use super::*;
use crate::finances_tuile_unique as fu;

const VERSION: i64 = 4;
/// px : marge intérieure d'une carte, écart entre les cartes
const MARGE: f64 = 8.0;
const ECART: f64 = 8.0;
/// hauteur minimum des courbes (FM : 106, 76, 126) : elles grandissent s'il y a la place, cèdent si elle manque
const COURBES: [(&str, i32); 4] =
    [("OveralChart", 70), ("ProjectionChart", 50), ("FMLineChart_TotalIncome", 80), ("FMLineChart_Expenditures", 80)];
const PREFIXE: &str = "UIPickerFinancesModerne";

fn souple() -> Css {
    css! { "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0, "overflow" => "hidden" }
}

fn est_trait(t: &Modele, r: i64) -> bool {
    t.template_alias(r).starts_with("layout-divider")
}

impl P<'_> {
    fn f_en_carte(&mut self, r: i64, css: Css) -> Result<()> {
        garder_classes(&mut self.o.t, r, |c| !c.starts_with("margin-"));
        let base = css! { "padding" => MARGE, "margin-bottom" => ECART, "margin-left" => 0, "margin-right" => 0 };
        self.habiller(r, fus(base, css))
    }

    /// les morceaux rangés dans une carte, à la place du premier
    fn f_carte_de(&mut self, parent: i64, morceaux: &[i64], css: Css) -> Result<()> {
        let i = crate::hierarchie::index_de(&self.o.t, parent, morceaux[0]);
        let c = self.boite_en(parent, css! { "flex-direction" => "column" }, &[], "", Some(i))?;
        for m in morceaux {
            self.o.t.deplacer(*m, c, None)?;
        }
        self.f_en_carte(c, css)
    }

    fn f_sans_traits(&mut self, r: i64) {
        for k in self.o.t.enfants(r) {
            if est_trait(&self.o.t, k) {
                self.o.t.retirer(k);
            }
        }
    }

    fn f_page(&mut self, nom: &str) -> Result<()> {
        let ligne = self.du_nom(None, fu::NOM_RACINE)?;
        let cadre = self.o.t.parent_de(ligne).ok_or_else(|| absent(fu::MODELE))?;
        self.style(cadre, css! { "padding" => 0, "border-width" => 0, "background-color" => [0.0, 0.0, 0.0, 0.0] })?;
        self.f_sans_traits(ligne); // le trait vertical
        let (g, d) = (format!("{}Gauche", fu::PREFIXE), format!("{}Droite", fu::PREFIXE));
        let g = self.du_nom(Some(ligne), &g)?;
        self.f_gauche(g)?;
        let d = self.du_nom(Some(ligne), &d)?;
        self.f_droite(d)?;
        sd_set(&mut self.o.t, cadre, "name", Value::from(nom));
        sd_set(&mut self.o.t, cadre, "name_UxmlAttributeFlags", Value::Int(1));
        Ok(())
    }

    fn f_gauche(&mut self, g: i64) -> Result<()> {
        let enfants = self.o.t.enfants(g);
        let groupes: Vec<&[i64]> = enfants.split(|k| est_trait(&self.o.t, *k)).collect();
        let &[solde, projections, &[bas], &[_]] = groupes.as_slice() else {
            return Err(absent(format!("{} : parties de gauche", fu::MODELE)));
        };
        if solde.len() != 2 || projections.len() != 2 {
            return Err(absent(format!("{} : parties de gauche", fu::MODELE)));
        }
        self.f_sans_traits(g);
        self.style(g, css! { "margin-right" => ECART })?;
        self.f_carte_de(g, solde, souple())?;
        self.f_carte_de(g, projections, souple())?;
        self.f_sans_traits(bas);
        garder_classes(&mut self.o.t, bas, |c| !c.starts_with("margin-"));
        self.style(bas, fus(souple(), css! { "margin-bottom" => 0 }))?;
        for (nom, marge) in [("IcomeFrame", ECART), ("ExpendituresFrame", 0.0)] {
            let r = self.du_nom(Some(bas), nom)?;
            let css = css! {
                "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "min-height" => 0,
                "overflow" => "hidden", "margin-right" => marge,
            };
            self.f_en_carte(r, css)?;
        }
        for (nom, px) in COURBES {
            let r = self.du_nom(Some(g), nom)?;
            self.style(r, css! { "min-height" => px, "flex-grow" => 1, "flex-shrink" => 1 })?;
        }
        let titre = self.du_nom(Some(g), "OveralBalanceText")?;
        self.o.t.set_classes(titre, STYLE_TITRE.iter().map(|c| c.to_string()).collect());
        Ok(())
    }

    fn f_droite(&mut self, d: i64) -> Result<()> {
        self.f_sans_traits(d);
        let cale = self.du_nom(Some(d), &format!("{}EcartSmall", fu::PREFIXE))?;
        self.o.t.retirer(cale); // calait un trait qui n'existe plus
        for n in ["TransferBudget-Frame", "Wage-Frame", "ScoutingFrame"] {
            let r = self.du_nom(Some(d), n)?;
            if let Some(p) = self.o.t.parent_de(r) {
                self.f_sans_traits(p);
            }
            self.f_en_carte(r, vec![])?;
        }
        for alias in [fu::SOLDE_BLOC, fu::CA_BLOC] {
            // clic posé sur le titre du bloc
            let zone = self.du_nom(Some(d), &format!("{}Entete{}", fu::PREFIXE, alias.split('_').next().unwrap_or("")))?;
            let bloc = self.o.t.parent_de(zone).ok_or_else(|| absent(alias))?;
            self.f_sans_traits(bloc);
            if typ(&self.o.t, bloc) == "SIVisible" {
                // pas de fond sur un SIVisible : son contenu passe dans une carte
                let morceaux = self.o.t.enfants(bloc);
                self.f_carte_de(bloc, &morceaux, fus(souple(), css! { "flex-basis" => 0, "margin-bottom" => 0 }))?;
            } else {
                self.f_en_carte(bloc, fus(souple(), css! { "flex-basis" => 0 }))?;
            }
        }
        Ok(())
    }
}

fn marque(t: &Modele) -> bool {
    a_prefixe(t, PREFIXE)
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let nom = c.version(PREFIXE, VERSION);
    if a_nom(&c.actuel(fu::MODELE)?.t, &nom) {
        return Ok((true, vec!["écran des Finances moderne : déjà posé".into()], vec![]));
    }
    let src = c.sources()?;
    let o = fu::construit(c.l)?.map_err(|e| Error(format!("{} : {e}", fu::MODELE)))?;
    let mut p = P { cadre_fm: false, ..P::new(o, &src, c, PREFIXE) };
    p.f_page(&nom)?;
    Ok((true, vec!["écran des Finances moderne : posé".into()], ecrire(p.o, Some(&src))?))
}

/// classique : la page de finances_tuile_unique ; sinon celle de FM
pub fn retirer(c: &Contexte, classique: bool) -> Result<Pose> {
    if !marque(&c.actuel(fu::MODELE)?.t) {
        return Ok((true, vec![], vec![]));
    }
    if !classique {
        return c.remettre(&[fu::MODELE], &marque);
    }
    let o = fu::construit(c.l)?.map_err(|e| Error(format!("{} : {e}", fu::MODELE)))?;
    Ok((true, vec!["page des Finances en une tuile remise".into()], ecrire(o, None)?))
}
