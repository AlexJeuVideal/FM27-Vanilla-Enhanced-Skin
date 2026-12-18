//! Effectif > Dynamique de groupe > Cercles d'amis, version moderne : mêmes cartes et même disposition que
//! `crate::cercles`, habillées comme la Hiérarchie moderne (tuiles translucides, liseré de couleur, survol, clic).

use super::*;
use crate::cercles as ca;
use crate::hierarchie::{self as hp, Options};

pub const VERSION: i64 = 3;
/// liseré : noyau dur, secondaire A, secondaire B, autres
const COULEURS: [[f64; 3]; 4] = [[0.95, 0.77, 0.25], [0.30, 0.56, 0.95], [0.88, 0.55, 0.26], [0.70, 0.74, 0.82]];
const LISERE_LARGEUR: f64 = 3.0;
pub const MODELES: [&str; 2] = [ca::MODELE, ca::CARTE];

/// la carte de la pyramide sans sélection (un seul bouton -> fiche), réhabillée
fn remplir_carte(
    o: &mut Ouvert, parent: i64, src: &Sources, nom: &str, tailles: (f64, f64, f64, f64), kw: &Options,
) -> Result<i64> {
    let kw2 = Options { perso: kw.perso, info: kw.info, brassard: kw.brassard, ..Default::default() };
    let c = hp::remplir_carte(o, parent, src, nom, tailles, &kw2)?;
    ajouter_classes(&mut o.t, c, &[&classe("carte"), &classe("bouton")]);
    fond_tuile(o, c)?;
    o.f.styler(&mut o.t, c, &css! { "border-radius" => CARTE_ARRONDI, "border-width" => 1, "border-color" => CARTE_LISERE })?;
    let photo = o.t.enfants(c).into_iter().find(|k| typ(&o.t, *k) == "BindingRemapper").ok_or_else(|| absent("photo de la carte"))?;
    ajouter_classes(&mut o.t, photo, &[&classe("photo")]);
    // derrière la photo et les textes
    for (k, (css, cl)) in [(css_survol(), "voile"), (css! { "background-color" => VOILE_CLIC }, "eclair")].into_iter().enumerate() {
        let f = calque(o, src, c, "", css, &[&classe(cl)])?;
        o.t.deplacer(f, c, Some(k))?;
    }
    if let Some(f) = kw.apres {
        f(o, c, tailles.3)?;
    }
    Ok(c)
}

/// chaque cercle en tuile translucide avec son liseré ; traits de séparation de FM retirés
fn habiller_cercles(o: &mut Ouvert) -> Result<()> {
    for (nom, rvb) in ca::CERCLES.iter().zip(COULEURS) {
        let chemin = format!("Team.SocialGroupList.{nom}");
        let rm = premier(&o.t, None, |r| renvoie(&o.t, r, None, Some(&chemin))).ok_or_else(|| absent(format!("cercle {nom}")))?;
        for k in o.t.parent_de(rm).map(|p| o.t.enfants(p)).unwrap_or_default() {
            if o.t.template_alias(k).starts_with("layout-divider") {
                o.t.retirer(k);
            }
        }
        let tuile = *o.t.enfants(rm).first().ok_or_else(|| absent(format!("cercle {nom}")))?;
        o.t.set_classes(tuile, vec!["align-self-stretch-class".into()]);
        fond_tuile(o, tuile)?;
        let css = css! {
            "border-width" => 1, "border-color" => TUILE_LISERE, "border-radius" => TUILE_ARRONDI, "padding" => 12,
            "margin-bottom" => TUILE_ECART,
        };
        o.f.styler(&mut o.t, tuile, &css)?;
        // liseré : une barre à part (une bordure d'un seul côté suit mal les coins arrondis)
        let m = premier(&o.t, Some(tuile), |r| typ(&o.t, r) == "VisualElement").ok_or_else(|| absent("tuile du cercle"))?;
        let b = o.t.cloner_simple(m, tuile, Some(0))?;
        fixer_classes(&mut o.t, b, &[]);
        sd_set(&mut o.t, b, "name", Value::from(""));
        sans_clic(&mut o.t, b);
        let css = css! {
            "position" => "absolute", "left" => 0, "top" => 10, "bottom" => 10, "width" => LISERE_LARGEUR,
            "border-radius" => 2, "background-color" => voile(rvb, 0.85),
        };
        o.f.styler(&mut o.t, b, &css)?;
    }
    Ok(())
}

fn marque(t: &Modele) -> bool {
    !ca::marques(t).is_empty()
}

fn moderne(t: &Modele) -> bool {
    ca::marques(t).iter().any(|n| n.contains("-moderne-"))
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let racine = c.version(&format!("{}-moderne", ca::PREFIXE), VERSION);
    let carte = c.version("UIPickerCarteCercle-moderne", VERSION);
    if a_nom(&c.actuel(ca::MODELE)?.t, &racine) && a_nom(&c.actuel(ca::CARTE)?.t, &carte) {
        return Ok((true, vec!["cercles d'amis modernes : déjà posés".into()], vec![]));
    }
    let src = c.sources()?;
    let (mut tb, mut tc) = (c.original(ca::MODELE, &marque)?, c.original(ca::CARTE, &marque)?);
    let logo = premier(&tb.t, None, |r| tb.t.nom(r) == ca::LOGO_SOURCE).ok_or_else(|| absent("logo de hiérarchie"))?;
    let mut msgs = ca::construire_carte(&mut tc, &src, (&tb.t, logo), &carte, Some(remplir_carte))?;
    msgs.extend(ca::construire_bloc(&mut tb, c.l, &racine)?);
    if msgs.iter().any(|m| m.contains("introuvable")) {
        return Ok((false, msgs, vec![]));
    }
    let r = tc.t.racine().and_then(|r| tc.t.enfants(r).first().copied()).ok_or_else(|| absent("racine"))?;
    regles_effets(&mut tc, r, "")?;
    habiller_cercles(&mut tb)?;
    let mut ecrits = ecrire(tc, Some(&src))?;
    ecrits.extend(ecrire(tb, Some(&src))?);
    Ok((true, vec!["cercles d'amis modernes : posés".into()], ecrits))
}

pub fn retirer(c: &Contexte, classique: bool) -> Result<Pose> {
    if !moderne(&c.actuel(ca::MODELE)?.t) && !moderne(&c.actuel(ca::CARTE)?.t) {
        return Ok((true, vec![], vec![]));
    }
    if classique { ca::appliquer(c.l) } else { c.remettre(&MODELES, &marque) }
}
