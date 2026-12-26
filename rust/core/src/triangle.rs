//! Image à nous ajoutée dans le bundle d'un modèle : un triangle rectangle blanc, que FM teinte et étire (polygones de la
//! Comparaison et de la fiche joueur). FM ne sait pas dessiner un polygone dont la couleur est branchée.

use crate::notes::Atelier;
use crate::typetree::{Error, Result};
use crate::value::Value;

/// n° de notre image dans le bundle (le même que l'essai Python)
pub const IMAGE: i64 = 0x5549_5049_4330_3031;
/// la même pour la fiche joueur : chaque écran se pose et se retire sans toucher à celle de l'autre
pub const IMAGE_FICHE: i64 = IMAGE + 1;
/// bundle du jeu qui donne le type et les réglages d'une image
pub const MODELE: &str = "ui-textures_assets_all.bundle";
const TEXTURE2D: i32 = 28;
const ASSETBUNDLE: i32 = 142;
const RGBA32: i64 = 4;
const COTE: usize = 256;
/// opacité du dedans ; trait du grand côté, part du rayon
const REMPLI: f64 = 0.35;
const TRAIT: f64 = 0.028;

/// blanc, angle droit en haut à gauche, plus opaque le long du grand côté ; lignes de bas en haut
fn pixels() -> Vec<u8> {
    let n = COTE as f64;
    let mut out = Vec::with_capacity(COTE * COTE * 4);
    for y in (0..COTE).rev() {
        for x in 0..COTE {
            let d = 1.0 - (x + y + 1) as f64 / n; // 0 sur le grand côté, 1 à l'angle droit
            let bord = (d * n / 2.0).clamp(0.0, 1.0);
            let trait_ = ((TRAIT - d) * n / 2.0 + 0.5).clamp(0.0, 1.0);
            let a = 255.0 * bord * (REMPLI + (1.0 - REMPLI) * trait_);
            out.extend([255, 255, 255, a.round_ties_even() as u8]);
        }
    }
    out
}

/// l'image, d'après une image du jeu
pub fn valeur(textures: &Atelier) -> Result<Value> {
    let (_, pid) = textures.exemple(TEXTURE2D).ok_or_else(|| Error("aucune image de FM à copier".into()))?;
    let mut v = textures.lire(pid)?;
    let octets = pixels();
    let mut flux = Value::map();
    flux.set("offset", Value::Int(0));
    flux.set("size", Value::Int(0));
    flux.set("path", Value::from(""));
    for (k, x) in [
        ("m_Name", Value::from("uipicker-triangle")),
        ("m_Width", Value::Int(COTE as i64)),
        ("m_Height", Value::Int(COTE as i64)),
        ("m_CompleteImageSize", Value::Int(octets.len() as i64)),
        ("m_TextureFormat", Value::Int(RGBA32)),
        ("image data", Value::Bytes(octets)),
        ("m_StreamData", flux),
    ] {
        v.set(k, x);
    }
    Ok(v)
}

/// valeur de « background-image-objet »
pub fn fond(image: i64) -> Value {
    let mut r = Value::map();
    r.set("m_FileID", Value::Int(0));
    r.set("m_PathID", Value::Int(image));
    r
}

/// modèle avec lequel l'image se charge ; None : pas une image à nous
pub fn page(image: i64) -> Option<&'static str> {
    match image {
        IMAGE => Some(crate::moneyball::comparaison::PAGE),
        IMAGE_FICHE => Some(crate::moneyball::MODELE),
        _ => None,
    }
}

fn entier(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(0)
}

/// `v` = la valeur de l'image (posée si elle manque), ou `Value::None` : image enlevée. `ateliers[i]` = bundle de l'écran.
pub fn poser(ateliers: &mut [Atelier], i: usize, image: i64, v: Value) -> Result<()> {
    let la = ateliers[i].classe_de(image).is_some();
    if matches!(v, Value::None) {
        if la {
            while precharger(&mut ateliers[i], image, None)? {}
            ateliers[i].enlever(image);
        }
        return Ok(());
    }
    let page = page(image).and_then(|m| ateliers[i].par_nom(m)).ok_or_else(|| Error("page de l'image introuvable".into()))?;
    if !la {
        let ty = ateliers.iter().find_map(|a| a.exemple(TEXTURE2D)).ok_or_else(|| Error("aucune image de FM à copier".into()))?.0.clone();
        ateliers[i].ajouter(image, page, &ty)?;
    }
    while precharger(&mut ateliers[i], image, None)? {} // l'essai Python l'inscrivait parfois deux fois
    precharger(&mut ateliers[i], image, Some(page))?;
    ateliers[i].poser(image, v);
    Ok(())
}

/// Liste des objets chargés avec le modèle `page` : notre image y entre (ou en sort : None), les plages suivantes se décalent.
/// false : elle n'y était pas.
fn precharger(a: &mut Atelier, image: i64, page: Option<i64>) -> Result<bool> {
    let quoi = || Error("liste de chargement du bundle introuvable".into());
    let ab = a.exemple(ASSETBUNDLE).ok_or_else(quoi)?.1;
    let mut v = a.lire(ab)?;
    let plages: Vec<(i64, i64, i64)> = v
        .get("m_Container")
        .and_then(Value::as_list)
        .ok_or_else(quoi)?
        .iter()
        .filter_map(|x| if let Value::Pair(_, p) = x { Some(p) } else { None })
        .map(|p| (entier(p, "preloadIndex"), entier(p, "preloadSize"), p.get("asset").map_or(0, |r| entier(r, "m_PathID"))))
        .collect();
    let table = v.get_mut("m_PreloadTable").and_then(Value::as_list_mut).ok_or_else(quoi)?;
    let (fin, pas, nous) = if let Some(page) = page {
        let p = plages.iter().find(|p| p.2 == page).ok_or_else(quoi)?;
        let fin = p.0 + p.1;
        table.insert(fin as usize, fond(image));
        (fin, 1, (p.0, p.1))
    } else {
        let Some(fin) = table.iter().position(|r| *r == fond(image)) else { return Ok(false) };
        table.remove(fin);
        let fin = fin as i64;
        let p = plages.iter().find(|p| p.0 <= fin && fin < p.0 + p.1).ok_or_else(quoi)?;
        (fin, -1, (p.0, p.1))
    };
    for x in v.get_mut("m_Container").and_then(Value::as_list_mut).ok_or_else(quoi)? {
        let Value::Pair(_, p) = x else { continue };
        let (debut, taille) = (entier(p, "preloadIndex"), entier(p, "preloadSize"));
        if (debut, taille) == nous {
            p.set("preloadSize", Value::Int(taille + pas));
        } else if debut >= fin {
            p.set("preloadIndex", Value::Int(debut + pas));
        }
    }
    a.poser(ab, v);
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triangle_du_bon_cote() {
        let p = pixels();
        let alpha = |x: usize, haut: usize| p[((COTE - 1 - haut) * COTE + x) * 4 + 3];
        assert_eq!(alpha(0, 0), 89); // angle droit : le remplissage
        assert_eq!(alpha(COTE - 1, COTE - 1), 0);
        assert!(alpha(126, 126) > 200); // le trait
    }
}
