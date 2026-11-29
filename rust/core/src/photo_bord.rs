//! Photos des personnes : plus de fine barre au-dessus des photos détourées (2026-11-29, ex-`essai_photo_bord.py`
//! validé ; Rust seulement).
//!
//! La barre = le bas de la photo (le maillot) : FM lisse la texture réduite en la répétant, la rangée du bas déborde
//! d'1 px en haut de l'image ; invisible sur les photos encadrées (haut opaque). Modèle PersonPicture de FM (toutes
//! les photos de personnes) : chaque SIImage lit l'image recadrée de RECADRAGE en haut et en bas (`uv`, fractions de
//! l'image, 0, 0 = en bas à gauche) : le bord n'est plus lu. Seul écrivain du modèle : repart toujours de l'original.

use crate::modele::Modele;
use crate::notes::Atelier;
use crate::separateur::trouver;
use crate::typetree::Result;
use crate::value::Value;

pub const MARQUEUR: &str = "photo_bord";
pub const MODELE: &str = "PersonPicture";
const RECADRAGE: f64 = 0.01;
const MARQUE: &str = "uipicker-photo-bord-v1";
/// nos marques (fonction + essai d'avant)
const PREFIXES: [&str; 2] = ["uipicker-photo-bord-v", "uipicker-essai-photo-bord-v"];

fn classes(m: &Modele) -> Vec<String> {
    m.parcours(None).into_iter().flat_map(|r| m.classes(r)).collect()
}

fn sale(m: &Modele) -> bool {
    classes(m).iter().any(|c| PREFIXES.iter().any(|p| c.starts_with(p)))
}

fn images(m: &Modele) -> Vec<i64> {
    m.parcours(None).into_iter().filter(|&r| m.type_name(r).ends_with("SIImage")).collect()
}

/// Recadre les images de PersonPicture ; message (déjà fait, introuvable, fait).
pub fn appliquer(ateliers: &mut [Atelier], originaux: &[Option<Atelier>]) -> Result<String> {
    let Some((i, pid)) = trouver(ateliers, MODELE) else {
        return Ok(format!("{MODELE} introuvable (le jeu a changé ?), ignoré"));
    };
    let actuel = Modele::depuis(ateliers[i].lire(pid)?)?;
    if classes(&actuel).iter().any(|c| c == MARQUE) {
        return Ok(format!("{MODELE} : déjà appliqué"));
    }
    let mut t = match originaux.get(i).and_then(Option::as_ref).and_then(|o| o.lire(pid).ok()) {
        Some(v) => Modele::depuis(v)?,
        None if sale(&actuel) => return Ok(format!("{MODELE} : pas de sauvegarde d'origine, laissé tel quel")),
        None => actuel,
    };
    let imgs = images(&t);
    if imgs.is_empty() {
        return Ok(format!("{MODELE} : images introuvables (le jeu a changé ?), ignoré"));
    }
    for &r in &imgs {
        let mut uv = Value::map();
        uv.set("x", Value::Float(0.0));
        uv.set("y", Value::Float(RECADRAGE));
        uv.set("width", Value::Float(1.0));
        uv.set("height", Value::Float(1.0 - 2.0 * RECADRAGE));
        if let Some(sd) = t.sd_mut(r) {
            sd.set("uv", uv);
            sd.set("uv_UxmlAttributeFlags", Value::Int(1));
        }
        let mut cls = t.classes(r);
        cls.push(MARQUE.to_string());
        t.set_classes(r, cls);
    }
    t.finir();
    ateliers[i].poser(pid, t.vers_value());
    Ok(format!(
        "{MODELE} : {} images de photo recadrées de {:.0} % en haut et en bas (bord lissé plus lu)",
        imgs.len(),
        RECADRAGE * 100.0
    ))
}

/// Remet PersonPicture d'origine s'il porte nos marques ; message ou None (rien à faire).
pub fn retirer(ateliers: &mut [Atelier], originaux: &[Option<Atelier>]) -> Result<Option<String>> {
    let Some((i, pid)) = trouver(ateliers, MODELE) else { return Ok(None) };
    if !sale(&Modele::depuis(ateliers[i].lire(pid)?)?) {
        return Ok(None);
    }
    let Some(tt) = originaux.get(i).and_then(Option::as_ref).and_then(|o| o.lire(pid).ok()) else {
        return Ok(Some(format!("{MODELE} : pas de sauvegarde d'origine")));
    };
    ateliers[i].poser(pid, tt);
    Ok(Some(format!("{MODELE} : remis d'origine")))
}
