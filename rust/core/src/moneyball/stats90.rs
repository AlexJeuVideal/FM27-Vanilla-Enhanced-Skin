//! Fiche joueur hors mode Moneyball : choix Attributs | Pizza | Stats /90 dans l'en-tête d'Infos
//! (`outils/joueur_fiche/fiche_stats90.py` v8, porté le 2026-12-13). Briques du mode Moneyball (module parent).
//!
//! FM a un aiguillage attributs / polygone (BindableSwitchElement sur polygonselected). Il lit ici une variable de
//! session `uipickerficheaffichage` (BindingSetter de FM posé autour de l'ExpandableContentElement) : 0 attributs,
//! 1 pizza, 2 liste Stats /90, 3 polygone de FM (sans bouton). Le bouton de FM est caché, le sélecteur (icônes de FM)
//! est à droite du titre « Infos ». Pizza et Stats prennent la taille d'une copie invisible des attributs (gabarit).
//! Même « déjà appliqué », la pose revérifie ce que fiche_joueur_plus peut défaire en étant refaite après nous :
//! Infos devant le polygone de droite (Large) et gabarits à la forme des attributs actuels.

use super::*;

pub(super) mod pizza;

pub const NOM_FONCTION: &str = "fiche_stats90";
pub const MARQUEUR: &str = "fiche_stats90";

const VERSION_S90: f64 = 8.0;
const CLASSE_S90: &str = "uipicker-fiche-stats90-v8";
pub(super) const NOM_S90: &str = "UIPickerStats90";
const NOM_VUE_S90: &str = "UIPickerStats90Vue";
const NOM_PIZZA_S90: &str = "UIPickerStats90Pizza";
const REPERE_S90: &str = "--uipicker-stats90";
pub(crate) const NOM_CHOIX: &str = "UIPickerStats90Choix";
pub(super) const NOM_CACHE_FM: &str = "UIPickerStats90BoutonFM";
const CLASSE_AIG: &str = "uipicker-stats90-aiguillage";
const PREF_ENTETE: &str = "uipicker-stats90-entete-r";
pub(super) const CHOIX_FM: &str = "polygonselected";
const PRE: &str = "uipickers90";
const VAR_VUE_S90: &str = "uipickerficheaffichage";
const VAR_POSTE_S90: &str = "uipickers90poste";
pub(super) const CHOIX: [&str; 3] =
    ["game-concepts-attributes_small", "data_display_radial-stepper_6_small_level-4", "game-concepts-stats_small"];
const ICONE: f64 = 16.0;
const HAUT_BOUTON: f64 = 24.0;
const LIGNE_POLYGONE: &str = "UIPickerLignePolygone";
const PREF_LIGNE: &str = "uipicker-stats90-ligne-r";
const MOINS_MIEUX: [&str; 2] = ["perte", "enc"];
pub(super) const CLASSE_SURVOL: &str = "uipicker-mb-survol";
pub(super) const CURSEUR: &str = "sitext-hover-cursor";

pub(super) type Props = Vec<(i64, String, Vec<(i64, Value)>)>;

// ---------------------------------------------------------------- règles à nous
fn regle_classe_s90(f: &mut Feuille, classe: &str, mut props: Props) -> Result<()> {
    props.push((-1, REPERE_S90.to_string(), vec![(2, fl(VERSION_S90))]));
    let idx = f.ajouter_regle(&props)?;
    selecteurs(f, idx, classe, 3, 11)
}

/// nos règles à sélecteur d'avant : sans sélecteur = sans effet (pas de renumérotation de la feuille)
fn neutraliser_s90(f: &mut Feuille) -> bool {
    let mut change = false;
    if let Some(regles) = f.valeur.get_mut("m_Rules").and_then(Value::as_list_mut) {
        for rg in regles.iter_mut() {
            let a_repere = rg
                .get("m_Properties")
                .and_then(Value::as_list)
                .is_some_and(|l| l.iter().any(|p| p.get("m_CustomName").and_then(Value::as_str) == Some(REPERE_S90)));
            let sels = rg.get("m_ComplexSelectors").and_then(Value::as_list).is_some_and(|l| !l.is_empty());
            if a_repere && sels {
                rg.set("m_ComplexSelectors", Value::List(vec![]));
                change = true;
            }
        }
    }
    if change {
        f.modifiee = true;
    }
    change
}

fn bandes_s90(f: &mut Feuille, diametre: f64) -> Result<()> {
    let zero = mapv(&[("r", fl(0.0)), ("g", fl(0.0)), ("b", fl(0.0)), ("a", fl(0.0))]);
    for (i, c) in COULEURS.iter().enumerate() {
        let prec = if i > 0 { BORNES[i - 1] } else { 0.0 };
        regle_classe_s90(
            f,
            &format!("uipicker-mb-bande-{i}"),
            vec![
                (-1, "--track-width".into(), vec![(2, fl(diametre * (BORNES[i] - prec) / 2.0))]),
                (-1, "--track-colour".into(), vec![(4, zero.clone())]),
                (-1, "--current-colour".into(), vec![(4, rgba(*c, 1.0))]),
                (-1, "--line-width".into(), vec![(2, fl(0.0))]),
                (-1, "--line-colour".into(), vec![(4, zero.clone())]),
            ],
        )?;
    }
    Ok(())
}

