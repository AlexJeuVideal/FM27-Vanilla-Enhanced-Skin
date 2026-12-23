//! Effectif > Prêts, version moderne : joueurs prêtés en cartes (liste en grille qui défile), clic sur une carte = sa fiche à
//! droite. Filtre, « Aucun joueur prêté », actions et rapport de prêt de FM gardés. Pas de version classique du skin :
//! « classique » = l'écran de FM.
//! Modèles : LoansPlayersBlock, et InternationalDutyPlayersSmallRow (modèle de FM cité par rien) qui devient la carte.

use super::*;

pub const VERSION: i64 = 9;
/// px gagnés en bas : Grand, Moyen, Petit
const BAS: [i32; 3] = [0, 48, 0];
/// bord de la tuile, mis dans chaque taille pour descendre avec elle
const CADRE_FM: [&str; 2] = ["siblock-padding", "siblock-border"];
const COLONNES: i64 = 2;
const LARGEUR_FICHE: f64 = 34.0;
const CARTE_HAUT: f64 = 236.0;
const CARTE_ECART: f64 = 8.0;
const CARTE_MARGE: f64 = 12.0;
const PHOTO: f64 = 72.0;
const NOM: f64 = 20.0;
const CHOISI_FOND: [f64; 4] = [1.0, 1.0, 1.0, 0.10];
const CHOISI_LISERE: [f64; 4] = [1.0, 1.0, 1.0, 0.75];

const BLOC: &str = "LoansPlayersBlock";
pub(crate) const RAPPORT: &str = "LoanPlayerReportBlock";
const RAPPORT2: &str = "LoanReportBlock";
const TEMPS: &str = "ActiveLoanPlayingTimeBlock";
const CARTE: &str = "InternationalDutyPlayersSmallRow";
const CARTE_GUID: &str = "62a76cc6ed3fd94448bb36f47719a884";
const PREFIXE: &str = "UIPickerPrets";
const CHOIX: &str = "selectedplayer";
const CLUB: i64 = 1145176067;
const COMPETITION: i64 = 1145176089;
const EQUIPE: i64 = 1145176088;
const ETOILES: i64 = 1398035015;
/// cellules de FM (celles du tableau des prêts) : modèle -> GUID
const CELLULES: [(&str, &str); 8] = [
    ("PlayerStatusFlagsForTeamWidget", "83feedbbc1c3be044896813ca9af7a93"),
    ("PlayerHappinessCell", "beff1ac88ec3f8f4590232b091c3ddd7"),
    ("RegularPlayerRatingCell", "2124be493160c2743ad554ad3a5c92c0"),
    ("StandardPlayerProgressGraphCell", "9c18bc29b0b01744cac4945cb5eeb64f"),
    ("PlayerLastFiveMatchesChartFormSmallCell", "145cc380d600c8547b7bc145460b78ca"),
    ("StarRangeCell", "c5fda52569f99184eba5ce172aedb8d7"),
    ("club-cell-medium", "184f03dc220b4e04db4c104c471e0489"),
    INFO_JOUEUR,
];
const GRIS: [&str; 2] = ["body-sm", "global-text-secondary"];
const FORT: [&str; 2] = ["body-md-strong", "global-text-primary"];

