//! Tuile Forme (5 derniers matchs) remplie en Moyen / Petit, Grand = celle de FM (tuile_forme_matchs v1). Repart de l'original.

use super::*;
use crate::tuile_carriere::si_large;

/// px : hauteur minimum du graphique
const GRAPHE_MIN: f64 = 56.0;
/// px : case des icônes / de la note, pour des textes à la même hauteur
const CASE_HAUT: f64 = 24.0;
const ECART_NOTE: f64 = 8.0;
const ECART_RANGEE: f64 = 6.0;
const T2X2: &str = "PlayerFormTile_2x2";
const T4X2: &str = "PlayerFormTile_4x2";
const PREFIXE: &str = "UIPickerFormeMatchs";
/// changer le numéro refait les tuiles
const VERSION: &str = "uipicker-forme-matchs-v1";
const AUTO: i64 = 2;
const PETIT_ECART: &str = "margin-bottom-global-gap-small";

fn etirer() -> Css {
    css! { "align-self" => "stretch" }
}

fn sans(o: &mut Ouvert, r: i64, partir: &[&str]) {
    garder_classes(&mut o.t, r, |c| !partir.contains(&c));
}

fn graphe(o: &mut Ouvert, liste: i64) -> Result<()> {
    styler(o, liste, css! { "flex-grow" => 1, "flex-shrink" => 1, "min-height" => GRAPHE_MIN, "align-self" => "stretch" })
}

