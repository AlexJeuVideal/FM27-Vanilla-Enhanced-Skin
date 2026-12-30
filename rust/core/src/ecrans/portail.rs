//! Portail > Vue d'ensemble, version moderne (essais Python portail_centre v14 et portail_tuiles v3).
//! Bloc central : match en vedette (ou autres confrontations), calendrier, classement / programme / actualités et
//! statistiques des joueurs et des équipes. Tuiles de droite et Messages : même fond, tuiles utiles d'abord.
//! - Sélection nationale ou entraîneur sans club : contenu d'origine de FM, dans une tuile.
//! - PortalAdaptiveContentMinResBlock (très petites fenêtres) : pas touché.
//! Ici : la page, les cas particuliers et les tailles ; les morceaux sont dans portail/.
//! Pas de version classique du skin : retiré = l'écran de FM.

use super::dynamique::{origine, poser_si};
use super::prets::RAPPORT;
use super::*;
use crate::hierarchie::OP_SUP;
use crate::staff::path_arg;

mod equipes;
mod infos;
mod joueurs;
mod rencontre;
pub(crate) use rencontre::{CELLULE_COMP, DROITE_A_GAUCHE, FORCE_CLUB, GAUCHE_A_DROITE, NUL, RAPPORT_MATCH, ROUGE, VERT};
mod style;
pub(crate) use infos::NOMBRES;
pub(crate) use joueurs::{Taille, Top, CLUB_CELLULE};
pub(crate) use rencontre::texte_inclus;
pub(crate) use style::{ALTERNEE, CHOISIE, SURVOL};
mod tuiles;

const VERSION: i64 = 19;
/// affichage Large de FM (x 1,5) : contenu réduit
const ZOOM_LARGE: f64 = 0.75;
/// option « portail_texte » : texte 25 % plus gros en Large. Place comptée en 16:9 (844 px de haut, 870 de large) : au-delà,
/// les 10 stats sont coupées
const ZOOM_LISIBLE: f64 = 0.9375;
/// px, le match ; matchs joués et à venir du calendrier ; part du classement et des statistiques
const LISIBLE_MATCH: f64 = 230.0;
const LISIBLE_FRISE: [(&str, i32); 2] = [("previousamount", 2), ("futureamount", 3)];
const LISIBLE_PARTS: [f64; 2] = [45.0, 55.0];
pub const OPTION_TEXTE: &str = "portail_texte";
const LISIBLE: &str = "grand";
/// match : part de la hauteur (%), puis bornes en px ; le reste va au classement et aux statistiques
const HAUT_MATCH: (f64, f64, f64) = (25.5, 250.0, 330.0);
const HAUT_CALENDRIER: f64 = 190.0;

pub const BUNDLES: &[&str] = &["ui-tileslayouts_assets_all.bundle", "ui-tableviews_assets_all.bundle"];
const BLOC: &str = "PortalAdaptiveContentBlock";
const PREFIXE: &str = "UIPickerPortail";
/// fond et bord du bloc, dans son modèle inclus
const CADRE_FM: &str = "layout-block-base-container";
const VUE_PROGRAMME: &str = "PortalFixtureScheduleTableViewSettings";
/// px (50 chez FM : « 20:… »)
const TEMPS: f64 = 72.0;
const SANS_CLUB: &str = "human.IsUnemployed";
const CLUB: i64 = 1145176067;
const EQUIPE: i64 = 1145176088;
pub(super) const COMPETITION: i64 = 1145176089;
const RENCONTRE: i64 = 1718188148;

const GRIS: [&str; 2] = ["body-sm", "global-text-secondary"];
const GRIS_LIGNE: [&str; 4] = ["body-sm", "global-text-secondary", "content-no-wrap", "content-ellipsis"];
const FORT: [&str; 2] = ["body-sm-strong", "global-text-primary"];
const FORT_LIGNE: [&str; 4] = ["body-sm-strong", "global-text-primary", "content-no-wrap", "content-ellipsis"];
const PETIT_LIGNE: [&str; 4] = ["body-sm", "global-text-primary", "content-no-wrap", "content-ellipsis"];
const GROS: [&str; 2] = ["heading-xl", "global-text-primary"];
const GROS_LIGNE: [&str; 4] = ["heading-xl", "global-text-primary", "content-no-wrap", "content-ellipsis"];

