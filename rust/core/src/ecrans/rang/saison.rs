//! Mod StatsSaisons activé : le choix de la saison dans Data du championnat (essai Python essai_saison_classements v4, validé en jeu) et ses
//! briques, dont se servent aussi les pizzas. Un choix change les chiffres de tous les onglets, sur place.
//! - Toute la page demande ses listes avec la variable `stage` (-1 = saison en cours) ; 101 à 110 n'existent pas chez FM, le mod y met la saison
//!   d'avant, il y a 2 ans… La liste ne montre que les saisons gardées, par leur date : étapes 111 à 121 = autant de lignes que l'année de fin.
//! - Ce que FM ne donne que pour la saison en cours (`SeasonStatsList` : colonnes du grand tableau, pastille, 4 nuages, bulle) est caché dans une
//!   ancienne saison, jamais mélangé : tirets, message, points simples.

use super::fiche::{JOUEURS, T_LISTE};
use super::*;
use crate::ecrans::data_competition::DUO;
use crate::ecrans::data_equipe::{partout, CHOIX, ONGLET, TEXTE_FM};
use crate::hierarchie::index_de;

/// saison en cours, puis 10 anciennes
pub(super) const NOMBRE: i64 = 11;
pub(super) const HAUTEUR: i32 = 28;
pub(super) const DE_LA_COMPETITION: (&str, &str, i64) = ("playerstatslist", "comp.PlayerStats", T_LISTE);
/// Saisons.cs Dates
const DATE: i64 = 111;
const AN: &str = "uipickeran";
const SUITE: &str = "uipickeransuite";
const UN: &str = "uipickerun";
/// BindListItemsCountWithOffsetToDestination : nombre d'éléments - un entier, écrit si > 0
const FN_MOINS: &str = "523e163d2e75a2143977f997aa113482";
pub(super) const PAGE: &str = "CompetitionSitePlayerStatsDetailsCard";
const NUAGE: &str = "TeamReportTeamAnalyticsCard";
const POINT_JOUEUR: &str = "SmallNationFlagAndTextTableCell";
const POINT_SAISON: &str = "ProgressBarTextCell";
/// modèles de l'app dont une liste lit la ligne de saison du joueur (data_competition.rs : c_note, c_saison, c_point) ; vrai : hors du flux
const LIGNES: [(&str, bool); 3] = [("HierarchyPicWithTitleAndNumber", true), ("PlayerPortraitNamePriceCell", false), (POINT_JOUEUR, true)];
/// nuages dont un axe vient de la ligne de saison (rang dans data_competition.rs DUOS)
const DUOS_SAISON: [usize; 4] = [3, 6, 7, 8];
/// mêmes noms que l'essai Python : ce qu'il a posé se retire pareil
const NOS: &str = "UIPickerSaisonClassements-v";
const VERSION: i64 = 5;
const MARQUE: &str = "uipicker-saison-classements-feuille-";
const VAR: &str = "uipickersaison";
const LISTE: &str = "uipickersaisonliste";
/// à côté de « 18 équipes » du bandeau (data_competition.rs c_bandeau)
const PLACE: (i32, i32) = (236, 95);
const FOND: [f64; 4] = [0.10, 0.11, 0.14, 1.0];
const BORD: [f64; 4] = [0.35, 0.37, 0.42, 1.0];
const ACCENT: [f64; 4] = [0.93, 0.56, 0.08, 0.35];
const POINT: [f64; 4] = [0.93, 0.56, 0.08, 1.0];

fn nom(quoi: &str) -> String {
    format!("{NOS}{VERSION}-{quoi}")
}

fn bord() -> Css {
    css! { "background-color" => FOND, "border-width" => 1, "border-color" => BORD, "border-radius" => CARTE_ARRONDI }
}

/// la saison `n` est choisie : -1 a deux écritures chez FM
fn choisie(n: i64) -> (&'static str, i32, i64) {
    if n == 0 { ("stage", OP_INF_EGAL, 0) } else { ("stage", OP_EGAL, 100 + n) }
}

