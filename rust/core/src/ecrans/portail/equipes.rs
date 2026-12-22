//! Portail > Statistiques, page « Équipes » : à droite les 10 stats d'équipe que FM met dans sa grande tuile, à gauche la
//! stat choisie (1re équipe en grand, 2e à 5e dessous).
//! Données de FM : `type` + `comp` (+ `stage`) -> comp.TopTeamStat (RecordLineTeam) et comp.TeamStats.Teams
//! (CompLeagueTeamStatsList, lignes CompTeamStatRow). Saison pas commencée : « pas de données » de FM.

use super::infos::{HAUT_LIGNE, NOMBRES};
use super::*;

const LOGO_LIGNE: f64 = 26.0;
/// 2e à 5e
const SUIVANTES: i32 = 4;
#[derive(Clone, Copy)]
struct Taille {
    op: i32,
    mode: i32,
    haut: f64,
    logo: f64,
    chiffre: f64,
    nom: f64,
    /// ligne 2e-5e : hauteur, logo, nom, valeur
    ligne: [f64; 4],
}
const TAILLES: [Taille; 2] = [
    Taille { op: OP_EGAL, mode: 2, haut: 646.0, logo: 170.0, chiffre: 44.0, nom: 20.0, ligne: [70.0, 34.0, 15.0, 18.0] },
    Taille { op: OP_INF_EGAL, mode: 1, haut: 438.0, logo: 110.0, chiffre: 32.0, nom: 16.0, ligne: [46.0, 26.0, 13.0, 16.0] },
];
/// Large avec le texte plus grand : 340 px, comme les 10 lignes de droite
const LISIBLE_LARGE: Taille =
    Taille { op: OP_EGAL, mode: 0, haut: 340.0, logo: 68.0, chiffre: 30.0, nom: 15.0, ligne: [40.0, 24.0, 13.0, 16.0] };

fn tailles(c: &Contexte) -> Vec<Taille> {
    let [petit, autres] = TAILLES;
    if lisible(c) { vec![petit, Taille { op: OP_EGAL, ..autres }, LISIBLE_LARGE] } else { vec![petit, autres] }
}

/// #HasStartedSwitch > [pas de données, #BindingTypes : les 10 stats]
const TUILE_FM: &str = "CompetitionSiteTeamStatsTile_Nx8";
const STAT: &str = "RecordLineTeam";
const LISTE: &str = "CompLeagueTeamStatsList";
const LIGNE_FM: &str = "CompTeamStatRow";
/// #ClubButton / #NationButton : ouvrent la page de l'équipe
const LIEN_FM: &str = "TeamCell_24px_NoBorder";
/// modèles de FM cités par rien
pub(super) const PANNEAU: (&str, &str) = ("ClubSiteMatchesCard", "8d2fba5059d5eb744ba6ffe84e28a476");
pub(super) const CHOIX: (&str, &str) = ("ClubSiteStaffCard", "84efa11ca8548cb40b6466851b71bf19");
pub(super) const RANG: (&str, &str) = ("ClubSiteYouthSetupCard", "ce9b243a8b5dd094c9335df940a13f05");
/// n° de la stat choisie (0 = la première)
const VAR_STAT: &str = "uipickerstatequipe";
/// type de Team.NationalTeamContainer
const SELECTIONS: i64 = 1145176073;