fn lisible(c: &Contexte) -> bool {
    (c.option)(OPTION_TEXTE).as_deref() == Some(LISIBLE)
}

fn souple() -> Css {
    css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "min-height" => 0 }
}

fn pleine() -> Css {
    fus(souple(), css! { "align-self" => "stretch", "flex-direction" => "column" })
}

pub(crate) fn nommer(t: &mut Modele, r: i64, nom: &str) {
    mettre(t, r, "name", Value::from(nom));
}

/// champ de l'élément + son drapeau « posé »
pub(crate) fn mettre(t: &mut Modele, r: i64, champ: &str, v: Value) {
    sd_set(t, r, champ, v);
    sd_set(t, r, &format!("{champ}_UxmlAttributeFlags"), Value::Int(1));
}

fn sans_marges(t: &mut Modele, r: i64) {
    garder_classes(t, r, |c| !c.starts_with("margin-") && !c.starts_with("padding-"));
}

pub(super) fn px(v: f64) -> (i64, Value) {
    (3, mapv(vec![("unit", Value::Int(1)), ("value", Value::Float(v))]))
}

/// variable du thème de FM : lue dans une règle seulement, pas dans un style intégré
pub(crate) fn var(nom: &str) -> Vec<(i64, Value)> {
    vec![(1, Value::Int(1)), (2, Value::Float(1.0)), (8, Value::from(nom))]
}

pub(crate) type Prop = (i64, Vec<(i64, Value)>);

/// Règle « a b > c » dans la feuille du modèle : (« .classe:survol », « #nom » ou « * » ; enfant direct ?)
pub(crate) fn regle(o: &mut Ouvert, etapes: &[(&str, bool)], props: Vec<Prop>, perso: Option<(&str, f64)>, bonus: i64) -> Result<()> {
    let mut props: Regle = props.into_iter().map(|(id, v)| (id, String::new(), v)).collect();
    if let Some((nom, v)) = perso {
        props.push((-1, nom.to_string(), vec![(2, Value::Float(v))]));
    }
    let i = o.f.ajouter_regle(&props)?;
    let parties: Vec<Vec<(&str, i64)>> = etapes
        .iter()
        .map(|(s, _)| {
            let mut m = s.split(':');
            let tete = m.next().unwrap_or("");
            let debut = match tete.as_bytes().first() {
                Some(b'#') => (&tete[1..], 6),
                Some(b'*') => (tete, 1),
                _ => (&tete[1..], 3),
            };
            std::iter::once(debut).chain(m.map(|e| (e, 4))).collect()
        })
        .collect();
    let poids: i64 = parties.iter().flatten().map(|p| if p.1 == 6 { 100 } else { 10 }).sum();
    let refs: Vec<&[(&str, i64)]> = parties.iter().map(Vec::as_slice).collect();
    selecteur(o, i, poids + bonus, &refs);
    let Some(r) = o.f.valeur.get_mut("m_Rules").and_then(Value::as_list_mut).and_then(|l| l.get_mut(i)) else {
        return Err(absent("règle"));
    };
    for p in r.get_mut("m_Properties").and_then(Value::as_list_mut).into_iter().flatten() {
        let Some(v) = p.get_mut("m_Values").and_then(Value::as_list_mut) else { continue };
        if v.last().and_then(|x| x.get("m_ValueType")).and_then(Value::as_i64) == Some(8) {
            v[0].set("m_ValueType", Value::Int(10)); // fonction var()
        }
    }
    let sel = r.get_mut("m_ComplexSelectors").and_then(Value::as_list_mut).and_then(|l| l.first_mut());
    for (k, x) in sel.and_then(|s| s.get_mut("m_Selectors")).and_then(Value::as_list_mut).into_iter().flatten().enumerate() {
        if k > 0 && etapes[k].1 {
            x.set("m_PreviousRelationship", Value::Int(1));
        }
    }
    Ok(())
}

