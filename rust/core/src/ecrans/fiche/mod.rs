//! La fiche joueur de base (essais Python validés en jeu le 2026-12-28) : en-tête calé sur les blocs du dessous et couleur
//! du club fondue dans le fond du thème (`entete`), colonne Infos rangée en Petit (`infos`), tuile Forme remplie en
//! Moyen / Petit (`forme`), opacité au choix (`opacite`). Posé PAR-DESSUS entete_fiche, fiche_joueur_plus et les vues de la
//! fiche ; se défait sur place. Partie dont la base n'est pas là (vue FM Guru, fiche de Kinito, en-tête de FM) : sautée.

mod entete;
mod forme;
mod infos;
mod opacite;

use super::portail::nommer;
use super::*;

const BORD: [f64; 4] = [1.0, 1.0, 1.0, 0.27];
/// StyleValueKeyword.None
const AUCUN: i64 = 6;

type Partie = (Vec<String>, Vec<Ecrit>);

fn styler(o: &mut Ouvert, r: i64, css: Css) -> Result<()> {
    o.f.styler(&mut o.t, r, &css)
}

fn trouve(t: &Modele, racine: i64, quoi: &str, pred: impl Fn(i64) -> bool) -> Result<i64> {
    premier(t, Some(racine), pred).ok_or_else(|| manque(quoi))
}

/// pas « introuvable » : une partie sautée n'est pas une erreur
fn manque(quoi: &str) -> Error {
    Error(format!("{quoi} : absent"))
}

fn n_regle(t: &Modele, r: i64) -> i64 {
    t.elem(r).and_then(|e| e.get("m_RuleIndex")).and_then(Value::as_i64).unwrap_or(-1)
}

/// style sur un élément d'origine : le n° de sa règle d'avant est gardé dans une classe, remis par `rendre`
fn retouche(o: &mut Ouvert, r: i64, marque: &str, css: Css) -> Result<()> {
    let c = format!("{marque}r{}", n_regle(&o.t, r));
    ajouter_classes(&mut o.t, r, &[&c]);
    if css.is_empty() { Ok(()) } else { styler(o, r, css) }
}

fn rendre(t: &mut Modele, marque: &str) -> bool {
    let mut n = false;
    for r in t.parcours(None) {
        let avant = t.classes(r).iter().find_map(|c| c.strip_prefix(marque)?.strip_prefix('r')?.parse::<i64>().ok());
        if let Some(i) = avant {
            if let Some(e) = t.elem_mut(r) {
                e.set("m_RuleIndex", Value::Int(i));
            }
            garder_classes(t, r, |c| !c.starts_with(&format!("{marque}r")));
            n = true;
        }
    }
    n
}

fn sans_style(o: &mut Ouvert, r: i64, id: i64) -> Result<()> {
    let props = regle_de(o, r)?;
    if props.iter().any(|p| p.0 == id) {
        let reste: Regle = props.into_iter().filter(|p| p.0 != id).collect();
        if reste.is_empty() { regle_vide(&mut o.t, r) } else { poser_regle(o, r, &reste)? }
    }
    Ok(())
}

/// scale : deux nombres (x y) dans la feuille de FM
fn echelle(o: &mut Ouvert, r: i64, f: f64) -> Result<()> {
    let mut props: Regle = regle_de(o, r)?.into_iter().filter(|p| p.0 != ECHELLE).collect();
    props.push((ECHELLE, String::new(), vec![(2, Value::Float(f)), (2, Value::Float(f))]));
    poser_regle(o, r, &props)
}

fn bordure() -> Css {
    css! {
        "border-top-width" => 1, "border-bottom-width" => 1, "border-left-width" => 1, "border-right-width" => 1,
        "border-top-color" => crate::hierarchie::rgba(BORD), "border-bottom-color" => crate::hierarchie::rgba(BORD),
        "border-left-color" => crate::hierarchie::rgba(BORD), "border-right-color" => crate::hierarchie::rgba(BORD),
    }
}

fn marges_int(haut_bas: f64, gauche: f64, droite: f64) -> Css {
    css! { "padding-top" => haut_bas, "padding-bottom" => haut_bas, "padding-left" => gauche, "padding-right" => droite }
}

/// taille fixe, jamais écrasée
fn fixe(o: &mut Ouvert, r: i64, w: Option<f64>, h: Option<f64>) -> Result<()> {
    let mut c = css! { "flex-shrink" => 0 };
    if let Some(w) = w {
        c.extend(css! { "width" => w, "min-width" => w, "max-width" => w });
    }
    if let Some(h) = h {
        c.extend(css! { "height" => h, "min-height" => h, "max-height" => h });
    }
    styler(o, r, c)
}

fn boite(o: &mut Ouvert, parent: i64, css: Css, classes: &[&str], nom: &str) -> Result<i64> {
    crate::entete_tuile::boite(&mut o.t, &mut o.f, parent, &css, classes, nom)
}

/// l'enveloppe `r` part, son contenu reprend sa place
fn deballer(t: &mut Modele, r: i64) -> Result<()> {
    if let (Some(p), Some(k)) = (t.parent_de(r), t.enfants(r).first().copied()) {
        let i = crate::hierarchie::index_de(t, p, r);
        t.deplacer(k, p, Some(i))?;
    }
    t.retirer(r);
    Ok(())
}

/// une partie qui ne se pose pas ne fait pas perdre les autres
fn partie(nom: &str, p: Result<Partie>, out: &mut Partie) {
    match p {
        Ok((m, e)) => {
            out.0.extend(m);
            out.1.extend(e);
        }
        Err(e) => out.0.push(format!("{nom} : {e}")),
    }
}

fn appliquer(c: &Contexte) -> Result<Pose> {
    let mut out = (vec![], vec![]);
    partie("en-tête", entete::poser(c), &mut out);
    partie("colonne Infos", infos::poser(c), &mut out);
    partie("tuile Forme", forme::poser(c), &mut out);
    partie("opacité", opacite::poser(c, true), &mut out);
    Ok((true, out.0, out.1))
}

fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    let mut out = (vec![], vec![]);
    for p in [entete::retirer(c)?, infos::retirer(c)?, forme::retirer(c)?, opacite::poser(c, false)?] {
        out.0.extend(p.0);
        out.1.extend(p.1);
    }
    Ok((true, out.0, out.1))
}

/// colonne Infos d'avant, pour une fonction qui la refait
pub(crate) fn sans_infos(t: &mut Modele) -> Result<bool> {
    infos::defaire(t)
}

pub const ECRAN: Ecran = Ecran { nom: "fiche_alignee", parent: None, appliquer, retirer, bundles: &[], autres: None };