fn regle_de(t: &Modele, r: i64) -> i64 {
    t.elem(r).and_then(|e| e.get("m_RuleIndex")).and_then(Value::as_i64).unwrap_or(-1)
}

/// propriétés de la règle `ri` sans celles dont l'id est dans `sans`, puis `en_plus`
fn regle_sauf(f: &mut Feuille, t: &mut Modele, r: i64, sans: &[i64], en_plus: Props) -> Result<i64> {
    let ri = regle_de(t, r);
    let mut props: Props =
        if ri >= 0 { f.valeurs(ri as usize)?.into_iter().filter(|x| !sans.contains(&x.0)).collect() } else { vec![] };
    props.extend(en_plus);
    poser_regle(f, t, r, props)?;
    Ok(ri)
}

// ---------------------------------------------------------------- repères
fn aiguillage_fm(t: &Modele) -> Option<i64> {
    premier(t, None, |t, r| {
        typ(t, r).ends_with("BindableSwitchElement") && t.liaison(r, "Binding").unwrap_or_default().to_lowercase() == CHOIX_FM
    })
}

fn notre_aiguillage(t: &Modele) -> Option<i64> {
    premier(t, None, |t, r| a_classe(t, r, CLASSE_AIG))
}

pub(super) fn entete_infos(t: &Modele) -> Option<i64> {
    premier(t, None, |t, r| t.nom(r) == "InfoBlockHeaderFrame")
}

fn chemin_aig(t: &mut Modele, sw: i64, chemin: &str) {
    if let Some(pth) = t.sd_mut(sw).and_then(|sd| sd.get_mut("Binding")).and_then(|b| b.get_mut("m_direct")).and_then(|d| d.get_mut("Path")) {
        pth.set("m_path", Value::from(chemin));
    }
}