impl P<'_> {
    // ---------- briques
    /// modèle de cellule de FM inclus tel quel, avec les données que le tableau lui donnait
    fn p_cellule(&mut self, parent: i64, modele: &str, maps: &[(&str, &str, i64)], css: Css) -> Result<i64> {
        let guid = CELLULES.iter().find(|c| c.0 == modele).ok_or_else(|| absent(modele))?.1;
        self.cellule(parent, modele, guid, maps, css)
    }

    pub(crate) fn cellule(&mut self, parent: i64, modele: &str, guid: &str, maps: &[(&str, &str, i64)], css: Css) -> Result<i64> {
        let rm = self.remap(parent, maps, fus(css! { "flex-shrink" => 0 }, css))?;
        let (s, r) = self.trouver(RAPPORT, "cellule club", |t, r| t.template_alias(r) == "club-cell-medium")?;
        self.inclure(&s, r, rm, modele, guid)?;
        Ok(rm)
    }

    /// « i » de FM : aperçu du joueur au survol
    pub(super) fn p_info(&mut self, parent: i64) -> Result<i64> {
        self.p_cellule(parent, INFO_JOUEUR.0, &[("binding", "binding", TYPE_PERSONNE)], css! { "margin-right" => 4, "align-self" => "center" })
    }

    /// type de « Player.LoanReport » dans le modèle de FM
    fn p_type_rapport(&self) -> Result<i64> {
        let s = self.source(RAPPORT)?;
        let id = s
            .t
            .toutes_refs()
            .filter_map(|x| va(x, &["data", "Mappings"]).and_then(Value::as_list))
            .flatten()
            .find(|m| txt(m, "from") == "LoanReport")
            .and_then(|m| va(m, &["type", "id"]))
            .and_then(Value::as_i64);
        id.ok_or_else(|| absent(format!("{RAPPORT} : LoanReport")))
    }

    fn p_titre(&mut self, parent: i64, modele: &str, debug: &str) -> Result<i64> {
        self.texte_de(modele, debug, parent, &STYLE_TITRE, css! { "margin-bottom" => 8, "flex-shrink" => 0 })
    }

    /// valeur au-dessus, libellé de FM dessous
    fn p_chiffre(&mut self, parent: i64, modele: &str, debug: &str, chemin: &str, css: Css) -> Result<()> {
        let c = self.colonne(parent, fus(css! { "align-items" => "center", "flex-shrink" => 0 }, css))?;
        self.texte_lie(chemin, c, &FORT, css! { "font-size" => 18 })?;
        self.texte_de(modele, debug, c, &GRIS, vec![])?;
        Ok(())
    }

    pub(super) fn p_fiche_joueur(&self) -> Value {
        // cellule de la pyramide : fiche de « binding »
        self.src.s.sd(self.src.btn).and_then(|d| d.get("Events")).cloned().unwrap_or(Value::None)
    }

    fn p_choisir(&mut self, parent: i64) -> Result<i64> {
        let ev = copie_ev(&self.p_fiche_joueur(), "binding", CHOIX);
        bouton_plein(&mut self.o, self.src, parent, &format!("{PREFIXE}Choisir"), ev)
    }

    pub(super) fn p_laisser_passer(&mut self, r: i64) {
        if typ(&self.o.t, r) == "SIButton" || !self.o.t.template_alias(r).is_empty() {
            return;
        }
        sans_clic(&mut self.o.t, r);
        for k in self.o.t.enfants(r) {
            self.p_laisser_passer(k);
        }
    }

    /// barres des 5 derniers matchs (cellule du tableau)
    fn p_forme(&mut self, parent: i64, joueur: &str) -> Result<i64> {
        let liste = format!("{joueur}.lastfivematchesform.LastFiveMatchesList");
        let css = css! { "min-width" => 60, "height" => 34, "justify-content" => "center" };
        self.p_cellule(parent, "PlayerLastFiveMatchesChartFormSmallCell", &[("matchratinglist", &liste, 0), ("player", joueur, TYPE_PERSONNE)], css)
    }

    fn p_courbe(&mut self, parent: i64, chemin: &str, haut: i32) -> Result<i64> {
        let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "overflow" => "hidden", "height" => haut };
        self.p_cellule(parent, "StandardPlayerProgressGraphCell", &[("binding", chemin, 0)], css)
    }

    // ---------- la carte d'un joueur
    fn p_carte(&mut self, nom: &str) -> Result<()> {
        let racine = self.o.t.racine().ok_or_else(|| absent(CARTE))?;
        vider(&mut self.o.t, racine);
        let e = self.copier("PlayerNameCell", "paramètre binding", racine, vec![], |t, r| typ(t, r) == "BindingExpect")?;
        vider(&mut self.o.t, e);
        sd_set(&mut self.o.t, e, "name", Value::from(nom));
        sd_set(&mut self.o.t, e, "name_UxmlAttributeFlags", Value::Int(1));
        fixer_classes(&mut self.o.t, e, &[]);
        self.style(e, css! { "align-self" => "stretch", "flex-grow" => 1, "flex-shrink" => 0 })?;
        regles_effets(&mut self.o, e, "")?;
        let maps = [
            ("player", "binding", TYPE_PERSONNE),
            ("person", "binding", TYPE_PERSONNE),
            ("choisi", CHOIX, TYPE_PERSONNE),
            ("LoanReport", "binding.LoanReport", self.p_type_rapport()?),
        ];
        let c = self.remap(e, &maps, css! { "align-self" => "stretch", "flex-shrink" => 0 })?;
        let c = self.boite(c, vec![], &[&classe("carte"), FOND_TUILE])?;
        let css = css! {
            "flex-direction" => "column", "height" => CARTE_HAUT, "align-self" => "stretch", "flex-shrink" => 0,
            "padding" => CARTE_MARGE, "overflow" => "hidden", "border-width" => 1, "border-color" => CARTE_LISERE,
            "border-radius" => CARTE_ARRONDI,
        };
        self.style(c, fus(css, marges(CARTE_ECART)))?;
        let v = visible_direct(&mut self.o, self.src, c, CHOIX, false, "")?;
        etendu(&mut self.o, v)?;
        let v = visible_identique(&mut self.o, self.src, v, "binding.UniqueId", "choisi.UniqueId", "")?;
        etendu(&mut self.o, v)?;
        calque(&mut self.o, self.src, v, "", css! { "background-color" => CHOISI_FOND, "border-width" => 2, "border-color" => CHOISI_LISERE }, &[])?;
        calque(&mut self.o, self.src, c, "", css_survol(), &[&classe("voile")])?;
        let mut devant = Vec::new(); // cellules opaques au clic : un bouton à elles

        // photo | nom + statuts, âge + postes | humeur
        let ellipse = |base: [&'static str; 2]| [base[0], base[1], "content-ellipsis", "content-no-wrap"];
        let haut = self.rangee(c, css! { "align-items" => "center", "height" => PHOTO })?;
        let photo = self.boite(haut, css! { "width" => PHOTO, "height" => PHOTO, "flex-shrink" => 0, "margin-right" => 14 }, &[])?;
        devant.push(photo);
        self.nomme("PlayerPortraitCell", "Bg1", photo, css! { "width" => PHOTO, "height" => PHOTO })?;
        let col = self.colonne(haut, css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0 })?;
        let lg = self.rangee(col, css! { "align-items" => "center" })?;
        self.p_info(lg)?;
        self.texte_lie("binding.Name", lg, &ellipse(FORT), css! { "font-size" => NOM, "flex-shrink" => 1, "min-width" => 0, "margin-right" => 8 })?;
        devant.push(self.p_cellule(lg, "PlayerStatusFlagsForTeamWidget", &[("person", "binding", TYPE_PERSONNE), ("team", "team", EQUIPE)], vec![])?);
        let lg = self.rangee(col, css! { "align-items" => "center", "margin-top" => 4 })?;
        self.texte_octets(RAPPORT, "player.Age", lg, &GRIS, css! { "margin-right" => 10, "flex-shrink" => 0 })?;
        self.texte_lie("binding.PositionCombinedString", lg, &ellipse(GRIS), css! { "flex-shrink" => 1, "min-width" => 0 })?;
        let maps = [("level", "binding.LoanReport.LoanHappiness", 0), ("player", "binding", TYPE_PERSONNE)];
        devant.push(self.p_cellule(haut, "PlayerHappinessCell", &maps, css! { "margin-left" => 10 })?);

        // club | division
        let lg = self.rangee(c, css! { "align-items" => "center", "margin-top" => 10, "height" => 28 })?;
        let maps = [("club", "binding.club", CLUB), ("primarytext", "binding.club.Name", 0)];
        self.p_cellule(lg, "club-cell-medium", &maps, css! { "margin-right" => 14, "max-width" => pct(50.0) })?;
        let div = self.remap(lg, &[("comp", "binding.division", COMPETITION)], css! { "flex-shrink" => 1, "min-width" => 0 })?;
        self.texte_lie("comp.Name", div, &ellipse(GRIS), vec![])?;

        // chiffres | note | forme | progression
        let bas = self.rangee(c, css! { "align-items" => "center", "margin-top" => 10, "height" => 58 })?;
        for (debug, chemin) in [("Apps", "binding.loanappearances"), ("Goals", "binding.loangoals"), ("Assists", "binding.loanassists")] {
            self.p_chiffre(bas, "PlayerLoanReportTile_8x4", debug, chemin, css! { "min-width" => 64, "margin-right" => 8 })?;
        }
        let n = self.colonne(bas, css! { "align-items" => "center", "flex-shrink" => 0, "margin-right" => 14, "min-width" => 64 })?;
        devant.push(self.p_cellule(n, "RegularPlayerRatingCell", &[("binding", "binding.loanaveragerating", 0)], vec![])?);
        self.texte_de("PlayerLoanReportTile_8x4", "Avg. Rating", n, &GRIS, vec![])?;
        let n = self.colonne(bas, css! { "align-items" => "center", "flex-shrink" => 0, "margin-right" => 14, "min-width" => 70 })?;
        self.p_forme(n, "binding")?;
        self.texte_de(RAPPORT2, "Form", n, &GRIS, vec![])?;
        devant.push(self.p_courbe(bas, "binding.abilityprogresshistory", 52)?);

        // fin du prêt
        let lg = self.rangee(c, css! { "align-items" => "center", "margin-top" => 8 })?;
        self.texte_de(RAPPORT2, "Expires", lg, &GRIS, css! { "margin-right" => 6 })?;
        self.texte_octets(RAPPORT, "LoanReport.EndDate", lg, &["body-sm-strong", "global-text-primary"], vec![])?;

        // le clic : le bouton passe derrière le contenu, qui laisse passer la souris (le « i », le club et la forme
        // gardent la leur)
        for r in devant {
            self.p_choisir(r)?;
        }
        let b = self.p_choisir(c)?;
        let i = crate::hierarchie::index_de(&self.o.t, c, haut);
        self.o.t.deplacer(b, c, Some(i))?;
        for k in self.o.t.enfants(c).into_iter().skip(i + 1) {
            self.p_laisser_passer(k);
        }
        tailles_en_classes(&mut self.o, e) // règles : `p_ecran`, qui contient la carte
    }

    // ---------- l'écran
    /// aiguillage de FM sur la taille d'affichage : la page du Petit, réduite en Grand et en Moyen
    fn p_ecran(&mut self, nom: &str) -> Result<()> {
        let cadre = self.du_nom(None, "LoanPlayerContent")?;
        let parent = self.o.t.parent_de(cadre).ok_or_else(|| absent("écran des prêts"))?;
        let racine = self.o.t.racine().and_then(|r| self.o.t.enfants(r).first().copied()).ok_or_else(|| absent(BLOC))?;
        regles_effets(&mut self.o, racine, "")?;
        regles_texte(&mut self.o, racine)?;
        // l'aiguillage « 0 joueur / liste » de cet écran sert de patron
        let sw = self.aiguillage(Some(BLOC), parent, nom)?;
        let i = crate::hierarchie::index_de(&self.o.t, parent, cadre);
        self.o.t.deplacer(sw, parent, Some(i))?;
        if let Some(sd) = self.o.t.sd_mut(sw) {
            sd.set("name_UxmlAttributeFlags", Value::Int(1));
            sd.set("AlwaysInstantiate", Value::Int(0));
            poser(sd, &["Binding", "m_visualFunction", "m_target", "m_guid"], Value::from(""));
            poser(sd, &["Binding", "m_visualFunction", "m_inputs", "m_variable", "m_argumentBytes"], Value::List(vec![]));
        }
        fixer_classes(&mut self.o.t, sw, &["flex-grow-class"]);
        self.style(sw, css! { "min-height" => 0, "flex-shrink" => 1 })?;
        let zooms: Vec<f64> = ZOOM.into_iter().flatten().collect();
        let mut cases = Vec::new();
        for k in 0..zooms.len() {
            cases.push(self.boite(sw, vec![], &["flex-grow-class", classe_texte(k)])?);
        }
        self.o.t.deplacer(cadre, sw, None)?; // Petit, en dernier
        self.style(cadre, css! { "min-height" => 0, "flex-shrink" => 1 })?;
        let &[gauche, droite] = self.o.t.enfants(cadre).as_slice() else { return Err(absent("écran des prêts (forme inattendue)")) };
        self.p_liste(gauche)?;
        self.p_fiche(gauche, droite)?;
        self.un_seul_mode(cadre)?;
        tailles_en_classes(&mut self.o, cadre)?;
        for (z, case) in zooms.into_iter().zip(cases) {
            let c = self.o.t.cloner(cadre, case, None)?;
            self.reduire(c, z, z, vec![])?;
            self.echelle(c, z, z)?;
        }
        // le bord de la tuile (#Frame) entoure les 3 tailles : passé dans chacune, pour que le Moyen seul descende
        let fk = self.o.t.classes(parent);
        if CADRE_FM.iter().any(|k| !fk.iter().any(|c| c == k)) {
            return Err(absent(format!("{BLOC} : bord de la tuile")));
        }
        garder_classes(&mut self.o.t, parent, |k| !CADRE_FM.contains(&k));
        for (i, (case, px)) in self.o.t.enfants(sw).into_iter().zip(BAS).enumerate() {
            let mut css = css! { "min-height" => 0, "flex-shrink" => 1 };
            if px != 0 {
                css.extend(css! { "margin-bottom" => -px });
            }
            let bord = self.boite(sw, css, &["flex-grow-class", CADRE_FM[0], CADRE_FM[1]])?;
            self.o.t.deplacer(bord, sw, Some(i))?;
            self.o.t.deplacer(case, bord, None)?;
        }
        Ok(())
    }

    fn p_liste(&mut self, gauche: i64) -> Result<()> {
        self.style(gauche, css! { "min-height" => 0, "min-width" => 0 })?;
        let &[tete, corps] = self.o.t.enfants(gauche).as_slice() else { return Err(absent("liste des prêts (forme inattendue)")) };
        let vues = self.cherche(Some(tete), "vues du tableau", |t, r| t.template_alias(r) == "TableViewDropdown")?;
        if let Some(p) = self.o.t.parent_de(vues) {
            self.o.t.retirer(p); // plus de tableau
        }
        let css = css! { "margin-left" => CARTE_ECART, "margin-right" => CARTE_ECART, "margin-bottom" => 6, "flex-shrink" => 0 };
        self.style(tete, css)?;
        self.style(corps, css! { "min-height" => 0, "flex-shrink" => 1 })?;
        let table = self.cherche(Some(corps), "tableau des prêts", |t, r| typ(t, r) == "StreamedTable")?;
        let hote = self.o.t.parent_de(table).ok_or_else(|| absent("tableau des prêts"))?;
        let mut r = hote;
        while r != corps {
            // toute la chaîne laisse la zone défiler au lieu de s'allonger
            let css = css! { "min-height" => 0, "flex-shrink" => 1, "flex-grow" => 1, "flex-basis" => 0, "width" => pct(100.0) };
            self.style(r, css)?;
            r = self.o.t.parent_de(r).ok_or_else(|| absent("tableau des prêts"))?;
        }
        self.o.t.retirer(table);
        let z = self.copier("NationContent", "liste en grille", hote, vec![], |t, r| {
            typ(t, r) == "SIScrollView" && t.enfants(r).iter().any(|k| typ(t, *k) == "GridSelector")
        })?;
        regle_vide(&mut self.o.t, z);
        let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-height" => 0, "width" => pct(100.0) };
        self.style(z, css)?;
        let g = self.o.t.enfants(z).into_iter().find(|r| typ(&self.o.t, *r) == "GridSelector").ok_or_else(|| absent("liste en grille"))?;
        garder_classes(&mut self.o.t, g, |c| !c.starts_with("quick_start"));
        let sd = self.o.t.sd_mut(g).ok_or_else(|| absent("liste en grille"))?;
        sd.set("name", Value::from(format!("{PREFIXE}Liste")));
        let f = crate::staff::path_arg(sd.get("VisualFuncBinding").ok_or_else(|| absent("NationContent : source de la liste"))?, "playersList")?;
        if !va(&f, &["m_inputs", "m_variable", "m_argumentBytes"]).and_then(octets).is_some_and(|b| contient(&b, "playersList")) {
            return Err(absent("NationContent : source de la liste"));
        }
        sd.set("VisualFuncBinding", f);
        poser(sd, &["ItemTemplate", "m_AssetGUID"], Value::from(CARTE_GUID));
        poser(sd, &["SelectionValueBinding", "m_path"], Value::from(CHOIX));
        for (k, v) in [("ItemParamName", Value::from("binding")), ("Columns", Value::Int(COLONNES)), ("SelectedStyle", Value::from(format!("{PREFIXE}-choisi")))] {
            sd.set(k, v);
            let drapeau = format!("{k}_UxmlAttributeFlags");
            if sd.get(&drapeau).is_some() {
                sd.set(&drapeau, Value::Int(1));
            }
        }
        Ok(())
    }

    fn p_fiche(&mut self, gauche: i64, droite: i64) -> Result<()> {
        let modele = self.cherche(Some(droite), "rapport de prêt", |t, r| t.template_alias(r) == RAPPORT)?;
        self.sans_traits(droite);
        self.style(droite, css! { "width" => pct(LARGEUR_FICHE), "min-height" => 0, "margin-left" => CARTE_ECART })?;
        let hote = self.o.t.parent_de(modele).ok_or_else(|| absent("rapport de prêt"))?;
        regle_vide(&mut self.o.t, hote); // FM : 312 px au moins
        let mut r = hote;
        while r != droite {
            self.style(r, css! { "width" => pct(100.0), "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0 })?;
            r = self.o.t.parent_de(r).ok_or_else(|| absent("rapport de prêt"))?;
        }
        // le rapport de FM sans son contenu : mêmes paramètres, mêmes données (LoanReport, team…)
        let f = self.copier(RAPPORT, "rapport", hote, vec![], |t, r| typ(t, r) == "ComponentElement")?;
        self.o.t.retirer(modele);
        for k in self.o.t.enfants(f) {
            if !typ(&self.o.t, k).ends_with("Component") {
                self.o.t.retirer(k);
            }
        }
        self.style(f, css! { "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0, "width" => pct(100.0), "flex-direction" => "column" })?;
        let actions = self.du_nom(Some(gauche), "not-store")?;
        self.p_entete(f, actions)?;
        let z = self.defile(f, None)?;
        let rang = self.rangee(z, css! { "margin-bottom" => TUILE_ECART })?;
        self.p_contrat(rang)?;
        self.p_satisfaction(rang)?;
        self.p_temps(z)?;
        self.p_saison(z)?;
        self.p_forme5(z)
    }

    fn p_entete(&mut self, parent: i64, actions: i64) -> Result<()> {
        let tu = self.tuile(parent, vec![])?;
        let rm = self.remap(tu, &[("binding", "player", TYPE_PERSONNE)], css! { "align-self" => "stretch", "flex-shrink" => 0 })?;
        let rm = self.boite(rm, css! { "align-self" => "stretch" }, &[&classe("carte")])?;
        let lg = self.rangee(rm, css! { "align-items" => "center" })?;
        let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0 };
        let tete = self.nomme(RAPPORT, "VisualElement-Header", lg, css)?;
        let photo = self.cherche(Some(tete), "photo du joueur prêté", |t, r| t.template_alias(r) == "thumbnails-alt-person-picture")?;
        self.style(photo, css! { "width" => PHOTO, "height" => PHOTO })?;
        let col = self.colonne(lg, css! { "flex-shrink" => 0, "margin-left" => 10 })?;
        let l = [(self.tx("Niveau", "Ability"), "player.currentabilitystarrange"), (self.tx("Potentiel", "Potential"), "player.potentialabilitystarrange")];
        for (texte, chemin) in l {
            let x = self.rangee(col, css! { "align-items" => "center", "justify-content" => "space-between" })?;
            self.texte_fixe(&texte, x, &GRIS, css! { "margin-right" => 10 })?;
            self.p_cellule(x, "StarRangeCell", &[("starrating", chemin, ETOILES)], vec![])?;
        }
        calque(&mut self.o, self.src, rm, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
        // « i » avant le nom ; le bouton passe derrière, les cellules opaques au clic ont le leur
        let nom = self.cherche(Some(tete), "nom du joueur prêté", |t, r| renvoie(t, r, None, Some("player.Name")))?;
        let place = self.o.t.parent_de(nom).ok_or_else(|| absent("nom du joueur prêté"))?;
        let i = crate::hierarchie::index_de(&self.o.t, place, nom);
        let ligne = self.rangee(place, css! { "align-items" => "center" })?;
        self.o.t.deplacer(ligne, place, Some(i))?;
        self.p_info(ligne)?;
        self.o.t.deplacer(nom, ligne, None)?;
        self.style(nom, css! { "flex-shrink" => 1, "min-width" => 0 })?;
        let mut ouvrir: Vec<i64> = self.o.t.parent_de(photo).into_iter().chain([nom]).collect();
        ouvrir.extend(
            self.o.t.parcours(Some(lg)).into_iter().filter(|r| self.o.t.template_alias(*r) == "StarRangeCell").filter_map(|r| self.o.t.parent_de(r)),
        );
        let fiche = format!("{PREFIXE}Fiche");
        for r in ouvrir {
            let ev = self.p_fiche_joueur();
            bouton_plein(&mut self.o, self.src, r, &fiche, ev)?;
        }
        self.p_laisser_passer(lg);
        let ev = self.p_fiche_joueur();
        let b = bouton_plein(&mut self.o, self.src, rm, &fiche, ev)?;
        let i = crate::hierarchie::index_de(&self.o.t, rm, lg);
        self.o.t.deplacer(b, rm, Some(i))?;
        let bas = self.rangee(tu, css! { "align-items" => "center", "justify-content" => "space-between", "margin-top" => 10 })?;
        // bouton « Rapport de prêt » de FM, avec sa condition
        self.copier(RAPPORT, "bouton du rapport", bas, vec![], |t, r| {
            typ(t, r) == "SIVisible"
                && t.liaison(r, "Binding").as_deref() == Some("player.CanViewLoanReport")
                && t.enfants(r).iter().any(|k| t.template_alias(*k) == "embedded-button-text-leading-icon")
        })?;
        self.o.t.deplacer(actions, bas, None)?;
        for r in self.o.t.parcours(Some(actions)) {
            garder_classes(&mut self.o.t, r, |c| !c.starts_with("margin-top"));
        }
        Ok(())
    }

    fn p_demi(&mut self, parent: i64, gauche: bool) -> Result<i64> {
        let mut css = css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "margin-bottom" => 0 };
        if gauche {
            css.extend(css! { "margin-right" => TUILE_ECART });
        }
        self.tuile(parent, css)
    }

    fn p_contrat(&mut self, parent: i64) -> Result<()> {
        let tu = self.p_demi(parent, true)?;
        self.p_titre(tu, RAPPORT, "Loan Contract")?;
        let bloc = self.nomme(RAPPORT, "VisualElement-LoanContract", tu, vec![])?;
        // titre + bouton, déjà posés
        let t = &self.o.t;
        let x = t.enfants(bloc).into_iter().find(|k| t.nom(*k) == "Frame-1000003703").ok_or_else(|| absent("contrat de prêt"))?;
        self.o.t.retirer(x);
        let ev = self.ecran("contrat")?; // « person » = le joueur (liaisons du rapport de FM)
        self.cliquable(tu, "contrat", ev)
    }

    /// titre d'un morceau de FM, au style de nos tuiles
    fn p_titre_fm(&mut self, r: i64, css: Css) -> Result<()> {
        self.o.t.set_classes(r, STYLE_TITRE.iter().map(|c| c.to_string()).collect());
        regle_vide(&mut self.o.t, r);
        self.style(r, css)
    }

    fn p_satisfaction(&mut self, parent: i64) -> Result<()> {
        let tu = self.p_demi(parent, false)?;
        let n = self.copier(RAPPORT, "satisfaction", tu, vec![], |t, r| {
            typ(t, r) == "SIVisible" && t.parcours(Some(r)).iter().any(|k| t.nom(*k) == "text-Happiness")
        })?;
        regle_vide(&mut self.o.t, n); // FM : 18 px de haut imposés
        self.style(n, css! { "align-self" => "stretch", "width" => pct(100.0) })?;
        let titre = self.cherche(Some(n), "satisfaction", |t, r| typ(t, r) == "SIText")?;
        self.p_titre_fm(titre, css! { "margin-bottom" => 8, "flex-shrink" => 0 })
    }

    /// l'échelle de FM (convenu / réel) à gauche, légende et avis du joueur à droite ; seulement si FM laisse voir l'avis
    fn p_temps(&mut self, parent: i64) -> Result<()> {
        let v = self.si(parent, "player.CanViewHappinessInfo", false)?;
        self.style(v, css! { "align-self" => "stretch", "width" => pct(100.0), "flex-shrink" => 0 })?;
        let tu = self.tuile(v, vec![])?;
        let e = self.copier(TEMPS, "temps de jeu", tu, vec![], |t, r| typ(t, r) == "ComponentElement")?;
        fixer_classes(&mut self.o.t, e, &[]);
        self.style(e, css! { "align-self" => "stretch" })?;
        let rm = self.du_nom(Some(e), "remap")?;
        let &[titre, echelle, legende, trait_, avis] = self.o.t.enfants(rm).as_slice() else {
            return Err(absent("temps de jeu (forme inattendue)"));
        };
        self.o.t.retirer(trait_);
        self.p_titre_fm(titre, css! { "margin-bottom" => 8 })?;
        let rg = self.rangee(rm, vec![])?;
        self.o.t.deplacer(echelle, rg, None)?;
        self.style(echelle, css! { "width" => pct(46.0), "flex-shrink" => 0, "margin-right" => 14 })?;
        let col = self.colonne(rg, css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0 })?;
        for k in [legende, avis] {
            self.o.t.deplacer(k, col, None)?;
            regle_vide(&mut self.o.t, k);
            self.style(k, css! { "align-self" => "stretch", "margin-bottom" => 12, "flex-shrink" => 0 })?;
        }
        self.style(legende, css! { "flex-wrap" => "wrap" })?;
        for k in self.o.t.enfants(avis) {
            if typ(&self.o.t, k) == "SIVisible" {
                self.o.t.retirer(k); // club du prêt : déjà dans le contrat
            }
        }
        for x in self.o.t.parcours(Some(avis)) {
            if typ(&self.o.t, x) == "SIText" {
                self.style(x, css! { "white-space" => "normal", "flex-shrink" => 1, "min-width" => 0 })?;
                let p = self.o.t.parent_de(x).unwrap_or(avis);
                if p != avis {
                    // visage + avis : FM impose 280 px
                    self.style(p, css! { "width" => pct(100.0), "justify-content" => "flex-start" })?;
                }
            }
        }
        Ok(())
    }

    fn p_saison(&mut self, parent: i64) -> Result<()> {
        let tu = self.tuile(parent, vec![])?;
        let texte = self.tx("Saison en prêt", "Season on loan");
        self.texte_fixe(&texte, tu, &STYLE_TITRE, css! { "margin-bottom" => 8 })?;
        let rg = self.rangee(tu, css! { "margin-bottom" => 10, "align-items" => "center", "justify-content" => "space-around" })?;
        for (debug, chemin) in [("Appearances", "LoanAppearances"), ("Goals", "LoanGoals"), ("Assists", "LoanAssists")] {
            self.p_chiffre(rg, RAPPORT2, debug, &format!("LoanReport.{chemin}"), vec![])?;
        }
        let n = self.colonne(rg, css! { "align-items" => "center", "flex-shrink" => 0 })?;
        self.p_cellule(n, "RegularPlayerRatingCell", &[("binding", "LoanReport.LoanAverageRating", 0)], vec![])?;
        self.texte_de(RAPPORT2, "Average Rating", n, &GRIS, vec![])?;
        self.ligne(tu, RAPPORT2, "Most Used Position", "LoanReport.LoanMostUsedPositionRoleData.Position")?;
        self.ligne(tu, RAPPORT2, "Most Used Role", "LoanReport.LoanMostUsedPositionRoleData.Role")?;
        let texte = self.tx("Progression", "Progress");
        self.texte_fixe(&texte, tu, &GRIS, css! { "margin-top" => 8 })?;
        let rg = self.rangee(tu, vec![])?;
        self.p_courbe(rg, "player.abilityprogresshistory", 64)?;
        Ok(())
    }

    fn p_forme5(&mut self, parent: i64) -> Result<()> {
        let rm = self.copier(RAPPORT, "forme", parent, css! { "align-self" => "stretch", "flex-shrink" => 0 }, |t, r| {
            typ(t, r) == "BindingRemapper" && t.parcours(Some(r)).iter().any(|k| t.nom(*k) == "VisualElement-Form")
        })?;
        let bloc = self.du_nom(Some(rm), "VisualElement-Form")?;
        self.habiller(bloc, vec![])?;
        let titre = self.o.t.enfants(bloc).into_iter().find(|k| typ(&self.o.t, *k) == "SIText").ok_or_else(|| absent("forme"))?;
        self.p_titre_fm(titre, css! { "margin-bottom" => 8 })?;
        let lg = self.rangee(bloc, css! { "justify-content" => "center" })?;
        self.o.t.deplacer(lg, bloc, Some(1))?;
        self.p_forme(lg, "player")?;
        Ok(())
    }
}

// ------------------------------------------------------------------------------------------------- commandes
fn marque(t: &Modele) -> bool {
    a_prefixe(t, PREFIXE)
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let (ecran, carte) = (c.version(&format!("{PREFIXE}Ecran"), VERSION), c.version(&format!("{PREFIXE}Carte"), VERSION));
    if a_nom(&c.actuel(BLOC)?.t, &ecran) && a_nom(&c.actuel(CARTE)?.t, &carte) {
        return Ok((true, vec!["écran des prêts moderne : déjà posé".into()], vec![]));
    }
    let src = c.sources()?;
    let neuf = |m: &str| -> Result<P> {
        Ok(P { remap_de: Some(RAPPORT), ecrans: &super::hierarchie::ECRANS, ..P::new(c.original(m, &marque)?, &src, c, PREFIXE) })
    };
    let mut k = neuf(CARTE)?;
    k.p_carte(&carte)?;
    let mut p = neuf(BLOC)?;
    p.p_ecran(&ecran)?;
    let mut ecrits = ecrire(p.o, Some(&src))?;
    ecrits.extend(ecrire(k.o, Some(&src))?);
    Ok((true, vec!["écran des prêts moderne : posé".into()], ecrits))
}

pub fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    c.remettre(&[BLOC, CARTE], &marque)
}