/// les n° de stats d'une liste de FM (« …"m_value":[27,2,…] ») et la même avec d'autres n°
pub(crate) fn stats_de(t: &Modele, r: i64) -> Result<Vec<i64>> {
    let (_, l, _) = decoupe(t, r)?;
    l.split(',').map(|x| x.trim().parse().map_err(|_| absent("liste des stats"))).collect()
}

fn decoupe(t: &Modele, r: i64) -> Result<(String, String, String)> {
    const CLE: &str = "\"m_value\":[";
    let s = t
        .sd(r)
        .and_then(|d| d.get("ValueVariables"))
        .and_then(Value::as_list)
        .and_then(|l| l.first())
        .and_then(|v| va(v, &["m_scopeValue", "m_serializedData"]))
        .and_then(Value::as_str)
        .ok_or_else(|| absent("liste des stats"))?;
    let i = s.find(CLE).ok_or_else(|| absent("liste des stats"))? + CLE.len();
    let j = i + s[i..].find(']').ok_or_else(|| absent("liste des stats"))?;
    Ok((s[..i].into(), s[i..j].into(), s[j..].into()))
}

pub(crate) fn fixer_stat(t: &mut Modele, r: i64, stat: i64) -> Result<()> {
    let (a, _, b) = decoupe(t, r)?;
    let v = t.sd_mut(r).and_then(|d| d.get_mut("ValueVariables")).and_then(Value::as_list_mut).and_then(|l| l.first_mut());
    poser(v.ok_or_else(|| absent("liste des stats"))?, &["m_scopeValue", "m_serializedData"], Value::from(format!("{a}{stat}{b}")));
    Ok(())
}

/// variables d'un BindingVariables : un seul entier
fn variable_entiere(t: &mut Modele, r: i64, nom: &str) {
    let v = mapv(vec![("m_serializedData", Value::from("Int|0|"))]);
    sd_set(t, r, "ValueVariables", Value::List(vec![mapv(vec![("m_name", Value::from(nom)), ("m_scopeValue", v)])]));
}

/// liste de FM sans barre ni défilement, ses lignes = le modèle `guid`
pub(super) fn sans_defiler(t: &mut Modele, liste: i64, guid: &str, nombre: usize, barres: bool) {
    mettre(t, liste, "SetIgnorePickingMode", Value::Int(0));
    mettre(t, liste, "NumPreviewElements", Value::Int(nombre as i64));
    if !barres {
        const JAMAIS: i64 = 2;
        mettre(t, liste, "VerticalScrollerVisibility", Value::Int(JAMAIS));
        mettre(t, liste, "HorizontalScrollerVisibility", Value::Int(JAMAIS));
    }
    let mut modele = t.sd(liste).and_then(|d| d.get("RowTemplate")).cloned().unwrap_or_else(Value::map);
    modele.set("m_AssetGUID", Value::from(guid));
    mettre(t, liste, "RowTemplate", modele);
}

