//! Club > Vue d'ensemble, version moderne (essai Python essai_club_ensemble v2), grande fenêtre seulement :
//!   [ club : stade, infos, maillots | Vision | Finances                 ]
//!   [ Staff | onze de légende | Infrastructures, Historique             ]
//!   [ infos, Transferts | Jeunes, Affiliations | Supporters, Rivales    ]
//! Construit par-dessus la page de club_vue_ensemble, refaite en mémoire : ses blocs sont copiés, clics de FM gardés.
//! Petite fenêtre : la page d'avant, telle quelle. Pas de SquadDynamicsTile_4x2 (tempérament : refusé par le joueur).

use super::histoire::{bords, souple, BLANC, BLANC_DOUX, ECART, FONDU, MARGE, VOILE};
use super::portail::{px, regle, GAUCHE_A_DROITE};
use super::prets::RAPPORT;
use super::*;
use crate::club_vue_ensemble as cve;

const VERSION: i64 = 3;
/// part de largeur des 3 colonnes, les mêmes dans les 3 rangées
const COLONNES: [f64; 3] = [38.0, 33.0, 29.0];
/// les 2 premières rangées se partagent la place
const RANGEES: [f64; 2] = [45.0, 55.0];
/// px, rangée du bas
const BAS: f64 = 176.0;
const MAILLOT: f64 = 64.0;
/// derrière le nom et les chiffres du stade
const BANDE_STADE: [f64; 4] = [0.0, 0.0, 0.0, 0.62];
const TRAIT: [f64; 4] = [1.0, 1.0, 1.0, 0.12];
const SURVOL: [f64; 4] = [1.0, 1.0, 1.0, 0.07];
const PREFIXE: &str = "UIPickerEnsembleClub";
const CL_GROUPE: &str = "uipicker-ensemble-club-v3";
const SITE_CLUB: (&str, &str) = ("ClubSiteTile_4x2", "0138dc731d8bd504d972f7a3168ce643");
const INFOS: [&[&str]; 2] = [&["year-founded-frame", "division-frame", "professional-status-frame"], &["nickname-frame", "region-frame"]];
const PARTS_INFOS: [f64; 3] = [30.0, 42.0, 28.0];
const MAILLOTS: [&str; 3] = ["HomeKitFrame", "AwayKitFrame", "ThirdKitVisible"];
const POLICE: i64 = 65537;
const BORD: i64 = 262148;

fn rien() -> Css {
    css! {
        "padding-left" => 0, "padding-right" => 0, "padding-top" => 0, "padding-bottom" => 0,
        "margin-left" => 0, "margin-right" => 0, "margin-top" => 0, "margin-bottom" => 0,
    }
}

fn etire() -> Css {
    fus(souple(), css! { "align-self" => "stretch" })
}

