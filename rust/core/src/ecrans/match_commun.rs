//! Briques communes à l'avant-match et au rapport de match : cadre de FM recopié, stade, ligne d'infos, variables, zoom.

use super::histoire::{souple, EQUIPE, GRIS_LIGNE};
pub(super) use super::portail::{CELLULE_COMP, COMPETITION};
use super::portail::{DROITE_A_GAUCHE, GAUCHE_A_DROITE};
use super::*;

pub(super) const LOGO: f64 = 96.0;
const STADE_OPACITE: f64 = 0.55;
const VOILE: [f64; 4] = [0.03, 0.04, 0.07, 0.45];
/// px, ligne d'infos en bas du bandeau
const INFOS: f64 = 52.0;
pub(super) const DOM: &str = "fixture.HomeTeam";
pub(super) const EXT: &str = "fixture.AwayTeam";
pub(super) const PHOTO: (&str, &str) = ("PersonPicture", "a3126e03e5bea6348ba86f23b5c5d7de");
pub(super) const NOTE: (&str, &str) = ("data_display-average_rating-default-default", "dbe831f2ed7f2d1498569acdc084c280");
/// « i » de FM pour un entraîneur : la fiche au survol
pub(super) const INFO_STAFF: (&str, &str) = ("NonPlayerReportPreviewTooltip", "435b45f976d924542ba614581a0191d1");
pub(super) const UNE_LIGNE: [&str; 2] = ["content-no-wrap", "content-ellipsis"];
pub(super) const GROS_LIGNE: [&str; 4] = ["heading-xl", "global-text-primary", "content-no-wrap", "content-ellipsis"];
pub(super) const FORT: [&str; 2] = ["body-sm-strong", "global-text-primary"];
pub(super) const FORT_LIGNE: [&str; 4] = ["body-sm-strong", "global-text-primary", "content-no-wrap", "content-ellipsis"];

pub(crate) fn pleine() -> Css {
    fus(souple(), css! { "align-self" => "stretch" })
}

/// chemin direct de la liaison `cle`
pub(super) fn direct(t: &Modele, r: i64, cle: &str) -> String {
    t.sd(r).and_then(|d| va(d, &[cle, "m_direct", "Path", "m_path"])).and_then(Value::as_str).unwrap_or("").to_string()
}

/// aiguillage de FM sur la donnée `chemin`
pub(super) fn aiguille(t: &Modele, r: i64, chemin: &str) -> bool {
    typ(t, r) == "BindableSwitchElement" && direct(t, r, "Binding") == chemin
}

