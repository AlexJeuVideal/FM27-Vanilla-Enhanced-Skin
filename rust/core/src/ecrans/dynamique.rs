//! Effectif > Dynamique de groupe > Vue d'ensemble, version moderne : une seule tuile (« Soutien de l'entraîneur », toute
//! la largeur) dont le modèle porte la page entière ; même page dans les 3 tailles d'affichage. Cette tuile-là : la seule
//! que ni un message ni un autre écran de FM ne reprend (« Problèmes » est dans le message 541, page écrasée dedans).
//! Grille (ui-tileslayouts) : les autres tuiles sortent aussi de l'ensemble, sinon FM les replace tout seul.

use super::hierarchie::TYPE_RETOUR;
use super::*;
use crate::outils::{dynamique_vue_ensemble_appliquer, DYNAMIQUE_BUNDLE, DYNAMIQUE_COMPOSITIONS};

pub const VERSION: i64 = 6;
pub(crate) const ECART: f64 = 16.0;
/// %, cartes de gauche et de droite
const COTE: f64 = 28.0;
const BANDE: f64 = 104.0;
const ANNEAU: f64 = 170.0;
const ANNEAU_COACH: f64 = 210.0;
const PHOTO: f64 = 160.0;
const NIVEAU: f64 = 32.0;
/// partage de la hauteur entre les deux étages
const HAUT: i32 = 5;
const BAS: i32 = 4;
/// Grand, Moyen : (part du haut pour 2 en bas, anneaux), la place du texte agrandi
const GROS: [(i32, f64); 2] = [(3, 0.77), (3, 0.89)];
/// rangées de base de la tuile (FM : 9 en tout) ; elle grandit jusqu'en bas de l'écran
const BASE: i64 = 8;

const MODELE: &str = "SquadAtmosphereIssuesTableBlock_12x2";
const GUID: &str = "efddda61dd66afd409221e07acda322f";
const PREFIXE: &str = "UIPickerDynEnsemble";
const ETAGES: [&str; 2] = ["UIPickerDynEnsembleHaut", "UIPickerDynEnsembleBas"];
const ANNEAUX: &str = "UIPickerDynEnsembleAnneau";
const COMPOSITION_PETIT: &str = "SquadAtmosphereCardComposition-Small";
const ENSEMBLE: &str = "SquadAtmosphereCardTileSet";
/// tuile qui porte la page, et sa description
const TUILE: &str = "ManagerialSupport";
const DESCRIPTION: &str = "SquadTeamManagerialSupportBlockDescription";
/// « Problèmes » : son modèle 16x2 est MODELE (notre page), remplacé par celui de ses autres tailles
const DESCRIPTION_PROBLEMES: &str = "SquadAtmosphereIssuesTableBlockDescription";
/// tailles de notre page (FM prend la plus large qui rentre)
const TAILLES_PAGE: [(i64, i64); 4] = [(LARGEUR_MIN, BASE), (16, 2), (20, 3), (20, 4)];
const CONFIGS: &str = "<Configurations>k__BackingField";
const LARGEUR_MIN: i64 = 12;
const BLOC: &str = "SquadDynamicsBlock";
const CAPITAINES: &str = "SquadCaptainsTile_4x2";
const RANGS: &str = "SquadHierarchyTile_4x2";
const MORAL: &str = "SquadHappinessTile_4x2";
const CERCLES: &str = "SquadSocialGroupsTile_4x2";
const ECRANS: [(&str, &str, &str); 4] = [
    ("capitaines", CAPITAINES, "f60867965de3a7f4fbe75b641bee20af"),
    ("hierarchie", RANGS, "5c93feb8d01d89840a52ec0ef3d8cf5f"),
    super::hierarchie::ECRANS[0],
    super::hierarchie::ECRANS[1],
];
const LISTE_RANGS: [(&str, &str, &[&str]); 4] = [
    ("Leaders", "HierarchyTeamLeadersCount", &["game-concepts-team-leader_medium"]),
    ("Highly Influential", "HierarchyHighlyInfluentialCount", &["game-concepts-highly-influential_medium"]),
    ("Influential", "HierarchyInfluentialCount", &["game-concepts-influential_medium"]),
    ("Others", "HierarchyOtherCount", &["game-concepts-other_medium", "game-concepts-influential_medium"]),
];