impl P<'_> {
    fn n_modele(&self, vieux: i64, alias: &str) -> Result<i64> {
        self.hi_sous(vieux, alias, |t, r| t.template_alias(r) == alias)
    }

    /// copie d'un bloc de la page d'avant
    fn n_reprend(&mut self, r: i64, parent: i64, css: Css) -> Result<i64> {
        let n = self.o.t.cloner(r, parent, None)?;
        self.style(n, css)?;
        Ok(n)
    }

    /// une part de la rangée ; sans marge intérieure, sinon les colonnes des 3 rangées ne sont plus alignées
    fn n_place(&mut self, parent: i64, part: f64, premier: bool) -> Result<i64> {
        let css = css! { "flex-grow" => part, "margin-left" => if premier { 0.0 } else { ECART } };
        self.colonne(parent, fus(souple(), css))
    }

    fn n_carte(&mut self, parent: i64, css: Css) -> Result<i64> {
        let base = css! { "margin-bottom" => 0, "padding" => MARGE, "overflow" => "hidden" };
        self.tuile(parent, fus(fus(souple(), base), css))
    }

    /// title-link de FM (souligné, doré) -> titre des tuiles, même texte, même clic, voile au survol
    fn n_lien(&mut self, racine: i64) -> Result<()> {
        let vieux = self.hi_sous(racine, "titre de FM", |t, r| t.template_alias(r) == "title-link")?;
        let (texte, ev) = self.c_donnees_lien(vieux)?;
        let ev = ev.ok_or_else(|| absent("clic d'un titre de FM"))?;
        let parent = self.o.t.parent_de(vieux).ok_or_else(|| absent("titre de FM"))?;
        let rang = self.o.t.enfants(parent).iter().position(|&k| k == vieux);
        let css = css! {
            "flex-shrink" => 0, "align-self" => "flex-start", "padding" => 4, "margin-bottom" => 4, "border-radius" => CARTE_ARRONDI,
        };
        let zone = self.boite_en(parent, css, &[&classe("carte")], "", rang)?;
        let x = self.texte(zone, &STYLE_TITRE, vec![])?;
        sd_set(&mut self.o.t, x, "TextBinding", texte);
        sd_set(&mut self.o.t, x, "TextBinding_UxmlAttributeFlags", Value::Int(1));
        calque(&mut self.o, self.src, zone, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
        bouton_plein(&mut self.o, self.src, zone, &format!("{PREFIXE}-titre"), ev)?;
        self.o.t.retirer(vieux);
        Ok(())
    }

    /// une carte, plusieurs tuiles de FM côte à côte (clic et survol de FM gardés)
    fn n_groupe(&mut self, vieux: i64, parent: i64, tuiles: &[(&str, f64)], css: Css) -> Result<()> {
        let tu = self.n_carte(parent, fus(css! { "flex-direction" => "row", "padding" => 0 }, css))?;
        ajouter_classes(&mut self.o.t, tu, &[CL_GROUPE]);
        for (i, (alias, part)) in tuiles.iter().enumerate() {
            if i > 0 {
                let css = css! {
                    "width" => 1, "flex-shrink" => 0, "align-self" => "stretch", "margin-top" => 10, "margin-bottom" => 10,
                    "background-color" => TRAIT,
                };
                self.boite(tu, css, &[])?;
            }
            let mut r = self.n_modele(vieux, alias)?;
            if let Some(p) = self.o.t.parent_de(r).filter(|&p| typ(&self.o.t, p) == "BindingRemapper") {
                r = p; // tuile qui attend teamcontainer
            }
            let css = css! { "flex-grow" => *part, "align-self" => "stretch", "overflow" => "hidden" };
            let c = self.colonne(tu, fus(souple(), css))?;
            self.n_reprend(r, c, vec![])?;
        }
        Ok(())
    }

    fn n_blanc(&mut self, racine: i64) -> Result<()> {
        for x in self.o.t.parcours(Some(racine)) {
            if typ(&self.o.t, x) == "SIText" {
                let doux = self.o.t.classes(x).iter().any(|c| c == "global-text-secondary");
                self.style(x, css! { "color" => if doux { BLANC_DOUX } else { BLANC }, "text-align" => "middle-left" })?;
            }
        }
        Ok(())
    }

    // ---------- la page
    fn n_page(&mut self, nom: &str) -> Result<()> {
        let page = self.cherche(None, cve::NOM_BASE, |t, r| t.nom(r).starts_with(cve::NOM_BASE))?;
        let vieux = self.o.t.parent_de(page).ok_or_else(|| absent("page du club"))?;
        let cadre = self.o.t.parent_de(vieux).ok_or_else(|| absent("page du club"))?;
        if self.o.t.enfants(cadre) != [vieux] {
            return Err(absent("forme de la page de club_vue_ensemble"));
        }
        let racine = self.hi_racine()?;
        regles_effets(&mut self.o, racine, "")?;
        let groupe = format!(".{CL_GROUPE}");
        for (cible, prop) in [
            (".layout-tile-interaction-button-background", (FOND_ID, vec![(4, Value::from([0.0, 0.0, 0.0, 0.0]))])),
            (".layout-tile-interaction-button:hover", (FOND_ID, vec![(4, Value::from(SURVOL))])),
            (".surfaces-card-tile-border", (BORD, vec![px(0.0)])),
        ] {
            regle(&mut self.o, &[(&groupe, false), (cible, false)], vec![prop], None, 1)?;
        }

        // petite fenêtre : la page d'avant ; grande : la nouvelle (enfant choisi par position, construit seulement si affiché)
        let fm = self.hi_sous(vieux, "aiguillage grande fenêtre", |t, r| {
            typ(t, r) == "BindableSwitchElement" && t.liaison(r, "Binding").as_deref() == Some(cve::GRANDE_FENETRE)
        })?;
        let sw = self.o.t.cloner_simple(fm, cadre, None)?;
        fixer_classes(&mut self.o.t, sw, &["flex-grow-class"]);
        regle_vide(&mut self.o.t, sw);
        self.hi_nommer(sw, &format!("{PREFIXE}Fenetre"));
        if self.o.t.sd(sw).is_some_and(|d| d.get("AlwaysInstantiate").is_some()) {
            sd_set(&mut self.o.t, sw, "AlwaysInstantiate", Value::Int(0));
        }
        self.style(sw, etire())?;
        let avant = self.boite(sw, etire(), &["flex-grow-class"])?;
        let neuf = self.boite(sw, etire(), &["flex-grow-class"])?;

        let tout = self.colonne(neuf, fus(etire(), css! { "overflow" => "hidden" }))?;
        self.hi_nommer(tout, nom);
        let mut rangs = [0; 2];
        for (r, h) in rangs.iter_mut().zip(RANGEES) {
            let css = css! { "flex-grow" => h, "flex-direction" => "row", "margin-bottom" => ECART };
            *r = self.boite(tout, fus(etire(), css), &[])?;
        }
        let [a, b] = rangs;
        let c = self.rangee(tout, css! { "height" => BAS })?;
        let [g, m, d] = COLONNES;

        let p = self.n_place(a, g, true)?;
        self.n_club(vieux, p)?;
        let p = self.n_place(a, m, false)?;
        self.n_vision(vieux, p)?;
        self.n_finances(vieux, a, d)?;
        let p = self.n_place(b, g, true)?;
        self.n_staff(vieux, p)?;
        let p = self.n_place(b, m, false)?;
        self.n_onze(vieux, p)?;
        let p = self.n_place(b, d, false)?;
        self.n_groupe(vieux, p, &[("ClubFacilitiesTile_4x2", 1.0)], css! { "margin-bottom" => ECART })?;
        self.n_groupe(vieux, p, &[("ClubHistoryTile_4x2", 1.0)], vec![])?;
        for (i, (part, tuiles)) in [
            (g, [("ClubInfoTile_4x2", 1.0), ("TransferHistory_4x2", 1.0)]),
            (m, [("YouthSetupTile_4x2", 1.0), ("ClubAffiliatesTile_4x2", 1.0)]),
            (d, [("ClubSupportersTile_4x2", 58.0), ("RivalsTile_2x2", 42.0)]),
        ]
        .into_iter()
        .enumerate()
        {
            let p = self.n_place(c, part, i == 0)?;
            self.n_groupe(vieux, p, &tuiles, vec![])?;
        }
        self.o.t.deplacer(vieux, avant, None)?;
        let zoom = self.hi_tailles(tout, &format!("{PREFIXE}Zoom"))?;
        self.style(zoom, etire())
    }

    /// photo du stade, couleur du club fondue ; en-tête, 5 infos, maillots, bande du stade ; « Site du club » en bouton
    fn n_club(&mut self, vieux: i64, parent: i64) -> Result<()> {
        let tu = self.n_carte(parent, css! { "padding" => 0 })?;
        let fm = self.hi_sous(vieux, "stade du club", |t, r| club::renvoi(t, r, "selectedstadium"))?;
        let rm = self.o.t.cloner_simple(fm, tu, None)?;
        fixer_classes(&mut self.o.t, rm, &[]);
        regle_vide(&mut self.o.t, rm);
        self.style(rm, fus(etire(), css! { "flex-direction" => "column" }))?;
        let stade = self.du_nom(Some(vieux), cve::STADE_PAGE)?;
        let de = |t: &Modele, ty: &str| t.enfants(stade).into_iter().filter(|&k| typ(t, k) == ty).collect::<Vec<_>>();
        let (images, textes) = (de(&self.o.t, "SIImage"), de(&self.o.t, "VisualElement"));
        let (3, &[haut, bas]) = (images.len(), textes.as_slice()) else { return Err(absent("photo du stade")) };
        for k in images {
            let n = self.n_reprend(k, rm, vec![])?;
            sans_clic(&mut self.o.t, n);
        }
        self.q_degrade(rm, "club.TitlebarBackgroundColour", GAUCHE_A_DROITE, FONDU, bords())?;
        calque(&mut self.o, self.src, rm, "", css! { "background-color" => [0.0, 0.0, 0.0, VOILE] }, &[])?;
        let css = css! { "flex-direction" => "column", "padding" => MARGE, "justify-content" => "space-between" };
        let corps = self.boite(rm, fus(etire(), css), &[])?;

        let tete = self.rangee(corps, css! { "align-items" => "flex-start" })?;
        let fiche = self.du_nom(Some(vieux), "ClubInfoHeaderFrame")?;
        let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "min-width" => 0, "margin-bottom" => 0 };
        let fiche = self.n_reprend(fiche, tete, css)?;
        self.n_blanc(fiche)?;
        let nom = self.du_nom(Some(fiche), "ClubInfoNameText")?;
        poser_classes(&mut self.o.t, nom, &["heading-xxl", "content-no-wrap", "content-ellipsis"]);
        self.style(nom, css! { "max-width" => pct(100.0) })?;
        let p = self.o.t.parent_de(nom).ok_or_else(|| absent("nom du club"))?;
        self.style(p, css! { "flex-shrink" => 1, "min-width" => 0 })?;
        let cote = self.colonne(tete, css! { "flex-shrink" => 0, "align-items" => "flex-end", "margin-left" => ECART })?;
        let css = css! {
            "flex-shrink" => 0, "padding" => 8, "border-radius" => CARTE_ARRONDI, "background-color" => [0.0, 0.0, 0.0, 0.45],
        };
        let b = self.boite(cote, css, &[])?;
        let texte = self.tx("Site du club", "Club site");
        self.texte_fixe(&texte, b, &["body-sm-strong"], css! { "color" => BLANC })?;
        self.q_bouton(b, b, "site-club", SITE_CLUB)?;
        let reputation = self.nomme(SITE_CLUB.0, "BottomFrame", cote, css! { "align-self" => "flex-end" })?;
        self.n_blanc(reputation)?;

        let pied = self.rangee(corps, css! { "align-items" => "flex-end" })?;
        let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0 };
        let infos = self.colonne(pied, css)?;
        for (i, noms) in INFOS.into_iter().enumerate() {
            let rang = self.rangee(infos, css! { "margin-top" => if i > 0 { 8 } else { 0 } })?;
            for (n, part) in noms.iter().zip(PARTS_INFOS) {
                let ligne = self.du_nom(Some(vieux), n)?;
                let css = css! { "flex-basis" => pct(part), "flex-grow" => 0, "margin-right" => 0 };
                let c = self.colonne(rang, fus(souple(), css))?;
                self.n_info(ligne, c)?;
            }
        }
        for n in MAILLOTS {
            let cadre = self.du_nom(Some(vieux), n)?;
            self.n_maillot(cadre, pied)?;
        }
        let rang = self.rangee(rm, css! { "align-items" => "center", "background-color" => BANDE_STADE })?;
        self.n_bande(rang, haut, bas)
    }

    /// maillot et son nom (domicile, extérieur, 3e : seulement s'il existe)
    fn n_maillot(&mut self, cadre: i64, mut parent: i64) -> Result<()> {
        if typ(&self.o.t, cadre) == "SIVisible" {
            parent = self.o.t.cloner_simple(cadre, parent, None)?;
            regle_vide(&mut self.o.t, parent);
            self.style(parent, css! { "flex-shrink" => 0 })?;
        }
        let c = self.colonne(parent, css! { "flex-shrink" => 0, "align-items" => "center", "margin-left" => 8 })?;
        let image = self.hi_sous(cadre, "maillot", |t, r| typ(t, r) == "SIImage")?;
        let css = css! { "width" => MAILLOT, "height" => MAILLOT, "min-width" => 0, "min-height" => 0, "flex-shrink" => 0 };
        self.n_reprend(image, c, css)?;
        let x = self.hi_sous(cadre, "nom du maillot", |t, r| typ(t, r) == "SIText")?;
        let x = self.n_reprend(x, c, vec![])?;
        fixer_classes(&mut self.o.t, x, &["body-sm"]);
        regle_vide(&mut self.o.t, x);
        self.style(x, css! { "color" => BLANC, "text-align" => "middle-center" })
    }

    /// ligne « libellé  valeur » de FM -> libellé au-dessus, valeur dessous, sur toute la largeur
    fn n_info(&mut self, ligne: i64, parent: i64) -> Result<()> {
        let manque = || absent("ligne d'infos du club");
        let k = self.n_reprend(ligne, parent, vec![])?;
        regle_vide(&mut self.o.t, k);
        self.style(k, css! { "align-self" => "stretch", "min-width" => 0 })?;
        let enfants = self.o.t.enfants(k);
        // année de fondation : un niveau de plus
        let paire = if enfants.len() >= 2 { k } else { *enfants.first().ok_or_else(manque)? };
        for x in if k == paire { vec![k] } else { vec![k, paire] } {
            fixer_classes(&mut self.o.t, x, &[]);
            let css = css! { "flex-direction" => "column", "align-items" => "stretch", "min-width" => 0 };
            self.sans_regle(x, css)?;
        }
        let parts = self.o.t.enfants(paire);
        for &x in &parts {
            fixer_classes(&mut self.o.t, x, &[]);
            self.sans_regle(x, css! { "min-width" => 0, "align-items" => "stretch" })?;
        }
        for x in self.o.t.parcours(Some(k)) {
            if typ(&self.o.t, x) == "SIImage" {
                self.o.t.retirer(x); // logo de la division : déjà dans les infos du bas
            }
        }
        for x in self.o.t.parcours(Some(k)) {
            if self.o.t.classes(x).iter().any(|c| c == "regular-horizontal-container-center-all") {
                fixer_classes(&mut self.o.t, x, &[]);
            }
        }
        self.n_blanc(k)?;
        for x in self.o.t.parcours(Some(*parts.get(1).ok_or_else(manque)?)) {
            if typ(&self.o.t, x) == "SIText" {
                poser_classes(&mut self.o.t, x, &["body-sm-strong", "content-no-wrap", "content-ellipsis"]);
            }
        }
        Ok(())
    }

    /// nom du stade (lien de FM) et ville | capacité | année de construction, sortis de la photo
    fn n_bande(&mut self, rang: i64, haut: i64, bas: i64) -> Result<()> {
        self.style(rang, css! { "padding-left" => MARGE, "padding-right" => MARGE, "padding-top" => 6, "padding-bottom" => 6 })?;
        let h = self.n_reprend(haut, rang, vec![])?;
        self.sans_regle(h, fus(souple(), css! { "align-items" => "flex-start" }))?;
        for ligne in self.o.t.enfants(h) {
            self.style(ligne, fus(rien(), css! { "justify-content" => "flex-start" }))?;
        }
        let b = self.n_reprend(bas, rang, vec![])?;
        self.sans_regle(b, css! { "flex-direction" => "row", "flex-shrink" => 0 })?;
        for k in self.o.t.enfants(b) {
            if !self.o.t.template_alias(k).is_empty() {
                self.o.t.retirer(k);
            }
        }
        for case in self.o.t.enfants(b) {
            self.sans_regle(case, css! { "align-items" => "flex-start", "margin-left" => 24, "flex-shrink" => 0 })?;
            for k in self.o.t.enfants(case).into_iter().skip(1) {
                self.style(k, fus(rien(), css! { "justify-content" => "flex-start" }))?;
            }
        }
        self.n_blanc(rang)?;
        for x in self.o.t.parcours(Some(rang)) {
            if typ(&self.o.t, x) != "SIText" {
                continue;
            }
            // 26 px (nom), 18 px (chiffres) sur l'ancienne photo
            let taille = regle_de(&self.o, x)?.iter().rev().find(|p| p.0 == POLICE).and_then(|p| p.2.first()?.1.get("value")?.as_f64());
            if let Some(v) = taille.filter(|v| *v > 0.0) {
                self.style(x, css! { "font-size" => if v > 20.0 { 18 } else { 14 } })?;
            }
        }
        Ok(())
    }

    fn n_enfant(&self, parent: i64, quoi: &str) -> Result<i64> {
        self.o.t.enfants(parent).into_iter().find(|&k| typ(&self.o.t, k) == quoi).ok_or_else(|| absent(format!("bloc {quoi} de la page du club")))
    }

    fn n_vision(&mut self, vieux: i64, parent: i64) -> Result<()> {
        let bloc = self.n_enfant(self.du_nom(Some(vieux), "Large")?, "VisualElement")?;
        let tu = self.n_carte(parent, vec![])?;
        let r = self.n_reprend(bloc, tu, fus(souple(), css! { "height" => pct(100.0) }))?;
        self.n_lien(r)?;
        let x = self.du_nom(Some(r), "TabsContent")?;
        self.style(x, css! { "margin-top" => 8 })
    }

    /// rien (et la place aux voisins) quand FM cache les finances (club d'un autre)
    fn n_finances(&mut self, vieux: i64, rang: i64, part: f64) -> Result<()> {
        let fm = self.n_enfant(self.du_nom(Some(vieux), "Large")?, "SIVisible")?;
        let bloc = self.n_enfant(fm, "VisualElement")?;
        let chemin = self.o.t.liaison(fm, "Binding").ok_or_else(|| absent("droit de voir les finances"))?;
        let v = self.hi_si(rang, &chemin, false, fus(souple(), css! { "flex-grow" => part, "margin-left" => ECART }))?;
        let tu = self.n_carte(v, vec![])?;
        let r = self.n_reprend(bloc, tu, fus(fus(souple(), rien()), css! { "align-self" => "stretch" }))?;
        self.n_lien(r)?;
        for x in self.o.t.enfants(r).into_iter().skip(1) {
            self.style(x, fus(souple(), rien()))?;
            let k = *self.o.t.enfants(x).first().ok_or_else(|| absent("finances"))?;
            self.style(k, css! { "margin-bottom" => 8 })?;
        }
        Ok(())
    }

    /// titre, « club, tout le staff » sur une ligne sans le blason (déjà dans la carte du club), filtre, tableau
    fn n_staff(&mut self, vieux: i64, parent: i64) -> Result<()> {
        let bloc = self.hi_sous(vieux, "staff", |t, r| t.classes(r).iter().any(|c| c == "club-screen-staff"))?;
        let tu = self.n_carte(parent, vec![])?;
        let r = self.n_reprend(bloc, tu, vec![])?;
        fixer_classes(&mut self.o.t, r, &["align-self-stretch"]); // .club-screen-staff : 50 % de large
        self.sans_regle(r, fus(souple(), css! { "align-items" => "flex-start" }))?;
        self.n_lien(r)?;
        let equipe = self.du_nom(Some(r), "TeamBlock")?;
        self.style(equipe, css! { "height" => 28, "align-items" => "center" })?;
        let blason = self.n_modele(equipe, "TeamIcon32px")?;
        self.o.t.retirer(blason);
        let nom = self.du_nom(Some(equipe), "TeamName")?;
        let noms = self.o.t.parent_de(nom).ok_or_else(|| absent("#TeamName"))?;
        self.style(noms, css! { "flex-direction" => "row", "align-items" => "center", "margin-top" => 0, "margin-left" => 4 })?;
        self.style(nom, css! { "margin-right" => 8 })
    }

    fn n_onze(&mut self, vieux: i64, parent: i64) -> Result<()> {
        let tu = self.n_carte(parent, vec![])?;
        let b = self.boite(tu, css! { "flex-shrink" => 0, "padding" => 4, "margin-bottom" => 4 }, &[])?;
        let texte = self.tx("Onze de légende", "Legends XI");
        self.texte_fixe(&texte, b, &STYLE_TITRE, vec![])?;
        let r = self.du_nom(Some(vieux), &format!("{}Onze", cve::PREFIXE))?;
        let r = self.n_reprend(r, tu, vec![])?;
        self.sans_regle(r, etire())?; // hauteurs fixes de la page d'avant
        let x = self.du_nom(Some(r), "main-content-frame")?;
        self.style(x, css! { "border-width" => 0, "padding" => 0 }) // cadre dans le cadre
    }
}