impl P<'_> {
    fn q_sous(&self, racine: i64, quoi: &str, pred: impl Fn(&Modele, i64) -> bool) -> Result<i64> {
        self.cherche(Some(racine), &format!("{BLOC} : {quoi}"), pred)
    }

    fn q_racine(&self) -> Result<i64> {
        self.o.t.racine().and_then(|r| self.o.t.enfants(r).first().copied()).ok_or_else(|| absent("racine"))
    }

    /// SIVisible étendu sur « entier OP valeur »
    fn q_plein_si(&mut self, parent: i64, chemin: &str, val: i32) -> Result<i64> {
        let v = self.si_entier(parent, chemin, OP_EGAL, val)?;
        etendu(&mut self.o, v)
    }

    // ---------- la page
    fn q_construire(&mut self, nom: &str, classe: &str) -> Result<()> {
        let original = self.cherche(None, &format!("{BLOC} : contenu"), |t, r| typ(t, r) == "ExpandableContentElement")?;
        let rangee = self.o.t.parent_de(original).ok_or_else(|| absent(BLOC))?;
        let nation = self.du_nom(None, "IsNation")?;
        let racine = self.q_racine()?;
        ajouter_classes(&mut self.o.t, racine, &[classe]);
        self.q_sans_cadre(classe)?;
        regles_effets(&mut self.o, racine, "")?;

        // avec un club : notre page ; sélection : FM. Sans club : FM
        let avec = self.m_si(rangee, SANS_CLUB, true, souple())?;
        let aiguillage = self.o.t.cloner(nation, avec, None)?;
        vider(&mut self.o.t, aiguillage);
        self.style(aiguillage, fus(souple(), css! { "align-self" => "stretch" }))?;
        let nous = self.boite_en(aiguillage, fus(souple(), css! { "align-self" => "stretch" }), &[], nom, None)?;
        sd_set(&mut self.o.t, nous, "name_UxmlAttributeFlags", Value::Int(1));
        // deux copies du contenu de FM, APRÈS l'original et notre page : `du_nom` prend le premier trouvé, et nos morceaux
        // passent de l'original à la page
        let copies = [self.o.t.cloner(original, rangee, None)?, self.o.t.cloner(original, rangee, None)?];
        let intact = self.o.t.parcours(Some(copies[0])).len();
        self.q_page(nous)?;
        if copies.iter().any(|c| self.o.t.parcours(Some(*c)).len() != intact) {
            return Err(absent(format!("{BLOC} : copie de FM retouchée par erreur, un morceau")));
        }
        self.o.t.retirer(original);
        let sans = self.m_si(rangee, SANS_CLUB, false, souple())?;
        for (copie, place) in copies.into_iter().zip([aiguillage, sans]) {
            let tu = self.tuile(place, fus(souple(), css! { "margin-bottom" => 0 }))?;
            self.o.t.deplacer(copie, tu, None)?;
        }
        Ok(())
    }

    /// une page par taille d'affichage : normale, ou agrandie puis réduite (Large)
    fn q_page(&mut self, cadre: i64) -> Result<()> {
        let z = if lisible(self.c) { ZOOM_LISIBLE } else { ZOOM_LARGE };
        let v = self.si_entier(cadre, MODE_AFFICHAGE, OP_SUP, 0)?;
        let v = etendu(&mut self.o, v)?;
        let plein = css! { "position" => "absolute", "left" => 0, "right" => 0, "top" => 0, "bottom" => 0, "flex-direction" => "column" };
        let normal = self.boite(v, plein, &[])?;
        self.q_remplir(normal)?;
        let large = self.q_plein_si(cadre, MODE_AFFICHAGE, 0)?;
        let copie = self.o.t.cloner(normal, large, None)?;
        regle_vide(&mut self.o.t, copie);
        if lisible(self.c) {
            self.q_lisible(copie)?;
        }
        let (marge, cote) = (pct((1.0 - 1.0 / z) * 50.0), pct(100.0 / z));
        let css = css! {
            "position" => "absolute", "left" => marge.clone(), "top" => marge, "width" => cote.clone(), "height" => cote,
            "flex-direction" => "column",
        };
        self.style(copie, css)?;
        self.echelle(copie, z, z)
    }

    /// page Large de l'option « texte plus grand » : moins de matchs, plus de place aux statistiques
    fn q_lisible(&mut self, page: i64) -> Result<()> {
        let parties = || absent(format!("{BLOC} : parties de la page"));
        let &[rencontre, calendrier, bas] = self.o.t.enfants(page).as_slice() else { return Err(parties()) };
        let &[gauche, droite] = self.o.t.enfants(bas).as_slice() else { return Err(parties()) };
        self.style(rencontre, css! { "min-height" => LISIBLE_MATCH })?;
        for (r, part) in [gauche, droite].into_iter().zip(LISIBLE_PARTS) {
            self.style(r, css! { "flex-grow" => part })?;
        }
        let mut n = 0;
        for r in self.o.t.parcours(Some(calendrier)) {
            for x in self.o.t.sd_mut(r).and_then(|d| d.get_mut("ValueVariables")).and_then(Value::as_list_mut).into_iter().flatten() {
                if let Some((_, v)) = LISIBLE_FRISE.iter().find(|f| f.0 == txt(x, "m_name")) {
                    poser(x, &["m_scopeValue", "m_serializedData"], Value::from(format!("Int|{v}|")));
                    n += 1;
                }
            }
        }
        if n == LISIBLE_FRISE.len() { Ok(()) } else { Err(parties()) }
    }

    fn q_remplir(&mut self, page: i64) -> Result<()> {
        let haut = || css! { "flex-shrink" => 0, "align-self" => "stretch", "flex-direction" => "column", "margin-bottom" => TUILE_ECART };
        let (part, min, max) = HAUT_MATCH;
        let b = self.boite(page, fus(haut(), css! { "height" => pct(part), "min-height" => min, "max-height" => max }), &[])?;
        self.q_match(b)?;
        let b = self.boite(page, fus(haut(), css! { "height" => HAUT_CALENDRIER }), &[])?;
        self.q_calendrier(b)?;
        let bas = self.boite(page, fus(souple(), css! { "flex-direction" => "row", "align-self" => "stretch" }), &[])?;
        let css = css! { "align-self" => "stretch", "margin-right" => TUILE_ECART, "flex-direction" => "column" };
        let g = self.boite(bas, fus(souple(), css), &[])?;
        let gauche = self.tuile(g, fus(souple(), css! { "margin-bottom" => 0 }))?;
        let d = self.boite(bas, fus(souple(), css! { "align-self" => "stretch" }), &[])?;
        self.q_stats(d)?; // prend le menu en premier
        self.q_gauche(gauche)
    }

    /// Classement (ouvert d'abord ; même menu que les joueurs), Programme des rencontres de FM, Actualités
    fn q_gauche(&mut self, tuile: i64) -> Result<()> {
        let noms = [self.tx("Classement", "Table"), self.tx("Programme", "Schedule"), self.tx("Actualités", "News")];
        let css = css! { "position" => "absolute", "top" => 6, "left" => 12, "height" => 36, "align-items" => "center" };
        let &[classement, programme, actus] = self.q_onglets(tuile, &noms, css, 46.0)?.as_slice() else { return Err(absent("onglets")) };
        let css = css! { "align-self" => "stretch", "flex-direction" => "column", "padding" => 12, "padding-top" => 0 };
        let zone = self.boite(programme, fus(souple(), css), &[])?;
        self.copier(BLOC, "programme des rencontres", zone, vec![], |t, r| {
            typ(t, r) == "BindingVariables" && t.parent_de(r).is_some_and(|p| t.nom(p) == "FixtureSchedule")
        })?;
        // l'onglet donne déjà le titre ; à sa place, le menu de compétition pour le classement
        let place = self.q_competition(classement)?;
        self.q_actus(actus)?;
        let menu = self.nomme(BLOC, "CompetitionNameVisible", place, vec![])?;
        self.q_menu_propre(menu, false)?;
        // déjà dans une tuile : pas de deuxième fond
        for page in [classement, actus] {
            for r in self.o.t.parcours(Some(page)) {
                garder_classes(&mut self.o.t, r, |c| c != FOND_TUILE);
            }
        }
        Ok(())
    }

    /// le bloc de FM n'a plus ni fond ni bord : nos tuiles se suffisent (règle limitée à cette page)
    fn q_sans_cadre(&mut self, classe: &str) -> Result<()> {
        let id = |n: String| crate::styles::propriete(&n).map(|p| p.0).ok_or_else(|| absent(n));
        let mut props: Vec<Prop> = vec![(FOND_ID, vec![(4, Value::from([0.0, 0.0, 0.0, 0.0]))])];
        for cote in ["left", "right", "top", "bottom"] {
            props.push((id(format!("border-{cote}-width"))?, vec![px(0.0)]));
            props.push((id(format!("padding-{cote}"))?, vec![px(0.0)]));
        }
        for cible in [CADRE_FM, "states-templates-tile-content"] {
            regle(&mut self.o, &[(&format!(".{classe}"), false), (&format!(".{cible}"), false)], props.clone(), None, 0)?;
        }
        Ok(())
    }
}