impl P<'_> {
    /// modèle libre vidé, puis les paramètres de la ligne de FM ; seuls ceux de la liste sont gardés
    fn q_base(&mut self, modele: &str, nom: &str, parametres: &[&str]) -> Result<i64> {
        let racine = self.o.t.racine().ok_or_else(|| absent(nom))?;
        vider(&mut self.o.t, racine);
        let r = self.copier(modele, "paramètres", racine, vec![], |t, r| typ(t, r) == "BindingExpect")?;
        vider(&mut self.o.t, r);
        self.q_neutre(r, css! { "align-self" => "stretch", "flex-direction" => "column" })?;
        nommer(&mut self.o.t, r, &format!("{PREFIXE}Equipes-{nom}"));
        let mut p = self.o.t.sd(r).and_then(|d| d.get("Parameters")).and_then(Value::as_list).map(<[Value]>::to_vec).unwrap_or_default();
        p.retain(|x| parametres.contains(&txt(x, "name").as_str()));
        if p.iter().map(|x| txt(x, "name")).ne(parametres.iter().map(|x| x.to_string())) {
            return Err(absent(format!("{modele} : paramètres {}", parametres.join(", "))));
        }
        sd_set(&mut self.o.t, r, "Parameters", Value::List(p));
        regles_effets(&mut self.o, r, "")?;
        Ok(r)
    }

    /// sans les classes ni la règle de FM
    fn q_neutre(&mut self, r: i64, css: Css) -> Result<()> {
        fixer_classes(&mut self.o.t, r, &[]);
        self.style(r, css)
    }

    /// `team` = l'équipe de la stat
    fn q_equipe_de(&mut self, parent: i64, css: Css) -> Result<i64> {
        self.remap(parent, &[("team", "stats.Team", EQUIPE)], css)
    }

    /// voile au survol, clic = page du club (ou de la sélection) : les événements des cellules d'équipe de FM
    fn q_ouvrir_equipe(&mut self, zone: i64, nom: &str) -> Result<()> {
        calque(&mut self.o, self.src, zone, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
        let v = self.m_si(zone, "stats.Team", false, vec![])?;
        let v = etendu(&mut self.o, v)?;
        let rm = self.q_equipe_de(v, vec![])?;
        let rm = etendu(&mut self.o, rm)?;
        for (inverse, bouton, contexte) in [
            (false, "ClubButton", ("club", "team.ClubForObjectLookupData", CLUB)),
            (true, "NationButton", ("NTcontainer", "team.NationalTeamContainer", SELECTIONS)),
        ] {
            let (s, b) = self.trouver(LIEN_FM, bouton, |t, r| t.nom(r) == bouton && typ(t, r) == "SIButton")?;
            let ev = s.t.sd(b).and_then(|d| d.get("Events")).cloned().ok_or_else(|| absent(bouton))?;
            let v = self.m_si(rm, "team.IsClub", inverse, vec![])?;
            let v = etendu(&mut self.o, v)?;
            let c = self.remap(v, &[contexte], vec![])?;
            let support = etendu(&mut self.o, c)?;
            bouton_plein(&mut self.o, self.src, support, &format!("{PREFIXE}Equipes-{nom}-{bouton}"), ev)?;
        }
        Ok(())
    }

    // ---------- la page
    pub(super) fn q_equipes(&mut self, parent: i64) -> Result<()> {
        let commence = self.nomme(TUILE_FM, "HasStartedSwitch", parent, vec![])?;
        self.q_neutre(commence, pleine())?;
        let types = self.du_nom(Some(commence), "BindingTypes")?;
        let cas = self.o.t.enfants(commence);
        if cas.len() != 2 || cas[1] != types {
            return Err(absent(format!("{TUILE_FM} : parties")));
        }
        let variables = self.o.t.sd(types).and_then(|d| d.get("ValueVariables")).and_then(Value::as_list).and_then(|l| l.first()).cloned();
        let variables = Value::List(variables.into_iter().collect());
        let stats = stats_de(&self.o.t, types)?;
        if stats.len() != NOMBRES.len() {
            return Err(absent(format!("{TUILE_FM} : {} stats au lieu de {}", stats.len(), NOMBRES.len())));
        }
        // #BindingTypes garde sa place (2e page de l'aiguillage) et porte la stat choisie ; sa liste sert de modèle
        let modele = self.o.t.enfants(types).first().copied().ok_or_else(|| absent(format!("{TUILE_FM} : liste")))?;
        nommer(&mut self.o.t, types, &format!("{PREFIXE}Equipes-Page"));
        self.q_neutre(types, fus(pleine(), css! { "flex-direction" => "row" }))?;
        variable_entiere(&mut self.o.t, types, VAR_STAT);
        let (une, lignes) = self.q_selecteur(types)?;
        for (k, stat) in stats.iter().enumerate() {
            let v = self.q_plein_si(une, VAR_STAT, k as i32)?;
            self.q_une_stat(v, types, modele, &variables, *stat, PANNEAU.1, pleine())?;
            let case = self.q_case(lignes, k, VAR_STAT)?;
            let css = css! { "height" => HAUT_LIGNE, "align-self" => "stretch", "flex-shrink" => 0, "flex-direction" => "column" };
            self.q_une_stat(case, types, modele, &variables, *stat, CHOIX.1, css)?;
            calque(&mut self.o, self.src, case, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
            self.q_choisir_stat(case, &format!("{PREFIXE}Equipes-Stat{k}"), k, VAR_STAT)?;
        }
        self.o.t.retirer(modele);
        Ok(())
    }

    /// une liste d'un seul élément (FM ne sait pas rendre une ligne de liste cliquable vers une variable)
    #[allow(clippy::too_many_arguments)]
    fn q_une_stat(&mut self, ou: i64, types: i64, modele: i64, variables: &Value, stat: i64, guid: &str, css: Css) -> Result<()> {
        let n = self.o.t.cloner_simple(types, ou, None)?;
        nommer(&mut self.o.t, n, "");
        self.q_neutre(n, css)?;
        sd_set(&mut self.o.t, n, "ValueVariables", variables.clone());
        fixer_stat(&mut self.o.t, n, stat)?;
        let sl = self.o.t.cloner(modele, n, None)?;
        self.q_neutre(sl, fus(souple(), css! { "align-self" => "stretch" }))?;
        sans_defiler(&mut self.o.t, sl, guid, 1, false);
        mettre(&mut self.o.t, sl, "pickingMode", Value::Int(0));
        Ok(())
    }

    // ---------- modèles libres
    /// passerelle de FM : `stats` = comp.TopTeamStat pour comp / type / stage
    fn q_stat_de(&mut self, racine: i64, css: Css) -> Result<i64> {
        let r = self.nomme(STAT, "StatBindings", racine, vec![])?;
        vider(&mut self.o.t, r);
        self.q_neutre(r, css)?;
        Ok(r)
    }

    /// la stat choisie : 1re équipe en grand, puis 2e à 5e
    pub(super) fn q_equipe_modele(&mut self) -> Result<()> {
        let racine = self.q_base(STAT, "Panneau", &["comp", "type", "stage"])?;
        let centre = || css! { "text-align" => "middle-center", "max-width" => pct(100.0), "flex-shrink" => 0 };
        let place = || css! { "align-self" => "center", "flex-shrink" => 0 };
        for x in &tailles(self.c) {
            let v = self.si_entier(racine, MODE_AFFICHAGE, x.op, x.mode)?;
            let c = self.colonne(v, css! { "height" => x.haut })?;
            let une = self.q_stat_de(c, fus(pleine(), css! { "overflow" => "hidden" }))?;
            let css = css! {
                "align-items" => "center", "justify-content" => "center", "padding-left" => 8, "padding-right" => 8, "overflow" => "hidden",
            };
            let zone = self.boite(une, fus(pleine(), css), &[&classe("carte")])?;
            let v = self.m_si(zone, "stats.Team", false, place())?;
            let rm = self.q_equipe_de(v, vec![])?;
            self.q_logo(rm, x.logo)?;
            self.texte_lie("stats.LongString", zone, &GRIS_LIGNE, fus(centre(), css! { "margin-top" => 4 }))?;
            let taille = || fus(centre(), css! { "font-size" => x.chiffre });
            let v = self.m_si(zone, "stats.Team", false, place())?;
            self.texte_lie("stats.StatValue.DisplayValue", v, &GROS_LIGNE, taille())?;
            let v = self.m_si(zone, "stats.Team", true, place())?;
            self.texte_fixe("-", v, &GROS, taille())?;
            self.texte_lie("stats.Team.Name", zone, &GROS_LIGNE, fus(centre(), css! { "font-size" => x.nom }))?;
            self.q_ouvrir_equipe(zone, "Une")?;
            self.q_suivantes(c, x.ligne[0])?;
        }
        Ok(())
    }

    /// les 5 premières de comp.TeamStats.Teams ; la 1re, déjà en grand au-dessus, est cachée derrière le bord du cadre
    fn q_suivantes(&mut self, parent: i64, haut: f64) -> Result<()> {
        let n = f64::from(SUIVANTES);
        let css = css! { "height" => n * haut, "flex-shrink" => 0, "align-self" => "stretch", "overflow" => "hidden" };
        let cadre = self.colonne(parent, css)?;
        let choix = self.copier(LISTE, "aiguillage", cadre, vec![], |t, r| typ(t, r) == "BindableSwitchElement")?;
        self.q_neutre(choix, pleine())?;
        // « - » de FM ; la liste
        let &[vide, sl] = self.o.t.enfants(choix).as_slice() else { return Err(absent(format!("{LISTE} : liste des équipes"))) };
        if typ(&self.o.t, sl) != "StreamedObjectList" {
            return Err(absent(format!("{LISTE} : liste des équipes")));
        }
        poser_classes(&mut self.o.t, vide, &[]);
        self.q_neutre(sl, fus(souple(), css! { "align-self" => "stretch" }))?;
        let liaison = self.o.t.sd(sl).and_then(|d| d.get("Binding")).cloned().unwrap_or(Value::None);
        let liaison = make_comparison_binding(&liaison, OP_EGAL, &["comp.TeamStats.Teams"], Some(SUIVANTES + 1))?;
        let t = &mut self.o.t;
        sans_defiler(t, sl, RANG.1, SUIVANTES as usize + 1, false);
        for (k, v) in [("AlternateRows", 1), ("UseRowIndex", 1), ("DynamicElements", 0)] {
            mettre(t, sl, k, Value::Int(v));
        }
        mettre(t, sl, "FixedElementSize", Value::Float(haut));
        mettre(t, sl, "Binding", liaison);
        let css = css! { "height" => (n + 1.0) * haut, "margin-top" => -haut, "flex-shrink" => 0, "align-self" => "stretch" };
        let decale = self.colonne(choix, css)?;
        self.o.t.deplacer(sl, decale, None)
    }

    /// 2e à 5e : rang, logo, nom, valeur
    pub(super) fn q_rang_equipe_modele(&mut self) -> Result<()> {
        let racine = self.q_base(LIGNE_FM, "Rang", &["stats"])?;
        // le n° de ligne donné par la liste (UseRowIndex)
        if let Some(l) = self.o.t.sd_mut(racine).and_then(|d| d.get_mut("Parameters")).and_then(Value::as_list_mut) {
            let mut p = l[0].clone();
            p.set("name", Value::from("rowindex"));
            poser(&mut p, &["type", "id"], Value::Int(0));
            p.set("isOptional", Value::Int(1));
            poser(&mut p, &["defaultValue", "m_scopeValue", "m_serializedData"], Value::from("Int|0|"));
            l.push(p);
        }
        let case = self.colonne(racine, css! { "align-self" => "stretch", "flex-shrink" => 0, "overflow" => "hidden" })?;
        poser_classes(&mut self.o.t, case, &[&classe("carte")]);
        for x in &tailles(self.c) {
            let [haut, cote, nom, val] = x.ligne;
            let v = self.si_entier(case, MODE_AFFICHAGE, x.op, x.mode)?;
            let c = self.rangee(v, css! { "height" => haut, "align-items" => "center", "padding-left" => 10, "padding-right" => 12 })?;
            let n = self.boite(c, css! { "width" => 22, "flex-shrink" => 0 }, &[])?;
            for k in 1..=SUIVANTES {
                let v = self.si_entier(n, "rowindex", OP_EGAL, k)?;
                self.texte_fixe(&(k + 1).to_string(), v, &GRIS, vec![])?;
            }
            let rm = self.q_equipe_de(c, css! { "flex-shrink" => 0, "margin-right" => 10 })?;
            self.q_logo(rm, cote)?;
            self.texte_lie("stats.Team.Name", c, &GROS_LIGNE, fus(souple(), css! { "font-size" => nom, "text-align" => "middle-left" }))?;
            let css = css! { "font-size" => val, "flex-shrink" => 0, "margin-left" => 8 };
            self.texte_lie("stats.StatValue.DisplayValue", c, &GROS_LIGNE, css)?;
        }
        self.q_ouvrir_equipe(case, "Rang")
    }

    /// une ligne du sélecteur : logo de la 1re équipe, stat, équipe, valeur ; le clic est posé par q_equipes
    pub(super) fn q_choix_equipe_modele(&mut self) -> Result<()> {
        let racine = self.q_base(STAT, "Choix", &["comp", "type", "stage"])?;
        let css = css! {
            "height" => HAUT_LIGNE, "align-self" => "stretch", "flex-direction" => "row", "align-items" => "center",
            "padding-left" => 12, "padding-right" => 12, "flex-shrink" => 0, "overflow" => "hidden",
        };
        let r = self.q_stat_de(racine, css)?;
        let css = css! { "width" => LOGO_LIGNE, "height" => LOGO_LIGNE, "flex-shrink" => 0, "margin-right" => 12 };
        let place = self.boite(r, css, &[])?;
        let v = self.m_si(place, "stats.Team", false, vec![])?;
        let rm = self.q_equipe_de(v, vec![])?;
        self.q_logo(rm, LOGO_LIGNE)?;
        let c = self.colonne(r, fus(souple(), css! { "align-self" => "stretch", "justify-content" => "center" }))?;
        self.texte_lie("stats.LongString", c, &FORT_LIGNE, css! { "flex-shrink" => 0 })?;
        self.texte_lie("stats.Team.Name", c, &GRIS_LIGNE, css! { "flex-shrink" => 0 })?;
        let css = css! { "font-size" => 20, "flex-shrink" => 0, "margin-left" => 8 };
        self.texte_lie("stats.StatValue.DisplayValue", r, &GROS_LIGNE, css)?;
        Ok(())
    }
}
