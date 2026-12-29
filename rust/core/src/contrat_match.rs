//! Fenêtre du joueur ouverte en match (`MatchPlayerReport`) : infos de contrat dans son bandeau (essai_contrat_match v2,
//! validé en jeu le 2026-12-29). Le bloc de droite de l'infobulle hors match ([club, temps de jeu | valeur, salaire + fin])
//! est copié à droite des étoiles, avec les relais de FM qui le nourrissent. Seul propriétaire du bandeau.

use crate::cellule::{remettre, typ};
use crate::club_page_bas::{copier_usings_parcours, premier};
use crate::modele::Modele;
use crate::notes::Atelier;
use crate::staff::{Lecture, Ouvert};
use crate::typetree::Result;
use crate::value::Value;

pub type Ecrit = (usize, i64, Value);

pub const MARQUEUR: &str = "match_contrat_joueur";
const MODELE: &str = "PlayerReportOverviewSummaryBlock_8x1";
const SOURCE: &str = "report-player-banner-tooltip";
const PREFIXE: &str = "UIPickerContratMatch";
const NOM: &str = "UIPickerContratMatch-v2";
const CLASSE: &str = "uipicker-contrat-match-v2";

fn marque(t: &Modele) -> bool {
    t.parcours(None).into_iter().any(|r| t.nom(r).starts_with(PREFIXE))
}

fn origine_relais(m: &Value) -> String {
    m.get("from").and_then(Value::as_str).unwrap_or_default().to_lowercase()
}

fn relais_de(t: &Modele, r: i64) -> Vec<Value> {
    t.sd(r).and_then(|d| d.get("Mappings")).and_then(Value::as_list).map(|l| l.to_vec()).unwrap_or_default()
}

/// La bannière de l'infobulle réduite EN MÉMOIRE à relais > composants > bloc de droite ; rend le relais.
fn bloc_source(t: &mut Modele) -> Result<Option<i64>> {
    let Some(contrat) = premier(t, None, |t, r| t.nom(r) == "contract-info") else { return Ok(None) };
    let Some(droite) = t.parent_de(contrat) else { return Ok(None) };
    let Some(mini) = t.parent_de(droite) else { return Ok(None) };
    let Some(comp) = t.parent_de(mini) else { return Ok(None) };
    let relais = premier(t, None, |t, r| {
        typ(t, r).ends_with("BindingRemapper") && relais_de(t, r).iter().any(|m| origine_relais(m) == "localteam")
    });
    let Some(relais) = relais else { return Ok(None) };
    if t.nom(mini) != "report-player-banner-min" || !typ(t, comp).ends_with("ComponentElement") {
        return Ok(None);
    }
    t.deplacer(droite, comp, None)?;
    t.retirer(mini);
    t.deplacer(comp, relais, None)?;
    for k in t.enfants(relais) {
        if k != comp {
            t.retirer(k);
        }
    }
    let utiles: Vec<Value> = relais_de(t, relais)
        .into_iter()
        .filter(|m| matches!(origine_relais(m).as_str(), "localteam" | "teamcontainer"))
        .collect();
    if let Some(sd) = t.sd_mut(relais) {
        sd.set("Mappings", Value::List(utiles));
    }
    Ok(Some(relais))
}