impl Dessin<'_> {
    /// montré si (donnée, opérateur, entier)
    pub(super) fn sa_vis(&mut self, parent: i64, (chemin, op, val): (&str, i32, i64), css: Css, nom: &str) -> Result<i64> {
        let v = self.p.si_entier(parent, chemin, op, val as i32)?;
        sans_clic(self.t(), v);
        nommer(self.t(), v, nom);
        self.regle(v, css)
    }

    /// une boîte qui prend la souris, avec survol et clic
    pub(super) fn sa_bouton(&mut self, cadre: i64, css: Css, nom: &str) -> Result<i64> {
        let base = css! {
            "position" => "absolute", "height" => HAUTEUR, "flex-direction" => "row", "align-items" => "center", "padding-left" => 12, "padding-right" => 10,
            "overflow" => "hidden",
        };
        let b = self.p.boite_en(cadre, fus(fus(base, bord()), css), &[], nom, None)?;
        regles_effets(&mut self.p.o, b, "")?;
        Ok(b)
    }

    /// chaque paire : cette donnée est copiée dans cette variable
    pub(super) fn sa_clic(&mut self, b: i64, nom: &str, paires: &[(&str, &str)]) -> Result<()> {
        let ev = self.p.dt_copies(paires);
        self.p.dt_bouton(b, nom, ev)
    }

    /// flèche vers le bas à droite du bouton : trois traits de plus en plus courts (le caractère manque dans certaines polices)
    pub(super) fn sa_fleche(&mut self, b: i64, nom: &str, paires: &[(&str, &str)]) -> Result<()> {
        self.boite(b, "", css! { "flex-grow" => 1 })?;
        let f = self.boite(b, "", css! { "flex-direction" => "column", "align-items" => "center", "flex-shrink" => 0 })?;
        for large in [10, 6, 2] {
            self.boite(f, "", css! { "width" => large, "height" => 2, "background-color" => [0.80, 0.82, 0.86, 1.0] })?;
        }
        self.sa_clic(b, nom, paires)
    }

    /// la liste ouverte tant que `variable` = 1 ; un clic à côté la ferme. En dernier dans `cadre` : dessinée par-dessus le reste
    pub(super) fn sa_liste(&mut self, cadre: i64, variable: &str, css: Css, nom: &str, fermer: &str) -> Result<i64> {
        let v = self.sa_vis(cadre, (variable, OP_EGAL, 1), partout(), nom)?;
        regles_effets(&mut self.p.o, v, "")?;
        let ev = self.p.dt_copies(&[("const.Zero", variable)]);
        let b = bouton_plein(&mut self.p.o, self.p.src, v, &format!("{}{fermer}", self.p.prefixe), ev)?;
        vider(self.t(), b); // pas d'éclair sur toute la page
        let base = css! { "position" => "absolute", "flex-direction" => "column", "padding" => 6 };
        self.p.boite(v, fus(fus(base, bord()), css), &[])
    }

    /// une ligne de la liste, en couleur quand elle est choisie
    pub(super) fn sa_choix(&mut self, liste: i64, choisi: (&str, i32, i64), css: Css) -> Result<i64> {
        let base = css! { "flex-shrink" => 0, "overflow" => "hidden", "border-radius" => CARTE_ARRONDI };
        let c = self.p.boite(liste, fus(base, css), &[])?;
        let v = self.sa_vis(c, choisi, partout(), "")?;
        calque(&mut self.p.o, self.p.src, v, "", css! { "background-color" => ACCENT }, &[])?;
        Ok(c)
    }

    pub(super) fn sa_aide(&mut self, liste: i64, plus: &[String]) -> Result<()> {
        let mut l = vec![
            self.p.tx("Saisons enregistrées par le mod.", "Seasons recorded by the mod."),
            self.p.tx("Jouée avant le mod : pas enregistrée.", "Played before the mod: not recorded."),
        ];
        l.extend(plus.iter().cloned());
        for x in l {
            self.p.texte_fixe(&x, liste, &["body-sm", GRIS_CLASSE], css! { "margin-left" => 12, "margin-top" => 4, "flex-shrink" => 0 })?;
        }
        Ok(())
    }

    /// « 2031/32 » si le mod garde cette saison pour la compétition au bout d'un des `chemins` (essayés dans l'ordre), sinon rien (0 px) ; la
    /// saison en cours a toujours un texte, `bouton` en donne un aux autres (saison choisie, puis joueur changé)
    pub(super) fn sa_date(&mut self, parent: i64, ans: i64, chemins: &[Vec<(&str, &str, i64)>], css: Css, bouton: bool) -> Result<()> {
        let raide = || css! { "flex-shrink" => 0 };
        let en_cours = if ans == 0 { format!(" {}", self.p.tx("(en cours)", "(current)")) } else { String::new() };
        let mut c = parent;
        for chemin in chemins {
            let vars = [("type", "Int|1|".to_string()), ("stage", format!("Int|{}|", DATE + ans)), (UN, "Int|1|".into()), ("nextseason", "Bool|0|".into())];
            let mut h = self.variables(c, &vars)?;
            self.regle(h, raide())?;
            for &m in chemin {
                h = self.f_renvoi(h, m)?;
                self.regle(h, raide())?;
            }
            let mut moins = [JOUEURS, UN, AN].map(arg_chemin).to_vec();
            moins.push(arg(T_BOOL, &[1]));
            h = self.regler(h, &[AN, SUITE], vec![calcul::nombre(JOUEURS, SUITE, true), fonction(FN_MOINS, &moins)])?;
            self.regle(h, raide())?;
            let v = self.sa_vis(h, (AN, OP_SUP, 0), raide(), "")?;
            let b = self.boite(v, "", fus(raide(), css.clone()))?;
            let x = self.p.texte_fixe("", b, &TEXTE_FM, vec![])?;
            self.f_nombres(x, &format!("20[%number#1]/[%number#2]{en_cours}"), &[AN, SUITE]);
            c = self.sa_vis(h, (AN, OP_INF_EGAL, 0), raide(), "")?;
        }
        if ans == 0 || bouton {
            let x = if ans == 0 { self.p.tx("Saison en cours", "Current season") } else { self.p.tx("Saison pas gardée", "Season not kept") };
            let b = self.boite(c, "", fus(raide(), css))?;
            self.p.texte_fixe(&x, b, &TEXTE_FM, vec![])?;
        }
        Ok(())
    }

    // ---------- Data du championnat
    /// en dernier dans chacune des 3 tailles de la page
    pub(super) fn sa_page(&mut self) -> Result<()> {
        let avant = tailles_feuille(&self.p.o, MARQUE);
        let prefixe = std::mem::replace(&mut self.p.prefixe, "UIPickerSaisonClassements");
        let t = self.t();
        let onglets = trouves(t, 3, "onglets de la page Data", |t, r| typ(t, r) == "BindableSwitchElement" && t.liaison(r, "Binding").as_deref() == Some(ONGLET))?;
        let a = |t: &Modele, r: i64, n: &str| {
            t.sd(r).and_then(|d| d.get("ValueVariables")).and_then(Value::as_list).unwrap_or(&[]).iter().any(|x| txt(x, "m_name") == n)
        };
        let v = trouves(t, 1, "variables de la page Data", |t, r| typ(t, r) == "BindingVariables" && a(t, r, "stage") && a(t, r, ONGLET))?[0];
        if let Some(l) = t.sd_mut(v).and_then(|d| d.get_mut("ValueVariables")).and_then(Value::as_list_mut) {
            l.push(variable(LISTE, "Int|0|"));
            l.extend((0..NOMBRE).map(|n| variable(&format!("{VAR}{n}"), &format!("Int|{}|", if n == 0 { -1 } else { 100 + n }))));
        }
        for o in onglets {
            let cadre = self.t().parent_de(o).ok_or_else(|| absent(PAGE))?;
            self.sa_selecteur(cadre)?;
        }
        self.p.prefixe = prefixe;
        self.sa_marquer(&avant)
    }

    fn sa_marquer(&mut self, avant: &str) -> Result<()> {
        let t = self.t();
        let r = premier(t, None, |r| t.nom(r).starts_with(NOS)).ok_or_else(|| absent("choix de la saison"))?;
        ajouter_classes(t, r, &[avant]);
        Ok(())
    }

    fn sa_selecteur(&mut self, cadre: i64) -> Result<()> {
        let chemins = [vec![DE_LA_COMPETITION]];
        let b = self.sa_bouton(cadre, css! { "left" => PLACE.0, "top" => PLACE.1, "width" => 190 }, &nom("bouton"))?;
        for n in 0..NOMBRE {
            let v = self.sa_vis(b, choisie(n), css! { "flex-shrink" => 0 }, "")?;
            self.sa_date(v, n, &chemins, vec![], true)?;
        }
        self.sa_fleche(b, "Ouvrir", &[("const.One", LISTE)])?;
        let place = css! { "left" => PLACE.0, "top" => PLACE.1 + HAUTEUR + 4, "width" => 290 };
        let p = self.sa_liste(cadre, LISTE, place, &nom("liste"), "Fermer")?;
        for n in 0..NOMBRE {
            let c = self.sa_choix(p, choisie(n), vec![])?;
            self.sa_date(c, n, &chemins, css! { "height" => HAUTEUR, "padding-left" => 12, "justify-content" => "center" }, false)?;
            self.sa_clic(c, &n.to_string(), &[(&format!("{VAR}{n}"), "stage"), ("const.Zero", LISTE)])?;
        }
        let aide = self.p.tx("Tirets : seulement pour la saison en cours.", "Dashes: current season only.");
        self.sa_aide(p, &[aide])
    }

    /// la liste des lignes de saison n'est construite que pour la saison en cours
    fn sa_ligne(&mut self, hors_flux: bool) -> Result<()> {
        let listes = trouves(self.t(), if hors_flux { 1 } else { 10 }, "ligne de saison", |t, r| typ(t, r) == "WrappedObjectList")?;
        for l in listes {
            let parent = self.t().parent_de(l).ok_or_else(|| absent("ligne de saison"))?;
            let i = index_de(self.t(), parent, l);
            let css = if hors_flux {
                css! { "position" => "absolute", "left" => 0, "top" => 0, "width" => 1, "height" => 0 }
            } else {
                css! { "flex-direction" => "column", "flex-shrink" => 0 }
            };
            let v = self.sa_vis(parent, ("stage", OP_INF_EGAL, 0), css, &nom("enveloppe"))?;
            self.t().deplacer(v, parent, Some(i))?;
            self.t().deplacer(l, v, None)?;
        }
        Ok(())
    }

    /// Le point d'un joueur sans sa ligne de saison : mêmes places, une couleur, pas de bulle. Petit : FM relit ce modèle pour chaque joueur
    fn sa_point(&mut self) -> Result<()> {
        let mut s = self.p.c.actuel(POINT_SAISON)?;
        let quoi = || absent("point d'un nuage");
        let est = |t: &Modele, r: i64| {
            typ(t, r) == "BindingRemapper" && t.enfants(r).first().is_some_and(|&k| t.liaison(k, "Binding").as_deref() == Some(DUO))
        };
        let rm = trouves(&s.t, 1, "point d'un nuage", est)?[0];
        let sw = *s.t.enfants(rm).first().ok_or_else(quoi)?;
        let duos = s.t.enfants(sw);
        if duos.len() != 10 {
            return Err(absent("les 10 nuages"));
        }
        for i in DUOS_SAISON {
            vider(&mut s.t, duos[i]);
        }
        for r in s.t.parcours(Some(rm)) {
            if existe(&s.t, r) && typ(&s.t, r) == "Tooltip" {
                s.t.retirer(r);
            }
        }
        let mut ronds: Vec<i64> = Vec::new();
        for mut r in s.t.parcours(Some(rm)) {
            if !s.t.classes(r).iter().any(|c| c.contains("position-type")) {
                continue;
            }
            let mut p = s.t.parent_de(r).ok_or_else(quoi)?;
            while typ(&s.t, p) == "SIVisible" {
                r = p;
                p = s.t.parent_de(r).ok_or_else(quoi)?;
            }
            if !ronds.contains(&p) {
                ronds.push(p);
            }
        }
        for &r in &ronds {
            vider(&mut s.t, r);
            nommer(&mut s.t, r, "rond");
        }
        let haut = self.t().racine().and_then(|h| self.p.o.t.enfants(h).first().copied()).ok_or_else(quoi)?;
        let css = css! { "position" => "absolute", "left" => 0, "top" => 0, "width" => 0, "height" => 0 };
        let v = self.sa_vis(haut, ("stage", OP_SUP, 0), css, &nom("point"))?;
        let n = self.p.greffer(&s, rm, v, vec![])?;
        for r in self.t().parcours(Some(n)) {
            if self.t().nom(r) == "rond" {
                nommer(self.t(), r, "");
                self.boite(r, "", fus(partout(), css! { "background-color" => POINT, "border-radius" => 19 }))?;
            }
        }
        Ok(())
    }

    fn sa_nuage(&mut self) -> Result<()> {
        let sw = trouves(self.t(), 1, "choix des nuages", |t, r| typ(t, r) == "BindableSwitchElement" && t.liaison(r, "Binding").as_deref() == Some(CHOIX))?[0];
        let cases = self.t().enfants(sw);
        let texte = self.p.tx(
            "Nuage impossible pour une ancienne saison : choisis-en un autre avec le crayon.",
            "This chart is not available for a past season: pick another one with the pencil.",
        );
        for i in DUOS_SAISON {
            let case = *cases.get(i).ok_or_else(|| absent("les 10 nuages"))?;
            let css = fus(partout(), css! { "align-items" => "center", "justify-content" => "center" });
            let v = self.sa_vis(case, ("stage", OP_SUP, 0), css, &nom("message"))?;
            self.p.texte_fixe(&texte, v, &TEXTE_FM, vec![])?;
        }
        Ok(())
    }
}