pub(super) fn remplacer_octets(b: &[u8], ancien: &[u8], neuf: &[u8]) -> (Vec<u8>, usize) {
    let (mut out, mut i, mut n) = (Vec::with_capacity(b.len()), 0, 0);
    while i < b.len() {
        if b[i..].starts_with(ancien) {
            out.extend_from_slice(neuf);
            i += ancien.len();
            n += 1;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    (out, n)
}

impl P<'_> {
    /// gabarit `inclus` de la page, recopié en clair depuis `cadre` avec les réglages de la page ; rend sa grille (type `grille`)
    pub(super) fn w_cadre(&mut self, inclus: &str, cadre: &str, grille: &str) -> Result<i64> {
        let ancien = self.cherche(None, "gabarit de la page", |t, r| t.template_alias(r) == inclus)?;
        let parent = self.o.t.parent_de(ancien).filter(|_| self.o.t.enfants(ancien).is_empty()).ok_or_else(|| absent("gabarit de la page"))?;
        let (s, carte) = self.trouver(cadre, "#CardController", |t, r| t.nom(r) == "CardController")?;
        let neuf = self.greffer(&s, carte, parent, vec![])?;
        let (de, vers) = (s.t.parcours(Some(carte)), self.o.t.parcours(Some(neuf)));
        if de.len() != vers.len() {
            return Err(absent(format!("{cadre} : copie")));
        }
        let ids: HashMap<i64, i64> =
            de.iter().zip(vers).filter_map(|(a, b)| Some((s.t.elem(*a)?.get("m_Id")?.as_i64()?, b))).collect();
        let reglages = self.o.t.elem(ancien).and_then(|e| e.get("m_SerializedDataOverride")).and_then(Value::as_list).unwrap_or(&[]).to_vec();
        for mut o in reglages {
            let manque = || absent(format!("{cadre} : élément réglé par la page"));
            let chemin = o.get("m_ElementIdsPath").and_then(Value::as_list).ok_or_else(manque)?.to_vec();
            let rid = va(&o, &["m_SerializedData", "rid"]).and_then(Value::as_i64).ok_or_else(manque)?;
            let donnees = self.o.t.reference(rid).cloned().ok_or_else(manque)?;
            let cible = chemin.first().and_then(Value::as_i64).and_then(|i| ids.get(&i)).copied().ok_or_else(manque)?;
            if chemin.len() == 1 {
                // élément du gabarit : ses valeurs changées (…Flags = 1)
                let data = donnees.get("data").ok_or_else(manque)?;
                for (k, v) in data.as_map().into_iter().flatten() {
                    let Some(champ) = k.strip_suffix("_UxmlAttributeFlags").filter(|_| v.as_i64().is_some_and(|n| n != 0)) else { continue };
                    if let Some(x) = data.get(champ) {
                        sd_set(&mut self.o.t, cible, champ, x.clone());
                        sd_set(&mut self.o.t, cible, k, v.clone());
                    }
                }
            } else {
                // élément d'un modèle inclus par le gabarit
                let n = self.o.t.inserer_ref(donnees);
                o.set("m_ElementIdsPath", Value::List(chemin[1..].to_vec()));
                poser(&mut o, &["m_SerializedData", "rid"], Value::Int(n));
                let e = self.o.t.elem_mut(cible).ok_or_else(manque)?;
                if e.get("m_SerializedDataOverride").is_none() {
                    e.set("m_SerializedDataOverride", Value::List(vec![]));
                }
                e.get_mut("m_SerializedDataOverride").and_then(Value::as_list_mut).ok_or_else(manque)?.push(o);
            }
        }
        self.o.t.retirer(ancien);
        self.hi_sous(neuf, "grille de la page", |t, r| typ(t, r) == grille)
    }

    /// n cases, celle dont le numéro est la valeur de `chemin` est affichée (et construite)
    pub(super) fn w_aiguillage(&mut self, parent: i64, chemin: &str, n: usize, css: Css) -> Result<(i64, Vec<i64>)> {
        let sw = self.aiguillage(None, parent, "")?;
        sd_set(&mut self.o.t, sw, "name_UxmlAttributeFlags", Value::Int(1));
        if let Some(sd) = self.o.t.sd_mut(sw) {
            poser(sd, &["Binding", "m_direct", "Path", "m_path"], Value::from(chemin));
        }
        fixer_classes(&mut self.o.t, sw, &["flex-grow-class", "align-self-stretch-class"]);
        self.sans_regle(sw, css)?;
        let cases = (0..n).map(|_| self.boite(sw, vec![], &["flex-grow-class"])).collect::<Result<_>>()?;
        Ok((sw, cases))
    }

    /// r remplit son parent, son contenu grossi (ou réduit) z fois
    pub(crate) fn w_zoomer(&mut self, r: i64, z: f64) -> Result<()> {
        self.reduire(r, z, z, vec![])?;
        self.echelle(r, z, z)
    }

    pub(crate) fn w_ligne(&mut self, parent: i64, css: Css) -> Result<i64> {
        self.boite(parent, fus(fus(pleine(), css! { "flex-direction" => "row" }), css), &[])
    }

    /// « i » de FM ; index : sa place dans `parent`
    pub(super) fn w_info(&mut self, parent: i64, chemin: &str, index: Option<usize>, modele: (&str, &str)) -> Result<()> {
        let css = css! { "margin-right" => 4, "align-self" => "center" };
        let rm = self.cellule(parent, modele.0, modele.1, &[("binding", chemin, TYPE_PERSONNE)], css)?;
        if index.is_some() {
            self.o.t.deplacer(rm, parent, index)?;
        }
        Ok(())
    }

    /// variables {nom: valeur de départ} lues par ce qui est dessous
    pub(super) fn w_variables(&mut self, parent: i64, valeurs: &[(&str, &str)], css: Css) -> Result<i64> {
        let v = self.nomme("HeatMapsMatch_4x4", "BindingVariables", parent, fus(pleine(), css))?;
        vider(&mut self.o.t, v);
        poser_classes(&mut self.o.t, v, &[]);
        let modele = self.o.t.sd(v).and_then(|d| d.get("ValueVariables")).and_then(Value::as_list).and_then(|l| l.first()).cloned();
        let modele = modele.ok_or_else(|| absent("variables de FM"))?;
        let liste = valeurs.iter().map(|(n, x)| {
            let mut m = modele.clone();
            m.set("m_name", Value::from(*n));
            poser(&mut m, &["m_scopeValue", "m_serializedData"], Value::from(*x));
            m
        });
        let liste = Value::List(liste.collect());
        sd_set(&mut self.o.t, v, "ValueVariables", liste);
        Ok(v)
    }

    // ---------- le bandeau
    /// photo du stade de l'équipe qui reçoit (rien sans photo ou dans un autre stade), couleurs des deux clubs
    pub(super) fn w_fond(&mut self, tu: i64) -> Result<()> {
        let b = self.boite(tu, vec![], &[])?;
        let fond = etendu(&mut self.o, b)?;
        let chez_lui = self.q_stade(fond, STADE_OPACITE)?;
        calque(&mut self.o, self.src, chez_lui, "", css! { "background-color" => VOILE }, &[])?;
        let force = (super::portail::FORCE_CLUB, 0.0);
        self.q_couleur_club(fond, "fixture.HomeTeam.ClubForObjectLookupData", GAUCHE_A_DROITE, force, css! { "left" => 0 })?;
        self.q_couleur_club(fond, "fixture.AwayTeam.ClubForObjectLookupData", DROITE_A_GAUCHE, force, css! { "right" => 0 })
    }

    /// logo | nom, puis ce qu'ajoute `suite` ; en miroir à l'extérieur
    pub(super) fn w_equipe(&mut self, parent: i64, chemin: &str, grandir: f64, suite: impl FnOnce(&mut Self, i64) -> Result<()>) -> Result<()> {
        let a_gauche = chemin == DOM;
        let css = css! { "flex-grow" => grandir, "flex-direction" => "row", "align-items" => "center" };
        let rm = self.remap(parent, &[("team", chemin, EQUIPE)], fus(souple(), css))?;
        if a_gauche {
            self.q_logo(rm, LOGO)?;
        }
        let css = if a_gauche { css! { "align-items" => "flex-start", "margin-left" => 18 } } else { css! { "align-items" => "flex-end", "margin-right" => 18 } };
        let c = self.colonne(rm, fus(souple(), css))?;
        let sens = if a_gauche { "middle-left" } else { "middle-right" };
        let css = css! { "max-width" => pct(100.0), "text-align" => sens, "font-size" => 32 };
        self.texte_lie("team.Name", c, &GROS_LIGNE, css)?;
        suite(self, c)?;
        if !a_gauche {
            self.q_logo(rm, LOGO)?;
        }
        Ok(())
    }

    pub(super) fn w_infos(&mut self, tu: i64) -> Result<i64> {
        let css = css! {
            "height" => INFOS, "flex-shrink" => 0, "flex-direction" => "row", "align-self" => "stretch",
            "background-color" => [0.0, 0.0, 0.0, 0.35],
        };
        self.boite(tu, css, &[])
    }

    /// une case de la ligne d'infos : libellé au-dessus ; rend la place de la valeur
    pub(super) fn w_case(&mut self, parent: i64, libelle: &str) -> Result<i64> {
        let mut css = css! { "justify-content" => "center", "padding-left" => 16, "padding-right" => 8, "overflow" => "hidden" };
        if !self.o.t.enfants(parent).is_empty() || typ(&self.o.t, parent) == "SIVisible" {
            css.extend(css! { "border-left-width" => 1, "border-color" => TUILE_LISERE });
        }
        let c = self.colonne(parent, fus(souple(), css))?;
        self.texte_fixe(libelle, c, &GRIS_LIGNE, vec![])?;
        self.rangee(c, css! { "align-items" => "center", "min-width" => 0 })
    }

    pub(super) fn w_competition(&mut self, lg: i64) -> Result<()> {
        let texte = self.tx("Compétition", "Competition");
        let c = self.w_case(lg, &texte)?;
        let maps = [("comp", "fixture.Competition", COMPETITION), ("primarytext", "fixture.Competition.Name", 0)];
        self.cellule(c, CELLULE_COMP.0, CELLULE_COMP.1, &maps, vec![])?;
        Ok(())
    }

    /// photo d'une personne (cellule de FM)
    pub(super) fn w_photo(&mut self, parent: i64, chemin: &str, cote: f64, css: Css) -> Result<()> {
        let taille = || css! { "width" => cote, "height" => cote };
        let ph = self.cellule(parent, PHOTO.0, PHOTO.1, &[("person", chemin, TYPE_PERSONNE)], fus(taille(), css))?;
        let c = *self.o.t.enfants(ph).last().ok_or_else(|| absent("photo"))?;
        self.style(c, taille())
    }
}