/// La classe de FM bloque le contenu à 640 px (fenêtre ~968) : toute la largeur ; le groupe de droite garde sa taille,
/// seul un nom trop long se coupe (« … »).
fn elargir(o: &mut Ouvert, droite: i64) -> Result<bool> {
    let t = &o.t;
    let nom = premier(t, None, |t, r| t.liaison(r, "TextBinding").as_deref() == Some("Person.Name"));
    let (Some(ligne), Some(nom)) = (t.parent_de(droite), nom) else { return Ok(false) };
    let (Some(cadre), Some(&gauche)) = (t.parent_de(ligne), t.enfants(ligne).first()) else { return Ok(false) };
    let (Some(haut), Some(&photo)) = (t.parent_de(nom), t.enfants(gauche).first()) else { return Ok(false) };
    let Some(textes) = t.parent_de(haut) else { return Ok(false) };
    if gauche == droite {
        return Ok(false);
    }
    let mut cent = Value::map();
    cent.set("unit", Value::Int(2));
    cent.set("value", Value::Float(100.0));
    o.f.styler(&mut o.t, cadre, &[("width", cent.clone())])?;
    for r in [droite, photo] {
        o.f.styler(&mut o.t, r, &[("flex-shrink", Value::Float(0.0))])?;
    }
    for r in [gauche, textes, nom] {
        o.f.styler(
            &mut o.t,
            r,
            &[("flex-shrink", Value::Float(1.0)), ("min-width", Value::Float(0.0)), ("overflow", Value::from("hidden"))],
        )?;
    }
    o.f.styler(&mut o.t, haut, &[("max-width", cent)])?;
    let mut classes = o.t.classes(nom);
    classes.extend(["content-no-wrap".to_string(), "content-ellipsis".to_string()]);
    o.t.set_classes(nom, classes);
    Ok(true)
}

pub fn appliquer(l: &Lecture) -> Result<(bool, Vec<String>, Vec<Ecrit>)> {
    let rate = |m: &str| Ok((false, vec![m.to_string()], vec![]));
    let Some(actuel) = l.ouvrir(MODELE, false)? else {
        return rate("fenêtre du joueur en match : modèle introuvable, rien fait");
    };
    if actuel.t.parcours(None).into_iter().any(|r| actuel.t.nom(r) == NOM) {
        return Ok((true, vec!["fenêtre du joueur en match : déjà appliqué".into()], vec![]));
    }
    let (Some(mut o), Some(mut src)) = (l.ouvrir(MODELE, true)?, l.ouvrir(SOURCE, true)?) else {
        return rate("fenêtre du joueur en match : modèle introuvable, rien fait");
    };
    if marque(&o.t) {
        return rate("fenêtre du joueur en match : pas de sauvegarde d'origine propre, rien fait");
    }
    let droite = premier(&o.t, None, |t, r| t.nom(r) == "layout-divider-solid-vertical-3").and_then(|r| o.t.parent_de(r));
    let (Some(droite), Some(relais)) = (droite, bloc_source(&mut src.t)?) else {
        return rate("fenêtre du joueur en match : bloc contrat de FM introuvable, rien fait");
    };
    if !elargir(&mut o, droite)? {
        return rate("fenêtre du joueur en match : bandeau introuvable, rien fait");
    }
    let b = o.t.cloner_externe(&src.t, relais, droite, None)?;
    o.f.copier_de(&src.f, &mut o.t, b)?;
    copier_usings_parcours(&mut o.t, &src.t, relais);
    o.t.set_classes(b, vec![CLASSE.into(), "row-direction-normal".into(), "align-self-stretch".into()]);
    if let Some(sd) = o.t.sd_mut(b) {
        sd.set("name", Value::from(NOM));
        sd.set("name_UxmlAttributeFlags", Value::Int(1));
    }
    o.f.styler(&mut o.t, b, &[("flex-shrink", Value::Float(0.0))])?;
    o.t.finir();
    let ecrits = vec![(o.i, o.f.path_id, o.f.valeur), (o.i, o.pid, o.t.vers_value())];
    Ok((true, vec!["fenêtre du joueur en match : infos de contrat ajoutées à droite du bandeau".into()], ecrits))
}

pub fn retirer(ateliers: &mut [Atelier], originaux: &[Option<Atelier>]) -> Result<Vec<String>> {
    let sale = |noms: &[String]| noms.iter().any(|n| n.starts_with(PREFIXE));
    Ok(vec![remettre(ateliers, originaux, MODELE, &sale)?.unwrap_or_else(|| "rien à retirer".into())])
}