/// enfant de l'en-tête d'Infos qui contient le bouton de FM (ou le SIVisible du skin qui l'entoure, invisible mais
/// cliquable)
fn bouton_fm(t: &Modele, entete: i64) -> Option<i64> {
    for k in t.enfants(entete) {
        let a_case = t.parcours(Some(k)).into_iter().any(|r| {
            typ(t, r).ends_with("SICheckBox")
                && t.sd(r)
                    .and_then(|sd| sd.get("SelectionBinding"))
                    .and_then(|b| b.get("m_path"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_lowercase()
                    == CHOIX_FM
        });
        if a_case || a_classe(t, k, "uipicker-si-polygone") || a_classe(t, k, "uipicker-cache-bouton-large") {
            return Some(k);
        }
    }
    None
}

// ---------------------------------------------------------------- variables : choix (session) + poste de base
fn enveloppe(c: &Ctx, t: &mut Modele, f: &mut Feuille, exp: i64) -> Result<i64> {
    let p = t.parent_de(exp).ok_or_else(|| Error("bloc sans parent".into()))?;
    let env = copie(t, &c.src.regleur, p, index_de(t, p, exp), false, false)?;
    sd_set(t, env, "name", Value::from(NOM_S90));
    let mut vv = vec![
        var(VAR_VUE_S90, &format!("Int|0|(Session,Implicit,{{{VAR_VUE_S90}}},{{{VAR_VUE_S90}}})")),
        var(VAR_POSTE_S90, "Int|0|"),
        var(&format!("{PRE}zero"), "Int|0|"),
    ];
    for i in 0..DEPARTS.len() - 1 {
        vv.push(var(&format!("{PRE}d{i}"), "Int|0|"));
    }
    for (masque, bouton) in DEPARTS {
        vv.push(var(&format!("{PRE}m{masque}"), &format!("Int|{masque}|")));
        vv.push(var(&format!("{PRE}b{bouton}"), &format!("Int|{bouton}|")));
    }
    sd_set(t, env, "ValueVariables", Value::List(vv));
    sd_set(t, env, "ValueVariables_UxmlAttributeFlags", Value::Int(1));
    let modele_fn = t
        .sd(env)
        .and_then(|sd| sd.get("BindFunction"))
        .and_then(Value::as_list)
        .and_then(|l| {
            l.iter()
                .find(|f| f.get("m_target").and_then(|t| t.get("m_guid")).and_then(Value::as_str) == Some(FN_REGLER_SI))
                .cloned()
        })
        .ok_or_else(|| Error("régleur sans sa fonction".into()))?;
    let mut fns = Vec::new();
    for (i, (masque, bouton)) in DEPARTS.iter().enumerate() {
        let sinon = if i == 0 { format!("{PRE}zero") } else { format!("{PRE}d{}", i - 1) };
        let dest = if i == DEPARTS.len() - 1 { VAR_POSTE_S90.to_string() } else { format!("{PRE}d{i}") };
        let mut fnv = modele_fn.clone();
        let mut args = args_fn(&fnv)?;
        let chemins =
            [format!("{PRE}b{bouton}"), sinon, dest, format!("{}BestSinglePositionMask", c.sujet), format!("{PRE}m{masque}")];
        let mut it = chemins.iter();
        for a in args.iter_mut() {
            if a.0.starts_with(T_CHEMIN) {
                let ch = it.next().ok_or_else(|| Error("régleur : trop de chemins".into()))?;
                a.1 = chemin_arg(ch);
            } else if a.0.ends_with(b"ComparisonOperator]") {
                a.1 = 2i32.to_le_bytes().to_vec();
            } else if a.0 == T_BOOL {
                a.1 = vec![0];
            }
        }
        poser_args_fn(&mut fnv, &args);
        fns.push(fnv);
    }
    sd_set(t, env, "BindFunction", Value::List(fns));
    sd_set(t, env, "BindFunction_UxmlAttributeFlags", Value::Int(1));
    t.set_classes(env, vec!["flex-grow-class".into(), "align-self-stretch".into(), sx(CLASSE_S90)]);
    regle(f, t, env, &[("flex-grow", fl(1.0)), ("flex-direction", mot("column")), ("min-width", fl(0.0)), ("min-height", fl(0.0))])?;
    t.deplacer(exp, env, None)?;
    Ok(env)
}

// ---------------------------------------------------------------- gabarit
/// copie invisible de la vue attributs (1er enfant de l'aiguillage) en tête de la vue : même taille que les attributs
fn gabarit(f: &mut Feuille, t: &mut Modele, sw: i64, vue: i64) -> Result<i64> {
    let attributs = *t.enfants(sw).first().ok_or_else(|| Error("aiguillage vide".into()))?;
    let g = t.cloner(attributs, vue, Some(0))?;
    regle_sauf(f, t, g, &[VISIBILITE, OPACITE], vec![p(VISIBILITE, 7, mot("hidden")), p(OPACITE, 2, fl(0.0))])?;
    for r in t.parcours(Some(g)) {
        if let Some(sd) = t.sd_mut(r) {
            sd.set("pickingMode", Value::Int(1));
            sd.set("pickingMode_UxmlAttributeFlags", Value::Int(1));
        }
    }
    Ok(g)
}

fn empreinte(t: &Modele, racine: i64) -> Vec<(String, String, Vec<String>)> {
    t.parcours(Some(racine)).into_iter().map(|r| (typ(t, r).to_string(), t.nom(r), t.classes(r))).collect()
}

/// gabarits de Pizza / Stats différents de la vue attributs actuelle (fiche_joueur_plus refaite après nous) :
/// recopiés ; nombre de vues refaites
fn gabarits_a_jour(f: &mut Feuille, t: &mut Modele) -> Result<usize> {
    let Some(sw) = notre_aiguillage(t) else { return Ok(0) };
    let kids = t.enfants(sw);
    let Some(&attributs) = kids.first() else { return Ok(0) };
    let voulu = empreinte(t, attributs);
    let mut n = 0;
    for vue in kids.into_iter().filter(|&k| t.nom(k) == NOM_VUE_S90 || t.nom(k) == NOM_PIZZA_S90).collect::<Vec<_>>() {
        let ancien = t.enfants(vue).first().copied();
        if ancien.is_some_and(|a| empreinte(t, a) == voulu) {
            continue;
        }
        if let Some(a) = ancien {
            retirer(t, a);
        }
        gabarit(f, t, sw, vue)?;
        n += 1;
    }
    Ok(n)
}

// ---------------------------------------------------------------- liste Stats /90
/// maximum de la stat pour chaque bouton de POSTES (0 = Tous) ; hors de la liste du poste : celui de la liste
fn maxima(cle: &str) -> Vec<f64> {
    POSTES.iter().map(|(_, s)| s.iter().find(|x| x.0 == cle).map_or_else(|| max_liste(cle), |x| x.1)).collect()
}

pub(super) fn rangee(f: &mut Feuille, t: &mut Modele, dans: i64, coul: [f64; 3], a: f64) -> Result<i64> {
    let rg = plain(t, dans, None, &[], "")?;
    regle(f, t, rg, &[("flex-direction", mot("row")), ("width", fl(LARGEUR_PASTILLES)), ("height", fl(PASTILLE)), ("flex-shrink", fl(0.0))])?;
    for _ in 0..NB_PASTILLES {
        let d = plain(t, rg, None, &[], "")?;
        regle(
            f,
            t,
            d,
            &plus(
                vec![
                    ("width", fl(PASTILLE)),
                    ("height", fl(PASTILLE)),
                    ("margin-right", fl(ECART_PASTILLE)),
                    ("flex-shrink", fl(0.0)),
                    ("background-color", rgba(coul, a)),
                ],
                rond(9999.0),
            ),
        )?;
    }
    Ok(rg)
}

/// carré découpé dont le côté suit la valeur, pour un maximum (moins = mieux : à l'envers)
pub(super) fn pastilles_allumees(c: &Ctx, t: &mut Modele, f: &mut Feuille, parent: i64, cle: &str, maximum: f64, coul: [f64; 3]) -> Result<()> {
    let clip = copie(t, &c.src.echelle, parent, None, false, false)?;
    let mut args = args_de(t, clip, "BindFunction")?;
    for a in args.iter_mut() {
        if a.0.starts_with(T_CHEMIN) {
            a.1 = chemin_arg(&format!("{}{}{FIN}", c.sujet, stat(cle).0));
        }
    }
    let singles: Vec<usize> = (0..args.len()).filter(|&i| args[i].0 == T_SINGLE).collect();
    if singles.len() < 2 {
        return Err(Error("échelle : arguments inattendus".into()));
    }
    let pente = LARGEUR_PASTILLES / maximum;
    let moins = MOINS_MIEUX.contains(&cle);
    let mini = if moins { LARGEUR_PASTILLES } else { 0.0 };
    args[singles[0]].1 = (mini as f32).to_le_bytes().to_vec();
    args[singles[1]].1 = ((if moins { mini - pente } else { pente }) as f32).to_le_bytes().to_vec();
    for a in args.iter_mut() {
        if a.0 == T_BOOL {
            a.1 = vec![0];
        }
    }
    poser_args(t, clip, "BindFunction", &args);
    regle(
        f,
        t,
        clip,
        &[
            ("width", fl(0.0)),
            ("height", fl(0.0)),
            ("min-width", fl(0.0)),
            ("min-height", fl(0.0)),
            ("flex-shrink", fl(0.0)),
            ("overflow", mot("hidden")),
            ("flex-direction", mot("column")),
            ("justify-content", mot("center")),
        ],
    )?;
    rangee(f, t, clip, coul, 1.0)?;
    Ok(())
}

/// 5 pastilles éteintes + allumées ; maximum qui change selon le poste -> aiguillage de FM sur le poste de base
fn pastilles_poste(c: &Ctx, t: &mut Modele, f: &mut Feuille, parent: i64, cle: &str, coul: [f64; 3]) -> Result<usize> {
    let pts = plain(t, parent, None, &[], "")?;
    regle(
        f,
        t,
        pts,
        &[
            ("width", fl(LARGEUR_PASTILLES)),
            ("height", fl(PASTILLE + 4.0)),
            ("flex-direction", mot("row")),
            ("align-items", mot("center")),
            ("flex-shrink", fl(0.0)),
            ("margin-left", fl(8.0)),
            ("margin-right", fl(8.0)),
        ],
    )?;
    let fond = rangee(f, t, pts, coul, 0.16)?;
    regle(
        f,
        t,
        fond,
        &[
            ("position", mot("absolute")),
            ("left", fl(0.0)),
            ("top", fl(2.0)),
            ("width", fl(LARGEUR_PASTILLES)),
            ("height", fl(PASTILLE)),
            ("flex-direction", mot("row")),
        ],
    )?;
    let mx = maxima(cle);
    if mx.iter().all(|&m| m == mx[0]) {
        pastilles_allumees(c, t, f, pts, cle, mx[0], coul)?;
        return Ok(0);
    }
    let sw = copie(t, &c.src.aiguillage, pts, None, false, false)?;
    lier(t, sw, VAR_POSTE_S90, true);
    regle(
        f,
        t,
        sw,
        &[
            ("flex-direction", mot("row")),
            ("align-items", mot("center")),
            ("width", fl(LARGEUR_PASTILLES)),
            ("height", fl(PASTILLE + 4.0)),
            ("flex-shrink", fl(0.0)),
        ],
    )?;
    for m in mx {
        pastilles_allumees(c, t, f, sw, cle, m, coul)?;
    }
    Ok(1)
}

/// texte coupé « … » : texte entier au survol (réglage de FM DisplayTooltipWhenElided)
pub(super) fn survol_entier(t: &mut Modele, r: i64) {
    for k in ["DisplayTooltipWhenElided", "displayTooltipWhenElided"] {
        sd_set(t, r, k, Value::Int(1));
        sd_set(t, r, &format!("{k}_UxmlAttributeFlags"), Value::Int(1));
    }
    sd_set(t, r, "pickingMode", Value::Int(0));
    sd_set(t, r, "pickingMode_UxmlAttributeFlags", Value::Int(1));
    ajouter_si_absent(t, r, CLASSE_SURVOL);
}

/// (valeurs sans chemin, aiguillages)
fn groupe(c: &Ctx, t: &mut Modele, f: &mut Feuille, colonne: i64, titre: &str, cles: &[&str], decale: bool) -> Result<(usize, usize)> {
    let (mut erreurs, mut aig) = (0, 0);
    let coul_titre = GENRES[if titre != "Possession" { genre(cles[0]) } else { 1 }].1;
    let tt_ = texte_fixe(t, &c.src.nombre, colonne, &titre.to_uppercase(), &["body-sm-strong"])?;
    for cle in cles {
        let coul = GENRES[genre(cle)].1;
        let ligne = plain(t, colonne, None, &[], "")?;
        regle(
            f,
            t,
            ligne,
            &[
                ("flex-direction", mot("row")),
                ("align-items", mot("center")),
                ("height", fl(HAUT_LIGNE_LISTE)),
                ("flex-shrink", fl(0.0)),
                ("border-bottom-width", fl(1.0)),
                ("border-bottom-color", rgba([1.0, 1.0, 1.0], 0.06)),
            ],
        )?;
        let texte = stat(cle).1.replace("/90", "");
        let lib = texte_fixe(t, &c.src.nombre, ligne, &texte, &["body-sm", "global-text-primary", "content-ellipsis"])?;
        regle(f, t, lib, &[("flex-grow", fl(1.0)), ("flex-shrink", fl(1.0)), ("min-width", fl(0.0))])?;
        survol_entier(t, lib);
        aig += pastilles_poste(c, t, f, ligne, cle, coul)?;
        let boite_v = plain(t, ligne, None, &[], "")?;
        regle(f, t, boite_v, &[("width", fl(LARGEUR_VALEUR_LISTE)), ("flex-shrink", fl(0.0)), ("align-items", mot("flex-end"))])?;
        let (v, ok) = valeur_stat(c, t, boite_v, cle)?;
        t.set_classes(v, vec!["body-sm-strong".into(), "global-text-primary".into()]);
        if !ok {
            erreurs += 1;
        }
    }
    let mut props = vec![p(pid("margin-bottom"), 3, px(6.0)), p(COULEUR_TEXTE, 4, rgba(coul_titre, 1.0))];
    if decale {
        props.push(p(pid("margin-top"), 3, px(16.0)));
    }
    poser_regle(f, t, tt_, props)?;
    Ok((erreurs, aig))
}

fn pleine(f: &mut Feuille, t: &mut Modele, r: i64) -> Result<()> {
    regle(f, t, r, &[("flex-grow", fl(1.0)), ("flex-direction", mot("column")), ("min-width", fl(0.0)), ("min-height", fl(0.0))])
}

/// liste en 3 colonnes, posée en absolu par-dessus le gabarit
fn vue_stats(c: &Ctx, t: &mut Modele, f: &mut Feuille, sw: i64) -> Result<(usize, usize)> {
    let vue = plain(t, sw, Some(1), &["flex-grow-class"], NOM_VUE_S90)?;
    pleine(f, t, vue)?;
    gabarit(f, t, sw, vue)?;
    let panneau = plain(t, vue, None, &[], "")?;
    regle(
        f,
        t,
        panneau,
        &[
            ("position", mot("absolute")),
            ("left", fl(0.0)),
            ("top", fl(0.0)),
            ("right", fl(0.0)),
            ("bottom", fl(0.0)),
            ("flex-direction", mot("row")),
            ("justify-content", mot("space-around")),
            ("align-items", mot("flex-start")),
            ("padding-top", fl(6.0)),
            ("padding-left", fl(4.0)),
            ("padding-right", fl(4.0)),
            ("overflow", mot("hidden")),
        ],
    )?;
    let (mut erreurs, mut aig) = (0, 0);
    for groupes in COLONNES_LISTE {
        let colonne = plain(t, panneau, None, &[], "")?;
        regle(
            f,
            t,
            colonne,
            &[
                ("flex-direction", mot("column")),
                ("flex-grow", fl(1.0)),
                ("flex-shrink", fl(1.0)),
                ("min-width", fl(0.0)),
                ("margin-left", fl(8.0)),
                ("margin-right", fl(8.0)),
            ],
        )?;
        for (n_g, (titre, cles)) in groupes.iter().enumerate() {
            let (e, a) = groupe(c, t, f, colonne, titre, cles, n_g > 0)?;
            erreurs += e;
            aig += a;
        }
    }
    for r in t.parcours(Some(vue)) {
        if let Some(sd) = t.sd_mut(r) {
            sd.set("pickingMode", Value::Int(1));
            sd.set("pickingMode_UxmlAttributeFlags", Value::Int(1));
        }
    }
    Ok((erreurs, aig))
}

/// pizza du mode Moneyball (sélecteur de postes, un affichage par taille), en absolu comme la liste
fn vue_pizza(c: &Ctx, t: &mut Modele, f: &mut Feuille, sw: i64) -> Result<usize> {
    bandes_s90(f, c.g.d)?;
    let vue = plain(t, sw, Some(1), &["flex-grow-class"], NOM_PIZZA_S90)?;
    attacher(t, vue);
    pleine(f, t, vue)?;
    gabarit(f, t, sw, vue)?;
    let panneau = plain(t, vue, None, &[], "")?;
    regle(
        f,
        t,
        panneau,
        &[
            ("position", mot("absolute")),
            ("left", fl(0.0)),
            ("top", fl(0.0)),
            ("right", fl(0.0)),
            ("bottom", fl(0.0)),
            ("flex-direction", mot("column")),
            ("overflow", mot("hidden")),
        ],
    )?;
    let erreurs = pizza_modes(c, t, f, panneau, &MODES_FICHE, None, Liste::Non)?;
    sans_souris(t, vue);
    // curseur de FM sur les boutons de poste (main au survol, comme ses boutons)
    for r in t.parcours(Some(panneau)) {
        if typ(t, r).ends_with("SIText") && t.parent_de(r).is_some_and(|b| typ(t, b).ends_with("SIButton")) {
            ajouter_si_absent(t, r, CURSEUR);
        }
    }
    sd_set(t, panneau, "pickingMode", Value::Int(0));
    sd_set(t, panneau, "pickingMode_UxmlAttributeFlags", Value::Int(1));
    Ok(erreurs)
}

// ---------------------------------------------------------------- sélecteur
/// `variable` : celle que les boutons `choix` (icônes) règlent, dans l'ordre
pub(super) fn selecteur(c: &Ctx, t: &mut Modele, f: &mut Feuille, entete: i64, variable: &str, choix: &[&str]) -> Result<()> {
    let avant = regle_sauf(f, t, entete, &[FLEX_WRAP], vec![p(FLEX_WRAP, 7, mot("wrap"))])?;
    ajouter(t, entete, &[&format!("{PREF_ENTETE}{avant}")]);
    let zone = plain(t, entete, None, &[], NOM_CHOIX)?;
    regle(
        f,
        t,
        zone,
        &[
            ("flex-direction", mot("row")),
            ("flex-shrink", fl(1.0)),
            ("min-width", fl(0.0)),
            ("max-width", pc(100.0)),
            ("margin-left", fl(6.0)),
        ],
    )?;
    let grp = copie(t, &c.src.groupe, zone, None, false, false)?;
    for k in ["SelectionBinding", "CurrentSelectedIdBinding"] {
        sd_set(t, grp, k, mapv(&[("m_path", Value::from(variable))]));
        sd_set(t, grp, &format!("{k}_UxmlAttributeFlags"), Value::Int(1));
    }
    regle(f, t, grp, &[("flex-direction", mot("row")), ("flex-wrap", mot("wrap")), ("flex-shrink", fl(1.0)), ("min-width", fl(0.0))])?;
    for (i, icone) in choix.iter().enumerate() {
        let b = copie(t, &c.src.bouton, grp, None, true, true)?;
        sd_set(t, b, "Events", mapv(&[("m_bytes", Value::List(vec![]))]));
        sd_set(t, b, "name", Value::from(""));
        sd_set(t, b, "focusable", Value::Int(0));
        sd_set(t, b, "focusable_UxmlAttributeFlags", Value::Int(0));
        for k in t.enfants(b) {
            retirer(t, k);
        }
        let ic = plain(t, b, None, &[icone, CURSEUR], "")?;
        regle(f, t, ic, &[("width", fl(ICONE)), ("height", fl(ICONE)), ("flex-shrink", fl(0.0))])?;
        regle(
            f,
            t,
            b,
            &[
                ("height", fl(HAUT_BOUTON)),
                ("min-height", fl(0.0)),
                ("padding-left", fl(8.0)),
                ("padding-right", fl(8.0)),
                ("padding-top", fl(0.0)),
                ("padding-bottom", fl(0.0)),
                ("margin-left", fl(if i == 0 { 0.0 } else { 2.0 })),
                ("justify-content", mot("center")),
                ("align-items", mot("center")),
                ("flex-shrink", fl(0.0)),
            ],
        )?;
    }
    Ok(())
}

/// Large : dans la rangée Infos | polygone de fiche_joueur_plus, le polygone (construit après, overflow visible) prend
/// la souris sur le bas de nos boutons. Infos en dernier enfant + row-reverse : même affichage, Infos devant
fn infos_devant(f: &mut Feuille, t: &mut Modele) -> Result<bool> {
    let Some(row) = premier(t, None, |t, r| t.nom(r) == LIGNE_POLYGONE) else { return Ok(false) };
    let kids = t.enfants(row);
    let Some(&info) = kids.iter().find(|&&k| t.nom(k) == "InfoBlockFrame") else { return Ok(false) };
    if kids.last() == Some(&info) {
        return Ok(false);
    }
    let dir = pid("flex-direction");
    let ri = regle_sauf(f, t, row, &[dir], vec![p(dir, 7, mot("row-reverse"))])?;
    ajouter(t, row, &[&format!("{PREF_LIGNE}{ri}")]);
    for k in kids.into_iter().rev() {
        t.deplacer(k, row, None)?;
    }
    Ok(true)
}

fn infos_remettre(t: &mut Modele) -> Result<bool> {
    for row in nommes(t, LIGNE_POLYGONE) {
        let cl = t.classes(row);
        let Some(avant) = cl.iter().find(|c| c.starts_with(PREF_LIGNE)).cloned() else { continue };
        let ri: i64 = avant[PREF_LIGNE.len()..].parse().unwrap_or(-1);
        if let Some(e) = t.elem_mut(row) {
            e.set("m_RuleIndex", Value::Int(ri));
        }
        t.set_classes(row, cl.into_iter().filter(|c| !c.starts_with(PREF_LIGNE)).collect());
        for k in t.enfants(row).into_iter().rev() {
            t.deplacer(k, row, None)?;
        }
        return Ok(true);
    }
    Ok(false)
}

pub(super) fn cacher_bouton_fm(f: &mut Feuille, t: &mut Modele, entete: i64) -> Result<bool> {
    let Some(k) = bouton_fm(t, entete) else { return Ok(false) };
    let cache = plain(t, entete, index_de(t, entete, k), &[], NOM_CACHE_FM)?;
    poser_regle(f, t, cache, display_none())?;
    t.deplacer(k, cache, None)?;
    Ok(true)
}

/// nos icônes encore directement dans l'en-tête d'Infos (fiche_joueur_plus refaite après nous les emballait, jusqu'à la v2.43,
/// dans un bloc caché en Large)
pub(super) fn choix_en_place(t: &Modele) -> bool {
    entete_infos(t).is_some_and(|e| t.enfants(e).iter().any(|&k| t.nom(k) == NOM_CHOIX))
}

// ---------------------------------------------------------------- pose / retrait
/// retire le conteneur r en remettant ses enfants à sa place
pub(super) fn deballer(t: &mut Modele, r: i64) -> Result<()> {
    let Some(p_) = t.parent_de(r) else { return Ok(()) };
    let mut i = index_de(t, p_, r).unwrap_or(0);
    for k in t.enfants(r) {
        t.deplacer(k, p_, Some(i))?;
        i += 1;
    }
    retirer(t, r);
    Ok(())
}

fn retirer_ecran_s90(t: &mut Modele) -> Result<bool> {
    let mut fait = false;
    if let Some(sw) = notre_aiguillage(t) {
        for k in t.enfants(sw) {
            if t.nom(k) == NOM_VUE_S90 || t.nom(k) == NOM_PIZZA_S90 {
                retirer(t, k);
            }
        }
        chemin_aig(t, sw, CHOIX_FM);
        let cl: Vec<String> = t.classes(sw).into_iter().filter(|c| c != CLASSE_AIG).collect();
        t.set_classes(sw, cl);
        fait = true;
    }
    for r in t.parcours(None) {
        if existe(t, r) && [NOM_VUE_S90, NOM_PIZZA_S90, NOM_CHOIX].contains(&t.nom(r).as_str()) {
            retirer(t, r);
            fait = true;
        }
    }
    for r in t.parcours(None) {
        if existe(t, r) && [NOM_CACHE_FM, NOM_S90].contains(&t.nom(r).as_str()) {
            deballer(t, r)?;
            fait = true;
        }
    }
    if infos_remettre(t)? {
        fait = true;
    }
    Ok(rendre_entete(t) || fait)
}

/// style de l'en-tête d'Infos d'avant le sélecteur
pub(super) fn rendre_entete(t: &mut Modele) -> bool {
    let mut fait = false;
    for r in t.parcours(None) {
        let cl = t.classes(r);
        if let Some(avant) = cl.iter().find(|c| c.starts_with(PREF_ENTETE)).cloned() {
            let ri: i64 = avant[PREF_ENTETE.len()..].parse().unwrap_or(-1);
            if let Some(e) = t.elem_mut(r) {
                e.set("m_RuleIndex", Value::Int(ri));
            }
            t.set_classes(r, cl.into_iter().filter(|c| !c.starts_with(PREF_ENTETE)).collect());
            fait = true;
        }
    }
    fait
}

fn construire(l: &Lecture, t: &mut Modele, f: &mut Feuille, moderne: bool) -> Result<Vec<String>> {
    let defait = retirer_ecran_s90(t)?;
    neutraliser_s90(f);
    let sw = aiguillage_fm(t);
    let exp = premier(t, None, |t, r| typ(t, r).ends_with("ExpandableContentElement"));
    let entete = entete_infos(t);
    let (Some(sw), Some(exp), Some(entete)) = (sw, exp, entete) else {
        return Ok(vec!["aiguillage attributs / polygone, bloc ou en-tête d'Infos introuvable (le jeu a changé ?)".into()]);
    };
    if t.enfants(sw).len() != 2 {
        return Ok(vec!["aiguillage attributs / polygone introuvable (le jeu a changé ?)".into()]);
    }
    let src = match sources(l)? {
        Ok(s) => s,
        Err(m) => return Ok(vec![m.replace("introuvables", "introuvable(s)")]),
    };
    let (d, rx, ry, ll, hl) = GEO_FICHE;
    let c = Ctx { g: geo(d, rx, ry, ll, hl), sujet: "person.".into(), src: &src, moderne: false, nue: false };
    enveloppe(&c, t, f, exp)?;
    chemin_aig(t, sw, VAR_VUE_S90);
    ajouter(t, sw, &[CLASSE_AIG]);
    let (mut erreurs, aig) = vue_stats(&c, t, f, sw)?;
    erreurs += vue_pizza(&c, t, f, sw)?;
    if moderne {
        erreurs += pizza::moderniser(&c, t, f)?;
    }
    let cache = cacher_bouton_fm(f, t, entete)?;
    selecteur(&c, t, f, entete, VAR_VUE_S90, &CHOIX)?;
    let devant = infos_devant(f, t)?;
    let secteurs: usize = POSTES.iter().map(|(_, s)| s.len()).sum();
    let nb_stats: usize = COLONNES_LISTE.iter().flat_map(|g| g.iter()).map(|(_, c)| c.len()).sum();
    let mut msg = vec![
        format!(
            "choix Attributs / Pizza / Stats /90 (icônes) v{VERSION_S90} dans l'en-tête d'Infos{}",
            if defait { " (version précédente retirée)" } else { "" }
        ),
        format!("pizza : {} postes, {secteurs} secteurs par taille d'affichage", POSTES.len()),
        format!("liste Stats /90 : {nb_stats} stats, {aig} à l'échelle du poste de base"),
        if cache { "bouton de FM (liste / polygone) caché".into() } else { "bouton de FM absent (déjà retiré ?)".into() },
        if devant {
            "Large : Infos par-dessus le polygone de droite (clics)".into()
        } else {
            "Large : rangée Infos | polygone absente (fiche_joueur_plus sans polygone en Large ?)".into()
        },
    ];
    if erreurs > 0 {
        msg.push(format!("{erreurs} valeur(s) sans chemin remplacé (texte du modèle de FM changé ?)"));
    }
    Ok(msg)
}

fn s90_appliquer(l: &Lecture, moderne: bool) -> Result<Etape> {
    let Some(mut o) = l.ouvrir(MODELE, false)? else { return Ok((vec![format!("{MODELE} introuvable")], vec![])) };
    let mut ecrits = Vec::new();
    if a_nom_classe(&o.t, NOM_S90, &sx(CLASSE_S90)) && pizza::est_moderne(&o.t) == moderne && choix_en_place(&o.t) {
        // fiche_joueur_plus refaite après nous : Infos de nouveau sous le polygone, gabarits d'une vue d'avant
        let mut msgs = Vec::new();
        if infos_devant(&mut o.f, &mut o.t)? {
            msgs.push("Large : Infos remis par-dessus le polygone de droite (clics)".to_string());
        }
        let n = gabarits_a_jour(&mut o.f, &mut o.t)?;
        if n > 0 {
            msgs.push(format!("gabarit (taille des attributs) refait dans {n} vue(s)"));
        }
        if !msgs.is_empty() {
            ecrire(&mut o, &mut ecrits);
        }
        return Ok((prefixe(MODELE, msgs), ecrits));
    }
    let m = construire(l, &mut o.t, &mut o.f, moderne)?;
    if m.iter().any(|x| x.contains("introuvable")) {
        return Ok((prefixe(MODELE, m), vec![]));
    }
    ecrire(&mut o, &mut ecrits);
    Ok((prefixe(MODELE, m), ecrits))
}

fn s90_retirer(l: &Lecture) -> Result<Etape> {
    let Some(mut o) = l.ouvrir(MODELE, false)? else { return Ok((vec![], vec![])) };
    let a = retirer_ecran_s90(&mut o.t)?;
    let b = neutraliser_s90(&mut o.f);
    if !(a || b) {
        return Ok((vec![], vec![]));
    }
    let mut ecrits = Vec::new();
    ecrire(&mut o, &mut ecrits);
    Ok((vec![format!("{MODELE} : choix Stats /90 retiré (attributs / polygone de FM rendus)")], ecrits))
}

/// `moderne` : dessin de la pizza (option `pizza_style`)
pub fn appliquer(ateliers: &mut [Atelier], originaux: &[Option<Atelier>], moderne: bool) -> Result<Vec<String>> {
    let etape: fn(&Lecture) -> Result<Etape> = if moderne { |l| s90_appliquer(l, true) } else { |l| s90_appliquer(l, false) };
    passer(ateliers, originaux, &[&etape])
}

pub fn retirer_tout(ateliers: &mut [Atelier], originaux: &[Option<Atelier>]) -> Result<Vec<String>> {
    passer(ateliers, originaux, &[&s90_retirer])
}