// ------------------------------------------------------------------------------------------------- commandes
fn marque(t: &Modele) -> bool {
    a_prefixe(t, PREFIXE)
}

type Gabarit = (&'static str, fn(&mut P) -> Result<()>);
/// modèles que FM ne cite nulle part, réécrits pour nos listes
const GABARITS: [Gabarit; 8] = [
    (rencontre::CASE.0, |p| p.q_carte_modele()),
    (rencontre::FORME.0, |p| p.q_forme_modele()),
    (infos::LIGNE.0, |p| p.q_ligne_modele(infos::HAUT_LIGNE, infos::PHOTO).map(|_| ())),
    (joueurs::HAUT.0, |p| p.q_panneau_modele(&joueurs::top(p.c))),
    (joueurs::LIGNE.0, |p| p.q_rang_joueur_modele(&joueurs::top(p.c))),
    (equipes::PANNEAU.0, |p| p.q_equipe_modele()),
    (equipes::CHOIX.0, |p| p.q_choix_equipe_modele()),
    (equipes::RANG.0, |p| p.q_rang_equipe_modele()),
];

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let suite = if lisible(c) { "-grand" } else { "" };
    let nom = c.version("UIPickerPortailCentre", VERSION) + suite;
    let (tuiles_posees, mut ecrits) = tuiles::fondre(c)?;
    let deja = a_nom(&c.actuel(BLOC)?.t, &nom);
    if !deja {
        let src = c.sources()?;
        let mut poser = |modele: &'static str, f: &dyn Fn(&mut P) -> Result<()>| -> Result<()> {
            let mut p = P { remap_de: Some(RAPPORT), ..P::new(c.original(modele, &marque)?, &src, c, PREFIXE) };
            f(&mut p)?;
            ecrits.extend(ecrire_plein(p.o, &src)?);
            Ok(())
        };
        poser(BLOC, &|p| p.q_construire(&nom, &format!("uipicker-portail-centre-v{VERSION}{suite}")))?;
        for (modele, f) in GABARITS {
            poser(modele, &f)?;
        }
    }
    let etat = if deja && !tuiles_posees { "déjà posé" } else { "posé" };
    Ok((true, vec![format!("Portail moderne : {etat}")], ecrits))
}