impl P<'_> {
    fn d_trait(&mut self, parent: i64) -> Result<()> {
        let css = css! {
            "height" => 1, "background-color" => GRANDE_LISERE, "flex-shrink" => 0, "align-self" => "stretch",
            "margin-top" => 10, "margin-bottom" => 10,
        };
        self.boite(parent, css, &[])?;
        Ok(())
    }

    fn d_case(&mut self, rang: i64, trait_: bool) -> Result<i64> {
        let mut css = css! {
            "flex-direction" => "row", "align-items" => "center", "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0,
            "min-width" => 0, "padding-left" => 20, "padding-right" => 12, "overflow" => "hidden",
        };
        if trait_ {
            css.extend(css! { "border-left-width" => 1, "border-color" => GRANDE_LISERE });
        }
        self.boite(rang, css, &[])
    }

    /// rangée du haut : capitaines, rangs
    fn d_bande(&mut self, parent: i64) -> Result<()> {
        let css = css! { "flex-direction" => "row", "height" => BANDE, "flex-shrink" => 0, "padding" => 0, "margin-bottom" => ECART };
        let rang = self.carte(parent, css, "")?;
        for (i, (debug, chemin)) in [("Captain", "Team.Captain"), ("Vice Captain", "Team.ViceCaptain")].into_iter().enumerate() {
            let c = self.d_case(rang, i > 0)?;
            let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "min-width" => 0 };
            let rm = self.copier(CAPITAINES, chemin, c, css, |t, r| {
                typ(t, r) == "BindingRemapper"
                    && mappings(t, r).iter().any(|m| txt(m, "from") == "person" && va(m, &["to", "m_path"]).and_then(Value::as_str) == Some(chemin))
            })?;
            let nom = self.cherche(Some(rm), "nom du capitaine", |t, r| t.template_alias(r) == "PlayerNameCell")?;
            let colonne = self.o.t.parent_de(nom).and_then(|p| self.o.t.parent_de(p)).ok_or_else(|| absent("nom du capitaine"))?;
            let x = self.texte_de(AIGUILLAGE, debug, colonne, &["body-sm", "global-text-secondary"], css! { "margin-left" => 8 })?;
            self.o.t.deplacer(x, colonne, Some(0))?;
            let ev = self.ecran("capitaines")?;
            self.cliquable(c, "capitaines", ev)?;
        }
        for (debug, chemin, icone) in LISTE_RANGS {
            let c = self.d_case(rang, true)?;
            self.boite(c, css! { "flex-shrink" => 0, "margin-right" => 14 }, icone)?;
            let b = self.boite(c, css! { "flex-direction" => "column", "flex-shrink" => 1, "min-width" => 0 }, &[])?;
            self.texte_de(RANGS, debug, b, &["body-sm", "global-text-secondary", "content-ellipsis", "content-no-wrap"], vec![])?;
            self.texte_lie(&format!("Team.{chemin}"), b, &["thematic-sm", "global-text-primary"], css! { "font-size" => 28 })?;
            let ev = self.ecran("hierarchie")?;
            self.cliquable(c, "hierarchie", ev)?;
        }
        Ok(())
    }

    /// jauge ronde de FM (celle de cet écran), plus grande ; renvoie le cadre centré dedans
    fn d_anneau(&mut self, parent: i64, taille: f64) -> Result<i64> {
        let place = self.boite_en(parent, css! { "width" => taille, "height" => taille, "flex-shrink" => 0 }, &[], ANNEAUX, None)?;
        let b = self.boite(place, css! { "width" => taille, "height" => taille, "flex-shrink" => 0 }, &[])?;
        let g = self.nomme(BLOC, "RadialConstraint", b, css! { "width" => taille, "height" => taille, "margin-right" => 0 })?;
        for r in self.o.t.parcours(Some(g)) {
            if typ(&self.o.t, r) == "SIRadialGauge" {
                self.style(r, css! { "width" => taille, "height" => taille })?;
            }
        }
        let c = self.boite(b, fus(plein(), css! { "align-items" => "center", "justify-content" => "center" }), &[])?;
        sans_clic(&mut self.o.t, c);
        Ok(c)
    }

    /// niveau coloré par FM + flèche si ça a bougé, puis la phrase
    fn d_niveau(&mut self, parent: i64, centre: bool) -> Result<()> {
        let css = css! {
            "align-self" => if centre { "center" } else { "flex-start" }, "align-items" => "center", "max-width" => pct(100.0),
            "margin-top" => if centre { 8 } else { 0 },
        };
        let bas = self.rangee(parent, css)?;
        self.texte_de(PANNEAU, "Great", bas, &["thematic-sm", &classe("niveau")], css! { "font-size" => NIVEAU, "flex-shrink" => 1 })?;
        self.fleches(bas, css! { "flex-shrink" => 0, "margin-left" => 8 })?;
        let mut css = css! { "white-space" => "normal", "max-width" => pct(100.0), "margin-top" => 2, "flex-shrink" => 0 };
        if centre {
            css.extend(css! { "text-align" => "middle-center", "align-self" => "center" });
        }
        self.texte_lie("data.Description", parent, &["body-md", "global-text-secondary"], css)?;
        Ok(())
    }

    /// cohésion / soutien / vestiaire
    fn d_retour(&mut self, parent: i64, chemin: &str, css: Css, coach: bool) -> Result<()> {
        let css = fus(css! { "flex-direction" => "column", "min-width" => 0, "min-height" => 0 }, css);
        let rm = self.remap(parent, &[("data", chemin, TYPE_RETOUR)], css)?;
        let c = self.carte(rm, css! { "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0, "padding" => 18 }, "")?;
        self.texte_lie("data.Name", c, &STYLE_TITRE, css! { "font-size" => TITRE, "margin-bottom" => 8, "flex-shrink" => 0 })?;
        if coach {
            let rang = self.rangee(c, css! { "align-items" => "center" })?;
            let centre = self.d_anneau(rang, ANNEAU_COACH)?;
            let p = self.remap(centre, &[("binding", "Team.Manager", TYPE_PERSONNE)], vec![])?;
            let s = &self.src.s;
            let photo = premier(s, Some(self.src.btn), |r| typ(s, r) == "BindingRemapper").ok_or_else(|| absent("photo de l'entraîneur"))?;
            self.o.t.copier_usings(s, photo);
            let ph = self.o.t.cloner_externe(s, photo, p, None)?;
            self.o.t.set_classes(ph, vec![]);
            for k in self.o.t.enfants(ph) {
                self.style(k, css! { "width" => PHOTO, "height" => PHOTO, "border-radius" => PHOTO / 2.0, "overflow" => "hidden" })?;
            }
            let css = css! { "flex-direction" => "column", "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "margin-left" => 30 };
            let droite = self.boite(rang, css, &[])?;
            self.d_niveau(droite, false)?;
            let (s, r) = self.trouver(PANNEAU, "Support", |t, r| typ(t, r) == "SIText" && t.sd(r).is_some_and(|d| txt(d, "DebugDisplay") == "Support"))?;
            let r = s.t.parent_de(r).ok_or_else(|| absent("Support"))?;
            let b = self.greffer(&s, r, droite, css! { "align-self" => "stretch", "margin-top" => 10 })?;
            // son titre, déjà sur la carte
            if let Some(x) = self.o.t.enfants(b).into_iter().find(|k| typ(&self.o.t, *k) == "SIText") {
                self.o.t.retirer(x);
            }
            for k in self.o.t.enfants(b) {
                self.style(k, css! { "align-items" => "stretch", "margin-bottom" => 6 })?;
                let premier_ = *self.o.t.enfants(k).first().ok_or_else(|| absent("barres du soutien"))?;
                self.style(premier_, css! { "align-self" => "flex-start", "margin-bottom" => 2 })?;
            }
            self.barres(b)?;
        } else {
            let b = self.boite(c, css! { "align-self" => "center", "flex-shrink" => 0 }, &[])?;
            let centre = self.d_anneau(b, ANNEAU)?;
            let v = self.visage(centre, vec![])?;
            self.echelle(v, 2.2, 2.2)?;
            self.d_niveau(c, true)?;
        }
        self.d_trait(c)?;
        let css = css! { "margin-top" => 0, "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0 };
        self.nomme(BLOC, "StreamedObjectList_ProsAndCons", c, css)?;
        Ok(())
    }

    // ---------- bas
    fn d_problemes(&mut self, parent: i64) -> Result<()> {
        let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-height" => 0, "padding" => 18, "margin-bottom" => ECART };
        let c = self.carte(parent, css, "")?;
        self.titre_fm(c, MODELE, "Issues")?;
        let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0, "align-self" => "stretch" };
        self.nomme(MODELE, "PositionCheck", c, css)?;
        Ok(())
    }

    fn d_moral(&mut self, parent: i64) -> Result<()> {
        let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "padding" => 18, "margin-right" => ECART };
        let c = self.carte(parent, css, "")?;
        self.titre_fm(c, MORAL, "Happiness")?;
        let rang = self.rangee(c, css! { "align-items" => "center", "flex-grow" => 1, "padding-left" => 14 })?;
        let im = self.nomme(MORAL, "icon", rang, css! { "flex-shrink" => 0, "margin-right" => 34 })?;
        self.echelle(im, 2.2, 2.2)?;
        let b = self.boite(rang, css! { "flex-direction" => "column", "flex-shrink" => 0, "margin-right" => 40 }, &[])?;
        self.texte_de(MORAL, "6 Unhappy", b, &["heading-md", "global-text-primary"], vec![])?;
        self.texte_de(MORAL, "26 Squad Players", b, &["body-md", "global-text-secondary"], vec![])?;
        let v = self.copier("SquadAtmosphereTile_8x4", "joueurs préoccupés", rang, vec![], |t, r| typ(t, r) == "SIVisible")?;
        let liste = self.cherche(Some(v), "portraits des joueurs préoccupés", |t, r| typ(t, r) == "StreamedObjectList")?;
        self.o.t.deplacer(liste, v, None)?;
        for k in self.o.t.enfants(v) {
            if k != liste {
                self.o.t.retirer(k); // nombre et trait : déjà dans le texte à gauche
            }
        }
        self.style(v, css! { "flex-grow" => 1, "flex-shrink" => 1, "min-width" => 0 })?;
        let ev = self.ecran("problemes")?;
        self.cliquable(c, "problemes", ev)
    }

    fn d_cercles(&mut self, parent: i64) -> Result<()> {
        let c = self.carte(parent, css! { "width" => pct(COTE), "flex-shrink" => 0, "padding" => 18 }, "")?;
        self.texte_si(CERCLES, "titre", c, &STYLE_TITRE, css! { "font-size" => TITRE, "margin-bottom" => 6, "flex-shrink" => 0 }, |_| true)?;
        for nom in ["CoreGroupVisible", "SecondaryGroupAVisible", "SecondaryGroupBVisible", "OthersGroupVisible"] {
            self.nomme("SquadSocialGroupTileContent", nom, c, css! { "align-self" => "stretch", "margin-bottom" => 2 })?;
        }
        let ev = self.ecran("cercles")?;
        self.cliquable(c, "cercles", ev)
    }

    // ---------- assemblage
    fn d_construire(&mut self, nom: &str) -> Result<()> {
        let (bloc, contenu) = (self.du_nom(None, "Block")?, self.du_nom(None, "custom-contents")?);
        vider(&mut self.o.t, contenu);
        // la tuile n'a plus ni cadre ni fond : ce sont nos cartes
        self.o.t.set_classes(bloc, vec!["align-self-stretch-class".into(), "flex-grow-class".into()]);
        self.style(bloc, css! { "height" => pct(100.0), "padding" => 0, "border-width" => 0 })?;
        regles_effets(&mut self.o, bloc, "")?;
        regle_niveau(&mut self.o)?;
        regles_texte(&mut self.o, bloc)?;
        let (_, page, cases) = self.page_zoom_debut(contenu, nom)?;
        self.d_page(page)?;
        for (c, (part, k)) in self.page_zoom_fin(page, cases)?.into_iter().zip(GROS) {
            for (n, p) in [(ETAGES[0], part), (ETAGES[1], 2)] {
                let r = self.du_nom(Some(c), n)?;
                self.style(r, css! { "flex-grow" => p })?;
            }
            for (r, taille) in self.o.t.parcours(Some(c)).into_iter().filter(|r| self.o.t.nom(*r) == ANNEAUX).zip([ANNEAU, ANNEAU_COACH, ANNEAU]).collect::<Vec<_>>() {
                self.style(r, css! { "width" => taille * k, "height" => taille * k })?;
                let b = *self.o.t.enfants(r).first().ok_or_else(|| absent("anneau"))?;
                let decale = taille * (k - 1.0) / 2.0;
                self.style(b, css! { "position" => "absolute", "left" => decale, "top" => decale })?;
                self.echelle(b, k, k)?;
            }
        }
        for n in ["binding-expect", "custom-contents"] {
            let r = self.du_nom(None, n)?;
            self.etirer(r)?;
        }
        Ok(())
    }

    fn d_page(&mut self, p: i64) -> Result<()> {
        self.d_bande(p)?;
        let etage = |part: i32| css! { "flex-direction" => "row", "flex-shrink" => 1, "flex-basis" => 0, "min-height" => 0, "flex-grow" => part };
        let haut = self.boite_en(p, fus(etage(HAUT), css! { "margin-bottom" => ECART }), &[], ETAGES[0], None)?;
        let cote = || css! { "width" => pct(COTE), "flex-shrink" => 0 };
        self.d_retour(haut, "Team.MatchCohesionFeedback", cote(), false)?;
        let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "margin-left" => ECART, "margin-right" => ECART };
        self.d_retour(haut, "Team.ManagerialSupportFeedback", css, true)?;
        self.d_retour(haut, "Team.ClubAtmosphereFeedback", cote(), false)?;
        let bas = self.boite_en(p, etage(BAS), &[], ETAGES[1], None)?;
        let css = css! { "flex-direction" => "column", "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "min-height" => 0 };
        let droite = self.boite(bas, css, &[])?;
        self.d_problemes(droite)?;
        let rang = self.rangee(droite, vec![])?;
        self.d_moral(rang)?;
        self.d_cercles(rang)
    }

    /// la page, construite une fois (Petit) ; Grand et Moyen : la même, plus grande que la tuile puis réduite.
    /// Rend (aiguillage, page à remplir, ses deux autres cases) ; `page_zoom_fin` ensuite.
    pub(crate) fn page_zoom_debut(&mut self, parent: i64, nom: &str) -> Result<(i64, i64, [i64; 2])> {
        let sw = self.aiguillage(None, parent, nom)?;
        fixer_classes(&mut self.o.t, sw, &["flex-grow-class", "align-self-stretch-class"]);
        let mut case = || self.boite(sw, vec![], &["flex-grow-class"]);
        let (grand, moyen, petit) = (case()?, case()?, case()?);
        let page = self.copier(CAPITAINES, "entraîneur actuel", petit, vec![], |t, r| renvoie(t, r, Some("human"), None))?;
        vider(&mut self.o.t, page);
        fixer_classes(&mut self.o.t, page, &[]);
        Ok((sw, page, [grand, moyen]))
    }

    /// rend les copies Grand et Moyen ; texte courant agrandi (`regles_texte` à poser sur un parent)
    pub(crate) fn page_zoom_fin(&mut self, page: i64, cases: [i64; 2]) -> Result<Vec<i64>> {
        self.un_seul_mode(page)?;
        tailles_en_classes(&mut self.o, page)?;
        let mut copies = Vec::new();
        for (k, (z, case)) in ZOOM.into_iter().flatten().zip(cases).enumerate() {
            ajouter_classes(&mut self.o.t, case, &[classe_texte(k)]);
            let c = self.o.t.cloner(page, case, None)?;
            self.reduire(c, z, z, css! { "flex-direction" => "column" })?;
            self.echelle(c, z, z)?;
            copies.push(c);
        }
        self.reduire(page, 1.0, 1.0, css! { "flex-direction" => "column" })?;
        Ok(copies)
    }
}
// ------------------------------------------------------------------------------------------------- la grille de tuiles
pub const BUNDLES: &[&str] = &[DYNAMIQUE_BUNDLE];

pub(crate) fn loc(c: &Value, k: &str) -> i64 {
    va(c, &["m_location", k]).and_then(Value::as_i64).unwrap_or(0)
}

pub(crate) fn xy(x: i64, y: i64) -> Value {
    mapv(vec![("x", Value::Int(x)), ("y", Value::Int(y))])
}

pub(crate) fn pid_de(p: &Value) -> Option<i64> {
    p.get("m_PathID").and_then(Value::as_i64)
}

fn liste(v: &Value, k: &str) -> Vec<Value> {
    v.get(k).and_then(Value::as_list).map(<[Value]>::to_vec).unwrap_or_default()
}

/// une composition = cette tuile seule, sur toute la largeur ; tranches en option (replacées en bas sinon) vidées
pub(crate) fn une_tuile(tt: &mut Value, mut tuile: Value, id: &str, location: Option<(i64, i64)>, base: i64) {
    if let Some((large, _)) = location {
        for (k, v) in [("x", 0), ("y", 0), ("width", large), ("height", base)] {
            poser(&mut tuile, &["m_location", k], Value::Int(v));
        }
        tuile.set("m_minSize", xy(large, base));
        tuile.set("m_maxSize", xy(100, 100));
    } else {
        poser(&mut tuile, &["m_location", "height"], Value::Int(base));
        poser(&mut tuile, &["m_minSize", "y"], Value::Int(base));
    }
    tt.set("m_gridComponents", Value::List(vec![tuile]));
    if let Some(l) = tt.get_mut("m_placementBindings").and_then(Value::as_list_mut) {
        l.retain(|p| txt(p, "m_elementID") == id);
    }
    if let Some(Value::Map(m)) = tt.get_mut("m_optionalSlices") {
        for (_, v) in m.iter_mut() {
            if v.as_list().is_some_and(|l| l.first().is_some_and(|x| x.as_map().is_some())) {
                *v = Value::List(vec![]);
            }
        }
    }
}

/// écrit `neuf` si quelque chose change ; rend vrai si écrit
pub(crate) fn poser_si(a: &mut Atelier, pid: i64, neuf: Value) -> Result<bool> {
    if a.octets_pour(pid, &neuf)? == a.octets_pour(pid, &a.lire(pid)?)? {
        return Ok(false);
    }
    a.poser(pid, neuf);
    Ok(true)
}

pub(crate) fn origine<'a>(o: &'a [Option<Atelier>], i: usize) -> Result<&'a Atelier> {
    o.get(i).and_then(Option::as_ref).ok_or_else(|| absent("sauvegarde d'origine"))
}