/// contenu de FM -> [Grand : le sien] [Moyen / Petit : copie] ; renvoie la copie
fn aiguillage(c: &Contexte, o: &mut Ouvert) -> Result<i64> {
    let vis = crate::pastilles::visible_model(c.l)?.ok_or_else(|| manque("SIVisible"))?;
    let tuile = premier(&o.t, None, |r| o.t.template_alias(r).starts_with("tile-")).ok_or_else(|| manque("cadre de la tuile"))?;
    let contenu = *o.t.enfants(tuile).first().ok_or_else(|| manque("contenu de la tuile"))?;
    let mut boites = [0; 2];
    for (b, large) in boites.iter_mut().zip([true, false]) {
        let v = si_large(&mut o.t, &vis, tuile, None, large, &["column-direction-normal"])?;
        sd_set(&mut o.t, v, "name", Value::from(format!("{PREFIXE}{}", if large { "Large" } else { "Petit" }).as_str()));
        styler(o, v, css! { "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0, "align-self" => "stretch" })?;
        *b = v;
    }
    ajouter_classes(&mut o.t, boites[1], &[VERSION]);
    let copie = o.t.cloner(contenu, boites[1], None)?;
    o.t.deplacer(contenu, boites[0], None)?;
    Ok(copie)
}

fn tuile_2x2(c: &Contexte, o: &mut Ouvert) -> Result<()> {
    let copie = aiguillage(c, o)?;
    let note = trouve(&o.t, copie, "note des matchs", |r| o.t.nom(r) == "MatchRating")?;
    let enfant = |fin: &str| o.t.enfants(note).into_iter().find(|&k| o.t.type_name(k).ends_with(fin)).ok_or_else(|| manque(fin));
    let (liste, remap, texte) = (enfant("StreamedObjectList")?, enfant("BindingRemapper")?, enfant("SIText")?);
    // FM : colonne à la largeur du graphique, calée à gauche
    sans(o, note, &["align-self-start"]);
    styler(o, note, css! { "align-self" => "stretch", "justify-content" => "flex-start" })?;
    graphe(o, liste)?;
    let nom = format!("{PREFIXE}Note");
    let rang = boite(o, note, css! { "flex-shrink" => 0, "margin-top" => ECART_RANGEE }, &["row-direction-normal", "align-items-center"], &nom)?;
    o.t.deplacer(remap, rang, None)?;
    poser_classes(&mut o.t, remap, &[]);
    styler(o, remap, css! { "flex-shrink" => 0, "margin-right" => ECART_NOTE })?;
    o.t.deplacer(texte, rang, None)?;
    sans(o, texte, &[PETIT_ECART, "align-self-start"]);
    styler(o, texte, css! { "flex-shrink" => 1, "min-width" => 0 })
}

fn tuile_4x2(c: &Contexte, o: &mut Ouvert) -> Result<()> {
    let copie = aiguillage(c, o)?;
    let liste = trouve(&o.t, copie, "graphique", |r| o.t.type_name(r).ends_with("StreamedObjectList"))?;
    let cadre = o.t.parent_de(liste).ok_or_else(|| manque("graphique"))?;
    styler(o, cadre, css! { "align-items" => "stretch" })?;
    graphe(o, liste)?;
    sans(o, liste, &["padding-bottom-global-padding-regular"]);
    if let Some(stats) = o.t.enfants(cadre).into_iter().find(|&k| k != liste) {
        sans(o, stats, &["flex-grow-class"]);
        styler(o, stats, css! { "flex-shrink" => 0, "margin-top" => ECART_RANGEE })?;
    }
    let rangs: Vec<i64> =
        o.t.parcours(Some(copie)).into_iter().filter(|&r| ["NoMatches", "Outfield", "Goalkeeper"].contains(&o.t.nom(r).as_str())).collect();
    if rangs.is_empty() {
        return Err(manque("rangée des stats"));
    }
    for r in rangs {
        // FM : 288 x 40 px fixes, plus large que la tuile en Petit
        styler(o, r, css! { "width-mot-cle" => AUTO, "height-mot-cle" => AUTO, "align-self" => "stretch", "align-items" => "flex-start" })?;
        sans(o, r, &["margin-bottom-global-gap-regular"]);
        for col in o.t.enfants(r) {
            if o.t.nom(col) != "Frame" {
                if o.t.template_alias(col) == "layout-divider-solid-vertical" {
                    styler(o, col, etirer())?;
                }
                continue;
            }
            styler(o, col, css! { "justify-content" => "flex-start", "align-items" => "center" })?;
            let Some(haut) = o.t.enfants(col).first().copied().filter(|&h| !o.t.type_name(h).ends_with("SIText")) else { continue };
            let case = boite(
                o,
                col,
                css! { "flex-shrink" => 0, "height" => CASE_HAUT, "min-height" => CASE_HAUT, "margin-bottom" => 2, "align-self" => "stretch" },
                &["align-items-center", "justify-content-center"],
                &format!("{PREFIXE}Case"),
            )?;
            o.t.deplacer(case, col, Some(0))?;
            o.t.deplacer(haut, case, None)?;
            for k in o.t.parcours(Some(haut)) {
                sans(o, k, &[PETIT_ECART, "margin-bottom-global-gap-extra-small"]);
            }
        }
    }
    Ok(())
}

fn a_nous(t: &Modele) -> bool {
    a_prefixe(t, PREFIXE)
}

pub(super) fn poser(c: &Contexte) -> Result<Partie> {
    let mut out = (vec![], vec![]);
    for (modele, f) in [(T2X2, tuile_2x2 as fn(&Contexte, &mut Ouvert) -> Result<()>), (T4X2, tuile_4x2)] {
        let o = c.actuel(modele)?;
        if o.t.parcours(None).into_iter().any(|r| o.t.classes(r).iter().any(|x| x == VERSION)) {
            continue;
        }
        let mut o = c.original(modele, &a_nous)?;
        f(c, &mut o)?;
        out.0.push(format!("{modele} : remplie en Moyen / Petit"));
        out.1.extend(ecrire(o, None)?);
    }
    Ok(out)
}

pub(super) fn retirer(c: &Contexte) -> Result<Partie> {
    let (_, m, e) = c.remettre(&[T2X2, T4X2], &a_nous)?;
    Ok((m, e))
}
