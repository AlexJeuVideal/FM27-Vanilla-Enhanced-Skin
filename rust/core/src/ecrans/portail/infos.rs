//! Portail, bas du bloc central : actualités, classement et « Statistiques » (les 10 stats de FM en sélecteur).
//! Les morceaux de FM sont DÉPLACÉS : q_actus, q_stats et q_competition avant de retirer le contenu d'origine.
//! q_stats emporte les aiguillages de FM : sélection nationale = sa liste, sans club = #Unemployed, dans une tuile.

use super::rencontre::texte_inclus;
use super::*;

/// modèle de FM cité par rien : une ligne du sélecteur
pub(super) const LIGNE: (&str, &str) = ("ClubStaffCard", "67a79e8cd62ba9c4cbc5a67fdcace7a9");
/// la ligne « stat + joueur » de FM : paramètres, passerelles et « - » repris d'elle
const STAT: &str = "RecordLinePerson";
const GRANDE_ACTU: &str = "NewsItemPortalWidget_Large";
const ACTUS: &str = "uipicker-portail-actus-v1";
const LIEN: &str = "uipicker-portail-lien-v1";
const MARGE: f64 = 12.0;
const ECART: f64 = 8.0;
/// px, titre d'une tuile et marge dessous
const HAUT_ENTETE: f64 = 32.0;
/// contenu d'une ligne du sélecteur ; la ligne s'étire jusqu'à LIGNE_MAX
pub(super) const HAUT_LIGNE: f64 = 38.0;
/// option « texte plus grand » : au moins ça (photo de 34 px entière)
const LIGNE_LISIBLE: f64 = 34.0;
pub(super) const LIGNE_MAX: f64 = 72.0;
pub(super) const PHOTO: f64 = 34.0;
/// %, largeur du panneau de gauche
pub(super) const PART_UNE: f64 = 42.0;
/// px, à gauche d'une ligne : le « i » de FM, hors du bouton (qui prendrait la souris)
const PLACE_I: f64 = 32.0;
/// n° de la stat choisie (0 = la première)
const VAR_STAT: &str = "uipickerstatenvue";
pub(crate) const NOMBRES: [&str; 10] = ["Zero", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine"];
/// px, px, % de la grande actu ; elle cède la place à la liste (Grand)
const HAUT_ACTU: (f64, f64, f64) = (230.0, 130.0, 58.0);
/// px (88 chez FM, image de 64)
const HAUT_LIGNE_ACTU: f64 = 72.0;
const GRIS_LIEN: [f64; 4] = [1.0, 1.0, 1.0, 0.60];
const SOUS_CASE: [f64; 4] = [1.0, 1.0, 1.0, 0.05];

fn aiguillage(t: &Modele, r: i64, chemin: &str) -> bool {
    typ(t, r) == "BindableSwitchElement"
        && t.sd(r).and_then(|d| va(d, &["Binding", "m_direct", "Path", "m_path"])).and_then(Value::as_str).is_some_and(|p| p.eq_ignore_ascii_case(chemin))
}

impl P<'_> {
    fn q_tuile(&mut self, parent: i64, nom: &str) -> Result<i64> {
        let tu = self.tuile(parent, fus(souple(), css! { "margin-bottom" => 0, "padding" => MARGE, "overflow" => "hidden" }))?;
        nommer(&mut self.o.t, tu, &format!("{PREFIXE}Infos-{nom}"));
        Ok(tu)
    }

    /// (rangée, place du titre à gauche)
    fn q_entete(&mut self, tu: i64) -> Result<(i64, i64)> {
        let css = css! {
            "align-items" => "center", "justify-content" => "space-between", "min-height" => 24, "margin-bottom" => HAUT_ENTETE - 24.0,
        };
        let lg = self.rangee(tu, css)?;
        let b = self.boite(lg, css! { "flex-shrink" => 0 }, &[])?;
        Ok((lg, b))
    }

    /// « title-link » de FM (clic gardé) : gris et petit ; texte : à la place du sien
    pub(super) fn q_lien_discret(&mut self, r: i64, texte: Option<&str>) -> Result<()> {
        let p = self.o.t.parent_de(r).ok_or_else(|| absent("lien"))?;
        let i = crate::hierarchie::index_de(&self.o.t, p, r);
        let css = css! { "flex-shrink" => 1, "min-width" => 0, "justify-content" => "center", "margin-left" => 8 };
        let b = self.boite_en(p, css, &[LIEN], "", Some(i))?;
        self.o.t.deplacer(r, b, None)?;
        for k in self.o.t.parcours(Some(r)) {
            if self.o.t.template_alias(k) == "title-link" {
                sans_marges(&mut self.o.t, k);
                if let Some(x) = texte {
                    texte_inclus(&mut self.o.t, k, x);
                }
            }
        }
        brancher_feuille(&mut self.o, b);
        let props = vec![(COULEUR, vec![(4, Value::from(GRIS_LIEN))]), (65537, vec![px(12.0)])];
        regle(&mut self.o, &[(&format!(".{LIEN}"), false), (".title-link-primary-text", false)], props, None, 0)
    }

    // ---------- actualités
    pub(super) fn q_actus(&mut self, parent: i64) -> Result<()> {
        let parties = || absent(format!("{BLOC} : aiguillages des actualités"));
        let autres = self.du_nom(None, "OtherNewsRemap")?;
        let dedans = self.o.t.parent_de(autres).ok_or_else(parties)?;
        let dehors = self.o.t.parent_de(dedans).ok_or_else(parties)?;
        let premier = |t: &Modele, r: i64| t.enfants(r).first().copied().filter(|k| aiguillage(t, *k, "human.HumanOptedInToTransferDeadlineDay"));
        let liens = premier(&self.o.t, dehors).ok_or_else(parties)?;
        let grandes = premier(&self.o.t, dedans).ok_or_else(parties)?;
        let tu = self.q_tuile(parent, "Actus")?;
        ajouter_classes(&mut self.o.t, tu, &[ACTUS]);
        let tete = self.q_entete(tu)?.0;
        self.o.t.deplacer(liens, tete, None)?;
        let texte = self.tx("Tout voir", "See all");
        self.q_lien_discret(liens, Some(&texte))?;

        self.o.t.deplacer(grandes, tu, None)?;
        poser_classes(&mut self.o.t, grandes, &[]);
        let css = css! {
            "align-self" => "stretch", "flex-direction" => "column", "flex-grow" => 0, "flex-shrink" => 1,
            "flex-basis" => HAUT_ACTU.0, "min-height" => HAUT_ACTU.1, "margin-bottom" => ECART,
        };
        self.style(grandes, css)?;
        for rm in self.o.t.enfants(grandes) {
            poser_classes(&mut self.o.t, rm, &[]);
            self.style(rm, pleine())?;
            vider(&mut self.o.t, rm);
            self.q_grande_actu(rm)?;
        }

        self.o.t.deplacer(autres, tu, None)?;
        poser_classes(&mut self.o.t, autres, &[]);
        self.style(autres, pleine())?;
        for nom in ["StoriesList", "TransferStoriesList"] {
            let r = self.du_nom(None, nom)?;
            mettre(&mut self.o.t, r, "AlternateRows", Value::Int(1));
        }
        // lignes de FM plus basses, sans trait (NewsItemStoriesListItem sert ailleurs : règles limitées à notre tuile)
        brancher_feuille(&mut self.o, tu);
        let nous = format!(".{ACTUS}");
        let ligne = [(nous.as_str(), false), (".news-item-stories-list-item", false)];
        regle(&mut self.o, &ligne, vec![(131087, vec![px(HAUT_LIGNE_ACTU)])], None, 0)?;
        const CACHE: i64 = 6;
        let trait_ = [ligne[0], ligne[1], (".margin-vertical-global-gap-regular", true)];
        regle(&mut self.o, &trait_, vec![(131081, vec![(1, Value::Int(CACHE))])], None, 0)?;
        let marges = [131098, 131099, 131100, 131101].map(|p| (p, vec![px(4.0)])).to_vec();
        regle(&mut self.o, &[ligne[0], ligne[1], ("#headlineContent", false)], marges, None, 0)?;
        self.o.t.retirer(dehors);
        Ok(())
    }

    /// actu de NewsTileStatic_4x4 (`newsitem`) sans sa tuile : image en haut, titre et texte dessous ; clic de FM
    fn q_grande_actu(&mut self, parent: i64) -> Result<()> {
        let choix = self.copier("NewsTileStatic_4x4", "aiguillage", parent, vec![], |t, r| typ(t, r) == "BindableSwitchElement")?;
        poser_classes(&mut self.o.t, choix, &[]);
        self.style(choix, pleine())?;
        let parties = || absent(format!("{GRANDE_ACTU} : parties de l'actu"));
        // 0 : il y a une actu ; 1 : « pas d'actu »
        let cas = self.o.t.enfants(choix);
        let vide = cas.get(1).copied().ok_or_else(parties)?;
        let texte = self.q_sous(vide, "texte sans actu", |t, r| typ(t, r) == "SIText")?;
        poser_classes(&mut self.o.t, texte, &GRIS);
        self.o.t.deplacer(texte, choix, None)?;
        for k in &cas[..2] {
            self.o.t.retirer(*k);
        }
        let b = self.copier(GRANDE_ACTU, "grande actu", choix, vec![], |t, r| typ(t, r) == "SIButton")?;
        self.o.t.deplacer(b, choix, Some(0))?;
        let css = css! { "border-radius" => CARTE_ARRONDI, "overflow" => "hidden", "background-color" => SOUS_CASE };
        self.style(b, fus(pleine(), css))?;
        let corps = self.o.t.enfants(b).first().copied().ok_or_else(parties)?;
        let &[image, sujet, _, textes] = self.o.t.enfants(corps).as_slice() else { return Err(parties()) };
        if self.o.t.nom(sujet) != "DynamicNewsForegroundContent" {
            return Err(parties());
        }
        self.style(image, css! { "bottom" => pct(100.0 - HAUT_ACTU.2) })?;
        garder_classes(&mut self.o.t, sujet, |c| c != "height-50-percent");
        self.style(sujet, css! { "height" => pct(HAUT_ACTU.2) })?;
        sans_marges(&mut self.o.t, textes);
        let css = css! {
            "margin-left" => 10, "margin-right" => 10, "margin-top" => 6, "margin-bottom" => 6, "min-height" => 0,
            "flex-shrink" => 1, "overflow" => "hidden",
        };
        self.style(textes, css)?;
        let haut = self.o.t.enfants(textes).first().copied().ok_or_else(parties)?;
        self.style(haut, css! { "min-height" => 0, "flex-shrink" => 1, "overflow" => "hidden" })?;
        let titre = self.o.t.enfants(haut).into_iter().find(|r| self.o.t.nom(*r) == "newsHeadlineText").ok_or_else(parties)?;
        let classes = ["primary-text-colour", "sitext-hover-cursor", "heading-small-16px", "content-no-wrap", "content-ellipsis"];
        poser_classes(&mut self.o.t, titre, &classes);
        self.style(titre, css! { "flex-shrink" => 0 })
    }

    // ---------- statistiques
    /// sort #LeagueTable de l'aiguillage #IsNation ; au-dessus tant que q_competition ne l'a pas pris
    fn q_detacher_classement(&mut self) -> Result<i64> {
        let r = self.du_nom(None, "LeagueTable")?;
        if self.o.t.parent_de(r).is_some_and(|p| self.o.t.nom(p) == "IsNation") {
            let rhs = self.du_nom(None, "RHS")?;
            self.o.t.deplacer(r, rhs, None)?;
        }
        Ok(r)
    }

    pub(super) fn q_stats(&mut self, parent: i64) -> Result<()> {
        self.q_detacher_classement()?;
        let parties = || absent(format!("{BLOC} : parties de la colonne de droite"));
        let nation = self.du_nom(None, "IsNation")?;
        let menu = self.du_nom(None, "CompetitionNameVisible")?;
        let remap = self.du_nom(None, "CompRemapper")?;
        let sans_club = self.du_nom(None, "Unemployed")?;
        let employe = self.du_nom(None, "Employed")?;
        let bloc_stats = self.o.t.parent_de(remap).ok_or_else(parties)?;
        let lien = self.o.t.enfants(bloc_stats).into_iter().find(|k| self.o.t.template_alias(*k) == "title-link").ok_or_else(parties)?;
        let choix = self.o.t.parent_de(employe).ok_or_else(parties)?;
        let cas_nation = self.o.t.enfants(nation);
        if !aiguillage(&self.o.t, choix, SANS_CLUB) || self.o.t.enfants(choix) != [employe, sans_club] || cas_nation.len() != 1 {
            return Err(parties());
        }
        // human.IsUnemployed > [#Employed > #IsNation > [statistiques, liste de la sélection], #Unemployed]
        self.o.t.deplacer(choix, parent, None)?;
        for r in [choix, employe, nation] {
            poser_classes(&mut self.o.t, r, &[]);
            self.style(r, pleine())?;
        }
        let page = self.boite_en(nation, pleine(), &[], "", Some(0))?;
        for r in [cas_nation[0], sans_club] {
            // contenu de FM tel quel, dans une tuile
            let contenu = self.o.t.enfants(r);
            let tu = self.q_tuile(r, "FM")?;
            for k in contenu {
                self.o.t.deplacer(k, tu, None)?;
            }
            self.style(r, pleine())?;
        }

        let tu = self.q_tuile(page, "Joueurs")?;
        let (tete, place) = self.q_entete(tu)?;
        let titre = self.tx("STATISTIQUES", "STATS");
        self.texte_fixe(&titre, place, &STYLE_TITRE, vec![])?;
        let css = css! {
            "align-items" => "center", "justify-content" => "flex-end", "align-self" => "auto", "flex-shrink" => 1, "min-width" => 0,
            "margin-left" => 8, "overflow" => "hidden",
        };
        let droite = self.rangee(tete, css)?;
        self.o.t.deplacer(lien, droite, None)?;
        self.q_lien_discret(lien, None)?;
        self.o.t.deplacer(menu, droite, None)?;
        self.style(menu, css! { "margin-left" => 10 })?;
        self.q_menu_propre(menu, true)?; // pose aussi les règles des lignes

        self.o.t.deplacer(remap, tu, None)?;
        for k in self.o.t.enfants(employe) {
            // le reste (trait, « grande fenêtre ») ; le bloc tient maintenant à toutes les tailles
            if k != nation {
                self.o.t.retirer(k);
            }
        }
        let commence = self.du_nom(None, "HasStartedSwitch")?;
        let types = self.du_nom(None, "BindingTypesLeft")?;
        let etape = self.du_nom(None, "StageSetter")?;
        let suite = self.o.t.enfants(commence).get(1).copied().ok_or_else(parties)?;
        for r in [remap, etape, commence, suite] {
            poser_classes(&mut self.o.t, r, &[]);
            self.style(r, pleine())?;
        }
        let cadre = self.o.t.parent_de(types).ok_or_else(parties)?;
        let ids = stats_de(&self.o.t, types)?;
        if ids.len() != NOMBRES.len() {
            return Err(absent(format!("{BLOC} : {} stats au lieu de {}, une", ids.len(), NOMBRES.len())));
        }
        // Joueurs (ouvert d'abord) / Équipes : boutons dans l'en-tête, au-dessus du contenu
        let noms = [self.tx("Joueurs", "Players"), self.tx("Équipes", "Teams")];
        let css = css! { "position" => "absolute", "top" => -HAUT_ENTETE, "left" => 96, "height" => 24, "align-items" => "center" };
        let &[joueurs, equipes] = self.q_onglets(cadre, &noms, css, 0.0)?.as_slice() else { return Err(absent("onglets")) };
        self.q_equipes(equipes)?;
        // sélecteur : une liste d'un élément par stat (FM ne sait pas rendre une ligne de liste cliquable vers une variable)
        let choix = self.o.t.cloner(types, joueurs, None)?;
        nommer(&mut self.o.t, choix, "");
        vider(&mut self.o.t, choix);
        poser_classes(&mut self.o.t, choix, &[]);
        self.style(choix, fus(pleine(), css! { "flex-direction" => "row" }))?;
        variable_entiere(&mut self.o.t, choix, VAR_STAT);
        let (une, lignes) = self.q_selecteur(choix)?;
        for (k, stat) in ids.iter().enumerate() {
            let v = self.q_plein_si(une, VAR_STAT, k as i32)?;
            self.q_top(v, *stat)?;
            let case = self.q_case(lignes, k, VAR_STAT)?;
            let n = self.o.t.cloner(types, case, None)?;
            nommer(&mut self.o.t, n, "");
            poser_classes(&mut self.o.t, n, &[]);
            let css = css! { "height" => HAUT_LIGNE, "align-self" => "stretch", "flex-shrink" => 0, "flex-direction" => "column" };
            self.style(n, css)?;
            fixer_stat(&mut self.o.t, n, *stat)?;
            let sl = self.q_sous(n, "liste des stats", |t, r| typ(t, r) == "StreamedObjectList")?;
            poser_classes(&mut self.o.t, sl, &[]);
            self.style(sl, fus(souple(), css! { "align-self" => "stretch" }))?;
            sans_defiler(&mut self.o.t, sl, LIGNE.1, 1, false);
            calque(&mut self.o, self.src, case, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
            let droite = self.boite(case, css! { "position" => "absolute", "left" => PLACE_I, "right" => 0, "top" => 0, "bottom" => 0 }, &[])?;
            self.q_choisir_stat(droite, &format!("{PREFIXE}InfosStat{k}"), k, VAR_STAT)?;
        }
        self.o.t.retirer(types);
        Ok(())
    }

    /// panneau de la stat choisie à gauche, colonne des lignes à droite
    pub(super) fn q_selecteur(&mut self, parent: i64) -> Result<(i64, i64)> {
        let css = css! {
            "width" => pct(PART_UNE), "flex-shrink" => 0, "align-self" => "stretch", "margin-right" => ECART,
            "border-radius" => CARTE_ARRONDI, "overflow" => "hidden",
        };
        let une = self.boite(parent, css, &[style::ALTERNEE])?;
        Ok((une, self.colonne(parent, pleine())?))
    }

    /// une ligne du sélecteur : une sur deux plus claire, celle de la stat choisie marquée
    pub(super) fn q_case(&mut self, lignes: i64, k: usize, variable: &str) -> Result<i64> {
        let min = if lisible(self.c) { LIGNE_LISIBLE } else { HAUT_LIGNE };
        let css = css! {
            "justify-content" => "center", "min-height" => min, "max-height" => LIGNE_MAX, "overflow" => "hidden",
            "border-radius" => CARTE_ARRONDI,
        };
        let carte = classe("carte");
        let classes: &[&str] = if k % 2 == 1 { &[&carte] } else { &[&carte, style::ALTERNEE] };
        let case = self.boite(lignes, fus(pleine(), css), classes)?;
        let v = self.q_plein_si(case, variable, k as i32)?;
        calque(&mut self.o, self.src, v, "", vec![], &[style::CHOISIE])?;
        Ok(case)
    }

    pub(super) fn q_choisir_stat(&mut self, zone: i64, nom: &str, k: usize, variable: &str) -> Result<()> {
        let ev = copie_ev(&self.p_fiche_joueur(), &format!("const.{}", NOMBRES[k]), variable);
        bouton_plein(&mut self.o, self.src, zone, nom, ev)?;
        Ok(())
    }

    /// #LeagueTable de FM (classement, tours de coupe, groupes) ; masqué sans club, comme avant ; rend la place du titre
    pub(super) fn q_competition(&mut self, parent: i64) -> Result<i64> {
        const CONDITION: &str = "IsInCampFinalsVisible";
        let r = self.q_detacher_classement()?;
        let avec = self.m_si(parent, SANS_CLUB, true, pleine())?;
        let condition = premier(&self.o.t, None, |k| self.o.t.nom(k) == CONDITION);
        let v = match condition {
            Some(c) => self.o.t.cloner(c, avec, None)?,
            None => self.nomme(BLOC, CONDITION, avec, vec![])?, // déjà retirée par q_stats : la même, reprise de l'original
        };
        vider(&mut self.o.t, v);
        nommer(&mut self.o.t, v, "");
        poser_classes(&mut self.o.t, v, &[]);
        self.style(v, pleine())?;
        let tu = self.q_tuile(v, "Competition")?;
        self.o.t.deplacer(r, tu, None)?;
        fixer_classes(&mut self.o.t, r, &[]); // min-height 600 px chez FM
        self.style(r, pleine())?;
        let parties = || absent(format!("{BLOC} : parties du classement"));
        let enfants = self.o.t.enfants(r);
        let lien = enfants.iter().copied().find(|k| self.o.t.template_alias(*k) == "title-link").ok_or_else(parties)?;
        let corps = enfants.iter().copied().find(|k| typ(&self.o.t, *k) == "BindingRemapper").ok_or_else(parties)?;
        let (tete, place) = self.q_entete(tu)?;
        let i = crate::hierarchie::index_de(&self.o.t, tu, r);
        self.o.t.deplacer(tete, tu, Some(i))?;
        self.o.t.deplacer(lien, tete, None)?;
        self.q_lien_discret(lien, None)?;
        let interieur = self.o.t.enfants(corps).first().copied().ok_or_else(parties)?;
        for k in [corps, interieur] {
            poser_classes(&mut self.o.t, k, &[]);
            self.style(k, pleine())?;
        }
        self.q_coupe(corps)?;
        Ok(place)
    }

    /// tour de coupe : moins il y a de matchs, plus les lignes sont hautes (4 matchs laissaient les deux tiers de la tuile vides)
    fn q_coupe(&mut self, corps: i64) -> Result<()> {
        const NOMBRE: &str = "Stage.CupTieCount";
        /// (au plus, px au-dessus et au-dessous d'une ligne)
        const PALIERS: [(i32, f64); 2] = [(4, 30.0), (8, 14.0)];
        let tours = self.q_sous(corps, "tours de coupe", |t, r| t.nom(r) == "0_CupTiers")?;
        let liste = self.q_sous(tours, "matchs de coupe", |t, r| typ(t, r) == "StreamedObjectList")?;
        let cadre = self.o.t.parent_de(liste).ok_or_else(|| absent("matchs de coupe"))?;
        let id = |k: &str| crate::styles::propriete(k).map_or(0, |x| x.0);
        // « au plus n » sinon « plus de n », emboîtés : une case affichée mais vide prendrait sa part de la hauteur
        let mut place = cadre;
        for (n, (max, px)) in PALIERS.into_iter().enumerate() {
            let w = self.si_entier(place, NOMBRE, OP_INF_EGAL, max)?;
            let reste = self.si_entier(place, NOMBRE, crate::hierarchie::OP_SUP, max)?;
            for v in [w, reste] {
                self.style(v, pleine())?;
                if place == cadre {
                    let i = crate::hierarchie::index_de(&self.o.t, cadre, liste);
                    self.o.t.deplacer(v, cadre, Some(i))?;
                }
            }
            self.o.t.cloner(liste, w, None)?;
            // la ligne est un modèle partagé avec d'autres écrans : l'écart vient d'une règle de cette page
            let classe = format!("uipicker-portail-coupe-{n}");
            ajouter_classes(&mut self.o.t, w, &[&classe]);
            let v = || vec![(3, mapv(vec![("unit", Value::Int(1)), ("value", Value::Float(px))]))];
            let i = self.o.f.ajouter_regle(&[(id("margin-top"), String::new(), v()), (id("margin-bottom"), String::new(), v())])?;
            selecteur(&mut self.o, i, 110, &[&[(&classe, 3)], &[("MainPart", 6)]]);
            place = reste;
        }
        self.o.t.deplacer(liste, place, None)?;
        Ok(())
    }

    // ---------- modèles libres
    /// modèle libre vidé, puis la ligne de FM sans son contenu : comp / type / stage -> stats, player, hasStats, hasPlayer.
    /// Rend la case et la passerelle (`binding`, `person` = le joueur) où dessiner
    pub(super) fn q_base_stat(&mut self, nom: &str, css: Css, css_joueur: Css) -> Result<(i64, i64)> {
        let racine = self.o.t.racine().ok_or_else(|| absent(nom))?;
        vider(&mut self.o.t, racine);
        let e = self.copier(STAT, "paramètres", racine, vec![], |t, r| typ(t, r) == "BindingExpect")?;
        fixer_classes(&mut self.o.t, e, &[]);
        nommer(&mut self.o.t, e, nom);
        regles_effets(&mut self.o, e, "")?;
        let pose = self.du_nom(Some(e), "HasPlayerStatsSetter")?;
        vider(&mut self.o.t, pose);
        let base = css! { "align-self" => "stretch", "flex-shrink" => 0, "overflow" => "hidden" };
        let case = self.boite(pose, fus(base, css), &[&classe("carte")])?;
        let maps = [("binding", "player", TYPE_PERSONNE), ("person", "player", TYPE_PERSONNE)];
        let joueur = self.remap(case, &maps, fus(css! { "align-self" => "stretch", "flex-shrink" => 0 }, css_joueur))?;
        Ok((case, joueur))
    }

    /// « - » ou la valeur, aiguillage de FM
    pub(super) fn q_valeur(&mut self, parent: i64, css: Css, taille: f64) -> Result<()> {
        let r = self.nomme(STAT, "HasStats", parent, css)?;
        sans_marges(&mut self.o.t, r);
        for k in self.o.t.enfants(r) {
            poser_classes(&mut self.o.t, k, &GROS_LIGNE);
            self.style(k, css! { "font-size" => taille })?;
        }
        Ok(())
    }

    /// la photo des cartes de l'effectif (pyramide), pour la personne « binding »
    pub(crate) fn q_portrait(&mut self, parent: i64, cote: f64) -> Result<()> {
        let src = self.src;
        let r = premier(&src.s, Some(src.btn), |r| typ(&src.s, r) == "BindingRemapper").ok_or_else(|| absent("photo du joueur"))?;
        let ph = self.o.t.cloner_externe(&src.s, r, parent, None)?;
        self.o.t.copier_usings(&src.s, r);
        poser_classes(&mut self.o.t, ph, &[]);
        self.style(ph, css! { "flex-shrink" => 0 })?;
        for k in self.o.t.enfants(ph) {
            self.style(k, css! { "width" => cote, "height" => cote })?;
        }
        Ok(())
    }

    /// une ligne du sélecteur : photo, stat, joueur, valeur ; le clic est posé par q_stats
    pub(crate) fn q_ligne_modele(&mut self, haut: f64, cote: f64) -> Result<(i64, i64)> {
        let css = css! { "height" => haut, "flex-direction" => "row", "align-items" => "center", "padding-right" => 12 };
        let (case, joueur) = self.q_base_stat(&format!("{PREFIXE}Infos-Ligne"), css! { "height" => haut }, css)?;
        let i = self.boite(joueur, css! { "width" => PLACE_I, "flex-shrink" => 0, "align-items" => "center" }, &[])?;
        let v = self.m_si(i, "hasPlayer", false, css! { "align-self" => "center" })?;
        self.p_info(v)?;
        let photo = self.boite(joueur, css! { "width" => cote, "height" => cote, "flex-shrink" => 0, "margin-right" => 10 }, &[])?;
        let v = self.m_si(photo, "hasPlayer", false, vec![])?;
        self.q_portrait(v, cote)?;
        let col = self.colonne(joueur, fus(souple(), css! { "align-self" => "stretch", "justify-content" => "center" }))?;
        self.texte_lie("stats.LongString", col, &FORT_LIGNE, css! { "flex-shrink" => 0 })?;
        self.texte_lie("binding.Name", col, &GRIS_LIGNE, css! { "flex-shrink" => 0 })?;
        self.q_valeur(joueur, css! { "min-width" => 52, "flex-shrink" => 0, "align-items" => "flex-end" }, 20.0)?;
        self.p_laisser_passer(joueur);
        Ok((case, joueur))
    }
}