fn trouves(t: &Modele, combien: usize, quoi: &str, pred: impl Fn(&Modele, i64) -> bool) -> Result<Vec<i64>> {
    let l: Vec<i64> = t.parcours(None).into_iter().filter(|&r| pred(t, r)).collect();
    if l.len() == combien { Ok(l) } else { Err(absent(format!("{quoi} ({} au lieu de {combien})", l.len()))) }
}

/// vrai si quelque chose a été enlevé
pub(super) fn defaire(o: &mut Ouvert) -> Result<bool> {
    let t = &mut o.t;
    let nos: Vec<i64> = t.parcours(None).into_iter().filter(|&r| t.nom(r).starts_with(NOS)).collect();
    let tailles: Vec<Vec<usize>> = nos.iter().flat_map(|&r| t.classes(r)).filter_map(|c| lire_tailles(&c, MARQUE)).collect();
    for &v in &nos {
        if let (Some(p), true) = (t.parent_de(v), t.nom(v).ends_with("-enveloppe")) {
            let i = index_de(t, p, v);
            for (k, r) in t.enfants(v).into_iter().enumerate() {
                t.deplacer(r, p, Some(i + k))?;
            }
        }
        if existe(t, v) {
            t.retirer(v);
        }
    }
    for r in t.parcours(None) {
        if let Some(l) = t.sd_mut(r).and_then(|d| d.get_mut("ValueVariables")).and_then(Value::as_list_mut) {
            l.retain(|x| !txt(x, "m_name").starts_with(VAR));
        }
    }
    for l in tailles {
        rendre_feuille(o, &l);
    }
    Ok(!nos.is_empty())
}