fn marque(t: &Modele) -> bool {
    a_prefixe(t, PREFIXE)
}

/// la page de club_vue_ensemble, refaite en mémoire (mêmes textes que `action_club_vue_ensemble`)
fn classique(c: &Contexte) -> Result<Ouvert> {
    cve::construite(c.l, &cve::Textes { suffixe: c.suffixe.clone(), titre_onze: (c.tx)("Onze de légende", "Legends XI") })
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let nom = c.version(PREFIXE, VERSION);
    if a_nom(&c.actuel(cve::MODELE)?.t, &nom) {
        return Ok((true, vec!["Vue d'ensemble du club moderne : déjà posée".into()], vec![]));
    }
    let o = classique(c)?;
    if !a_nom(&o.t, cve::STADE_PAGE) {
        let (ok, mut msgs, ecrits) = retirer(c, true)?;
        msgs.push("Vue d'ensemble du club moderne : pas posée, il lui faut « Page du club »".into());
        return Ok((ok, msgs, ecrits));
    }
    let src = c.sources()?;
    let mut p = P { remap_de: Some(RAPPORT), ..P::new(o, &src, c, PREFIXE) };
    p.n_page(&nom)?;
    Ok((true, vec!["Vue d'ensemble du club moderne : posée".into()], ecrire(p.o, Some(&src))?))
}

/// classique : la page de club_vue_ensemble ; sinon celle de FM
pub fn retirer(c: &Contexte, avec_classique: bool) -> Result<Pose> {
    if !marque(&c.actuel(cve::MODELE)?.t) {
        return Ok((true, vec![], vec![]));
    }
    let o = if avec_classique { classique(c)? } else { c.original(cve::MODELE, &marque)? };
    Ok((true, vec!["Vue d'ensemble du club : page d'avant remise".into()], ecrire(o, None)?))
}