fn compositions() -> Vec<&'static str> {
    DYNAMIQUE_COMPOSITIONS.iter().copied().chain([COMPOSITION_PETIT]).collect()
}

pub fn grille(a: &mut [Atelier], o: &[Option<Atelier>], retirer: bool, classique: bool) -> Result<Vec<String>> {
    let (a, orig) = (&mut a[0], origine(o, 0)?);
    let pid = |x: &Atelier, n: &str| x.par_nom(n).ok_or_else(|| absent(format!("grille de la Vue d'ensemble ({n})")));
    let mut n = 0;
    let compos = compositions();
    if retirer {
        let tt = a.lire(pid(a, compos[0])?)?;
        if liste(&tt, "m_gridComponents").len() != 1 {
            return Ok(vec![]); // pas la nôtre
        }
    }
    for c in &compos {
        let p = pid(a, c)?;
        let (mut tt, de_fm) = (a.lire(p)?, orig.lire(pid(orig, c)?)?);
        for k in ["m_gridComponents", "m_placementBindings", "m_optionalSlices"] {
            tt.set(k, de_fm.get(k).cloned().unwrap_or(Value::None));
        }
        if !retirer {
            let comps = liste(&tt, "m_gridComponents");
            let large = comps.iter().map(|c| loc(c, "x") + loc(c, "width")).max().unwrap_or(0);
            let tuile = comps.into_iter().find(|c| txt(c, "m_elementID") == TUILE);
            let (Some(tuile), true) = (tuile, large >= LARGEUR_MIN) else {
                return Err(Error(format!("{c} : disposition inattendue, rien enregistré")));
            };
            une_tuile(&mut tt, tuile, TUILE, Some((large, BASE)), BASE);
        }
        n += usize::from(poser_si(a, p, tt)?);
    }
    const ELEMENTS: &str = "m_gridElementDescriptions";
    let (p, garde) = (pid(a, ENSEMBLE)?, pid(orig, DESCRIPTION)?);
    let mut tt = a.lire(p)?;
    let de_fm = liste(&orig.lire(pid(orig, ENSEMBLE)?)?, ELEMENTS);
    let ajouts: Vec<Value> = liste(&tt, ELEMENTS).into_iter().filter(|x| !de_fm.contains(x)).collect(); // d'autres fonctions
    let mut neuf: Vec<Value> = de_fm.into_iter().filter(|x| retirer || pid_de(x) == Some(garde)).collect();
    neuf.extend(ajouts);
    tt.set(ELEMENTS, Value::List(neuf));
    n += usize::from(poser_si(a, p, tt)?);

    let guid = |c: &Value| va(c, &["AssetRef", "m_AssetGUID"]).and_then(Value::as_str).unwrap_or("").to_string();
    for d in [DESCRIPTION, DESCRIPTION_PROBLEMES] {
        let p = pid(a, d)?;
        let mut tt = a.lire(p)?;
        let mut configs = liste(&orig.lire(pid(orig, d)?)?, CONFIGS);
        if !retirer && d == DESCRIPTION {
            let patron = configs.first().cloned().ok_or_else(|| absent("configurations de la tuile"))?;
            for (x, y) in TAILLES_PAGE {
                let mut c = patron.clone();
                c.set("Size", xy(x, y));
                poser(&mut c, &["AssetRef", "m_AssetGUID"], Value::from(GUID));
                configs.push(c);
            }
        } else if !retirer {
            let autre = configs
                .iter()
                .find(|c| va(c, &["Size", "x"]).and_then(Value::as_i64) >= Some(LARGEUR_MIN) && guid(c) != GUID)
                .map(guid)
                .ok_or_else(|| absent("modèle large de « Problèmes »"))?;
            for c in configs.iter_mut().filter(|c| guid(c) == GUID) {
                poser(c, &["AssetRef", "m_AssetGUID"], Value::from(autre.as_str()));
            }
        }
        tt.set(CONFIGS, Value::List(configs));
        n += usize::from(poser_si(a, p, tt)?);
    }
    if retirer && classique {
        dynamique_vue_ensemble_appliquer(a)?;
    }
    Ok(if n > 0 { vec![format!("grille de la Vue d'ensemble : {n} objet(s)")] } else { vec![] })
}

// ------------------------------------------------------------------------------------------------- commandes
fn marque(t: &Modele) -> bool {
    a_prefixe(t, PREFIXE)
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let nom = c.version(PREFIXE, VERSION);
    if a_nom(&c.actuel(MODELE)?.t, &nom) {
        return Ok((true, vec!["Dynamique, Vue d'ensemble moderne : déjà posée".into()], vec![]));
    }
    let src = c.sources()?;
    let mut p = P { ecrans: &ECRANS, ..P::new(c.original(MODELE, &marque)?, &src, c, PREFIXE) };
    p.d_construire(&nom)?;
    let ecrits = ecrire(p.o, Some(&src))?;
    Ok((true, vec!["Dynamique, Vue d'ensemble moderne : posée".into()], ecrits))
}

pub fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    c.remettre(&[MODELE], &marque)
}