pub fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    let modeles: Vec<&str> = std::iter::once(BLOC).chain(GABARITS.iter().map(|g| g.0)).collect();
    let (ok, mut msgs, mut ecrits) = c.remettre(&modeles, &marque)?;
    let t = tuiles::defondre(c)?;
    if !t.is_empty() {
        msgs.push("tuiles du Portail : celles de FM".into());
        ecrits.extend(t);
    }
    Ok((ok, msgs, ecrits))
}

/// largeur de « Temps » dans le programme du Portail (sa vue n'est à aucun autre écran)
fn colonne_temps(a: &mut Atelier, orig: &Atelier, retirer: bool) -> Result<bool> {
    let lire = |a: &Atelier| -> Result<(i64, Value)> {
        let p = a.par_nom(VUE_PROGRAMME).ok_or_else(|| absent(VUE_PROGRAMME))?;
        Ok((p, a.lire(p)?))
    };
    fn colonne(tt: &mut Value) -> Result<&mut Value> {
        va_mut(tt, &["m_tableView", "m_tableConfig"])
            .and_then(Value::as_list_mut)
            .and_then(|l| l.iter_mut().find(|c| txt(c, "m_columnID") == "time"))
            .and_then(|c| va_mut(c, &["m_columnMetadata", "m_widthOverride"]))
            .ok_or_else(|| absent(format!("{VUE_PROGRAMME} : colonne")))
    }
    let (p, mut tt) = lire(a)?;
    *colonne(&mut tt)? = if retirer { colonne(&mut lire(orig)?.1)?.clone() } else { Value::Float(TEMPS) };
    poser_si(a, p, tt)
}

pub fn autres(a: &mut [Atelier], o: &[Option<Atelier>], retirer: bool, _classique: bool) -> Result<Vec<String>> {
    let mut msgs = Vec::new();
    if tuiles::ordre(&mut a[0], origine(o, 0)?, retirer)? {
        msgs.push(format!("ordre des tuiles du Portail : {}", if retirer { "celui de FM" } else { "celui du skin" }));
    }
    if colonne_temps(&mut a[1], origine(o, 1)?, retirer)? {
        msgs.push("programme du Portail : colonne Temps".into());
    }
    Ok(msgs)
}