/// les cellules et le nuage ; la page elle-même : `data::installer`. `src` None : retirer
pub(super) fn installer(c: &Contexte, src: Option<&Sources>) -> Result<Partie> {
    let (mut msgs, mut ecrits) = (Vec::new(), Vec::new());
    let la = a_prefixe(&c.actuel(PAGE)?.t, crate::ecrans::data_competition::PREFIXE);
    let src = src.filter(|_| c.mod_stats && la);
    for (modele, ligne) in std::iter::once((NUAGE, None)).chain(LIGNES.map(|(m, h)| (m, Some(h)))) {
        let Some(mut o) = c.l.ouvrir(modele, false)? else { continue };
        let sale = defaire(&mut o)?;
        let Some(src) = src else {
            if sale {
                ecrits.extend(ecrire(o, None)?);
            }
            continue;
        };
        let avant = tailles_feuille(&o, MARQUE);
        let mut d = Dessin::new(c, src, o);
        match ligne {
            Some(hors_flux) => d.sa_ligne(hors_flux)?,
            None => d.sa_nuage()?,
        }
        if modele == POINT_JOUEUR {
            d.sa_point()?;
        }
        d.sa_marquer(&avant)?;
        ecrits.extend(ecrire(d.p.o, None)?);
    }
    if !ecrits.is_empty() {
        msgs.push(if src.is_some() { "Data du championnat : choix de la saison" } else { "Data du championnat : choix de la saison retiré" }.into());
    }
    Ok((msgs, ecrits))
}
