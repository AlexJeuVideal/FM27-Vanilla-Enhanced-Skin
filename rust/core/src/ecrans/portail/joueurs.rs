//! Portail > Statistiques, à gauche : le meilleur joueur de la stat choisie, puis les 2e à 5e.
//! Données de FM : 1er = comp.PlayerTopStats (RecordLinePerson) ; suite = les 5 premiers de comp.PlayerStats.Players
//! (CompLeaguePlayerStatsList, où FM en met 3), le 1er caché. FM choisit la stat par `type`, donnée par la liste.

use super::rencontre::GAUCHE_A_DROITE;
use super::*;

/// du 1er au 5e
const RANGS: i32 = 5;
#[derive(Clone, Copy)]
pub(crate) struct Taille {
    pub op: i32,
    pub mode: i32,
    pub haut: f64,
    pub portrait: f64,
    pub chiffre: f64,
    pub nom: f64,
    pub ligne: f64,
    pub photo: f64,
    pub nom_ligne: f64,
    /// nom complet, ou initiale + nom
    pub chemin: &'static str,
}

/// le panneau : tailles, nombre de joueurs, modèle d'une ligne
pub(crate) struct Top {
    pub tailles: Vec<Taille>,
    pub rangs: i32,
    pub ligne: &'static str,
}
/// hauteur en tout : 650 px (Petit), 438 (Moyen et Grand)
const TAILLES: [Taille; 2] = [
    Taille { op: OP_EGAL, mode: 2, haut: 282.0, portrait: 190.0, chiffre: 38.0, nom: 19.0, ligne: 92.0, photo: 60.0, nom_ligne: 15.0, chemin: "binding.Name" },
    Taille { op: OP_INF_EGAL, mode: 1, haut: 190.0, portrait: 125.0, chiffre: 32.0, nom: 15.0, ligne: 62.0, photo: 40.0, nom_ligne: 13.0, chemin: "binding.InitialSurname" },
];
/// Large avec le texte plus grand : 340 px en tout, comme les 10 lignes de droite
const LISIBLE_LARGE: Taille = Taille {
    op: OP_EGAL, mode: 0, haut: 140.0, portrait: 86.0, chiffre: 30.0, nom: 14.0, ligne: 50.0, photo: 36.0, nom_ligne: 13.0, chemin: "binding.InitialSurname",
};

pub(super) fn top(c: &Contexte) -> Top {
    let [petit, autres] = TAILLES;
    let tailles = if lisible(c) { vec![petit, Taille { op: OP_EGAL, ..autres }, LISIBLE_LARGE] } else { vec![petit, autres] };
    Top { tailles, rangs: RANGS, ligne: LIGNE.1 }
}

/// px, couleur du club du joueur
const TRAIT: f64 = 3.0;
/// px, au début d'une ligne : le rang, puis le « i » de FM
const RANG: f64 = 18.0;
const PLACE_I: f64 = 22.0;

/// modèles de FM cités par rien
pub(super) const HAUT: (&str, &str) = ("TeamReportPlayersCard", "f05daba7ac287cb43b32c85a048e6fa6");
pub(super) const LIGNE: (&str, &str) = ("NationalTeamSitePlayersCard", "53c2517a271bdf04abde13c31773add3");
const LISTE: &str = "CompLeaguePlayerStatsList";
const LIGNE_FM: &str = "CompPlayerStatRow";
pub(crate) const CLUB_CELLULE: (&str, &str) = ("club-cell-medium", "184f03dc220b4e04db4c104c471e0489");

impl P<'_> {
    /// la liste de types de stats du bloc, réduite à `stat` : c'est elle qui donne `type` au modèle HAUT
    pub(super) fn q_top(&mut self, parent: i64, stat: i64) -> Result<()> {
        let n = self.nomme(BLOC, "BindingTypesLeft", parent, vec![])?;
        nommer(&mut self.o.t, n, "");
        poser_classes(&mut self.o.t, n, &[]);
        self.style(n, pleine())?;
        fixer_stat(&mut self.o.t, n, stat)?;
        let sl = self.q_sous(n, "liste des stats", |t, r| typ(t, r) == "StreamedObjectList")?;
        poser_classes(&mut self.o.t, sl, &[]);
        self.style(sl, fus(souple(), css! { "align-self" => "stretch" }))?;
        sans_defiler(&mut self.o.t, sl, HAUT.1, 1, false);
        Ok(())
    }

    /// PersonPicture de FM, à la taille voulue ; lit `person`
    pub(crate) fn q_photo(&mut self, parent: i64, cote: f64) -> Result<()> {
        let css = css! { "width" => cote, "height" => cote, "flex-shrink" => 0 };
        self.copier("PlayerPortraitCell", "photo", parent, css, |t, r| t.template_alias(r) == "PersonPicture")?;
        Ok(())
    }

    /// clic sur `zone` = fiche de « binding », voile au survol ; le bouton prend la souris : « i » à construire après
    fn q_fiche(&mut self, zone: i64, support: i64) -> Result<()> {
        self.p_laisser_passer(support);
        let v = calque(&mut self.o, self.src, zone, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
        self.o.t.deplacer(v, zone, Some(0))?;
        let ev = self.p_fiche_joueur();
        bouton_plein(&mut self.o, self.src, support, &format!("{PREFIXE}TopFiche"), ev)?;
        Ok(())
    }

    pub(crate) fn q_panneau_modele(&mut self, top: &Top) -> Result<()> {
        let nom = format!("{PREFIXE}Top-Top");
        let (case, joueur) = self.q_base_stat(&nom, vec![], css! { "flex-direction" => "column" })?;
        poser_classes(&mut self.o.t, case, &[]); // le survol n'éclaire que le 1er, pas tout le panneau
        for x in &top.tailles {
            let v = self.si_entier(joueur, MODE_AFFICHAGE, x.op, x.mode)?;
            let c = self.colonne(v, css! { "align-self" => "stretch" })?;
            self.q_premier(c, x)?;
            // les 5 premiers, remontés d'une ligne : le 1er est déjà au-dessus
            let css = css! {
                "height" => x.ligne * f64::from(top.rangs - 1), "align-self" => "stretch", "flex-shrink" => 0, "overflow" => "hidden",
                "flex-direction" => "column",
            };
            let cadre = self.boite(c, css, &[])?;
            self.q_suite(cadre, x.ligne, top)?;
        }
        Ok(())
    }

    fn q_premier(&mut self, parent: i64, x: &Taille) -> Result<()> {
        let css = css! {
            "height" => x.haut, "align-self" => "stretch", "flex-shrink" => 0, "overflow" => "hidden", "flex-direction" => "column",
        };
        let zone = self.boite(parent, css, &[&classe("carte")])?;
        let contenu = self.colonne(zone, fus(souple(), css! { "align-self" => "stretch", "padding-top" => 8, "padding-left" => 10 }))?;
        self.texte_lie("stats.LongString", contenu, &GRIS_LIGNE, css! { "flex-shrink" => 0, "margin-right" => 34 })?;
        let lg = self.rangee(contenu, fus(souple(), css! { "align-items" => "flex-end" }))?;
        let cadre = self.boite(lg, css! { "width" => x.portrait, "height" => x.portrait, "flex-shrink" => 0 }, &[])?;
        let v = self.m_si(cadre, "hasPlayer", false, vec![])?;
        self.q_photo(v, x.portrait)?;
        let css = css! { "align-self" => "stretch", "justify-content" => "center", "padding-right" => 8, "overflow" => "hidden" };
        let col = self.colonne(lg, fus(souple(), css))?;
        let css = css! { "flex-shrink" => 0, "align-self" => "flex-start", "align-items" => "flex-start" };
        self.q_valeur(col, css, x.chiffre)?;
        self.texte_lie(x.chemin, col, &GROS, css! { "font-size" => x.nom, "white-space" => "normal", "flex-shrink" => 0 })?;
        let v = self.m_si(col, "hasPlayer", false, css! { "flex-shrink" => 0, "margin-top" => 4, "overflow" => "hidden" })?;
        let maps = [("club", "binding.club", CLUB), ("primarytext", "binding.club.ShortName", 0)];
        self.cellule(v, CLUB_CELLULE.0, CLUB_CELLULE.1, &maps, css! { "max-width" => pct(100.0) })?;
        let v = self.m_si(zone, "hasPlayer", false, vec![])?;
        let v = etendu(&mut self.o, v)?;
        // trait à la couleur du club du joueur (dégradé de FM, même opacité partout)
        let css = css! { "left" => 0, "width" => TRAIT, "border-radius" => 0 };
        self.q_couleur_club(v, "binding.club", GAUCHE_A_DROITE, (1.0, 1.0), css)?;
        self.q_fiche(zone, v)?;
        self.p_laisser_passer(contenu);
        let b = self.boite(zone, css! { "position" => "absolute", "right" => 6, "top" => 6 }, &[])?;
        let v = self.m_si(b, "hasPlayer", false, vec![])?;
        self.p_info(v)?;
        Ok(())
    }

    fn q_suite(&mut self, parent: i64, hauteur: f64, top: &Top) -> Result<()> {
        let sl = self.copier(LISTE, "classement", parent, vec![], |t, r| typ(t, r) == "StreamedObjectList")?;
        poser_classes(&mut self.o.t, sl, &[]);
        let css = css! {
            "height" => hauteur * f64::from(top.rangs), "margin-top" => -hauteur, "align-self" => "stretch", "flex-shrink" => 0,
        };
        self.style(sl, css)?;
        let nombre = || absent(format!("{LISTE} : nombre de joueurs"));
        let f = self.o.t.sd_mut(sl).and_then(|d| va_mut(d, &["Binding", "m_visualFunction"])).ok_or_else(nombre)?;
        let mut args = arguments_de(f)?; // (clé, combien, chemin)
        let mut n = 0;
        for a in args.iter_mut() {
            if arg_type(a)?.0.ends_with("Int32VisualArg") {
                *a = valeur(a, &top.rangs.to_le_bytes())?;
                n += 1;
            }
        }
        if n != 1 {
            return Err(nombre());
        }
        poser_arguments(f, &args);
        let t = &mut self.o.t;
        sans_defiler(t, sl, top.ligne, top.rangs as usize, false);
        mettre(t, sl, "FixedElementSize", Value::Float(hauteur));
        mettre(t, sl, "AlternateRows", Value::Int(1));
        mettre(t, sl, "UseRowIndex", Value::Int(1));
        Ok(())
    }

    /// une ligne (2e à 5e)
    pub(crate) fn q_rang_joueur_modele(&mut self, top: &Top) -> Result<()> {
        let racine = self.o.t.racine().ok_or_else(|| absent(LIGNE.0))?;
        vider(&mut self.o.t, racine);
        let e = self.copier(LIGNE_FM, "paramètres", racine, vec![], |t, r| typ(t, r) == "BindingExpect")?; // stats, type
        vider(&mut self.o.t, e);
        fixer_classes(&mut self.o.t, e, &[]);
        self.style(e, css! { "align-self" => "stretch", "flex-direction" => "column" })?;
        nommer(&mut self.o.t, e, &format!("{PREFIXE}Top-Ligne"));
        regles_effets(&mut self.o, e, "")?;
        let maps = [("binding", "stats.Player", TYPE_PERSONNE), ("person", "stats.Player", TYPE_PERSONNE)];
        let joueur = self.remap(e, &maps, css! { "align-self" => "stretch", "flex-shrink" => 0 })?;
        for x in &top.tailles {
            let v = self.si_entier(joueur, MODE_AFFICHAGE, x.op, x.mode)?;
            self.style(v, css! { "align-self" => "stretch" })?;
            let css = css! {
                "height" => x.ligne, "align-self" => "stretch", "flex-direction" => "row", "align-items" => "center",
                "padding-left" => 6, "padding-right" => 8, "overflow" => "hidden",
            };
            let zone = self.boite(v, css, &[&classe("carte")])?;
            let rang = self.boite(zone, css! { "width" => RANG, "flex-shrink" => 0, "margin-right" => PLACE_I }, &[])?;
            for k in 1..top.rangs {
                // rowindex part de 0
                let v = self.si_entier(rang, "rowindex", OP_EGAL, k)?;
                let classes = ["heading-xl", "global-text-secondary"];
                self.texte_fixe(&(k + 1).to_string(), v, &classes, css! { "font-size" => x.nom_ligne })?;
            }
            let css = css! { "width" => x.photo, "height" => x.photo, "flex-shrink" => 0, "margin-right" => 6 };
            let b = self.boite(zone, css, &[])?;
            self.q_photo(b, x.photo)?;
            let col = self.colonne(zone, fus(souple(), css! { "justify-content" => "center", "overflow" => "hidden" }))?;
            self.texte_lie(x.chemin, col, &FORT_LIGNE, css! { "flex-shrink" => 0 })?;
            self.texte_lie("binding.club.ShortName", col, &GRIS_LIGNE, css! { "flex-shrink" => 0 })?;
            // la valeur comme FM : note moyenne dans sa pastille, le reste en chiffre
            let css = css! { "flex-shrink" => 0, "margin-left" => 6, "align-items" => "flex-end" };
            let val = self.copier(LIGNE_FM, "valeur", zone, css, |t, r| typ(t, r) == "BindableSwitchElement")?;
            let texte = self.du_nom(Some(val), "StatValue")?;
            poser_classes(&mut self.o.t, texte, &GROS_LIGNE);
            self.style(texte, css! { "font-size" => x.nom_ligne + 4.0 })?;
            self.q_fiche(zone, zone)?;
            let css = css! { "position" => "absolute", "left" => 6.0 + RANG, "top" => 0, "bottom" => 0, "justify-content" => "center" };
            let b = self.boite(zone, css, &[])?;
            self.p_info(b)?;
        }
        Ok(())
    }
}
