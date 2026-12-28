//! Option « Opacité de la fiche joueur » (essai_fiche_opacite) : même opacité pour toutes les tuiles de la fiche, et d'elle
//! seule, couleurs du thème gardées. Une règle dans la feuille de PlayerReport ; reposé quand le thème change.

use super::*;

const MODELE: &str = "PlayerReport";
const RACINE: &str = "BindingRoot";
/// + opacité et couleurs : un autre choix ou un autre thème refait la règle
const PREFIXE: &str = "uipicker-fiche-opacite-";
const GRANDE: &str = "frames-player-attributes-full-block-size-max-rows";
const TUILES: [&str; 3] = ["uipicker-entete-carte", "layout-tile-interaction-none", "layout-tile-interaction-button-background"];
/// les couleurs du thème mettent 1000 sur les tuiles de l'en-tête
const SPECIFICITE: i64 = 2000;
/// couleur des tuiles de FM, sans thème
const FM: &str = "1E2129";

/// #RRGGBB(AA) -> RRGGBB
fn hexa(v: Option<String>) -> Option<String> {
    let h = v?.strip_prefix('#')?.get(..6)?.to_uppercase();
    h.bytes().all(|b| b.is_ascii_hexdigit()).then_some(h)
}

fn rgb(h: &str, a: f64) -> Value {
    let c = |i: usize| i64::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f64 / 255.0;
    crate::hierarchie::rgba([c(0), c(2), c(4), a])
}

fn est_nous(r: &Value) -> bool {
    selecteurs(r).any(|s| s.starts_with(PREFIXE))
}

fn selecteurs(regle: &Value) -> impl Iterator<Item = &str> {
    regle
        .get("m_ComplexSelectors")
        .and_then(Value::as_list)
        .unwrap_or(&[])
        .iter()
        .flat_map(|cs| cs.get("m_Selectors").and_then(Value::as_list).unwrap_or(&[]))
        .flat_map(|s| s.get("m_Parts").and_then(Value::as_list).unwrap_or(&[]))
        .filter_map(|p| p.get("m_Value").and_then(Value::as_str))
}

fn defaire(o: &mut Ouvert, racine: i64) {
    garder_classes(&mut o.t, racine, |c| !c.starts_with(PREFIXE));
    let Some(regles) = o.f.valeur.get_mut("m_Rules").and_then(Value::as_list_mut) else { return };
    for r in regles.iter_mut().filter(|r| est_nous(r)) {
        r.set("m_ComplexSelectors", Value::List(vec![]));
    }
    let seule = !regles.iter().any(|r| selecteurs(r).next().is_some());
    o.f.modifiee = true;
    // feuille branchée par nous seuls
    if seule {
        let pid = o.f.path_id;
        if let Some(l) = o.t.elem_mut(racine).and_then(|e| e.get_mut("m_Stylesheets")).and_then(Value::as_list_mut) {
            l.retain(|x| x.get("m_PathID").and_then(Value::as_i64) != Some(pid));
        }
    }
}

pub(super) fn poser(c: &Contexte, actif: bool) -> Result<Partie> {
    let mut o = c.actuel(MODELE)?;
    let racine = premier(&o.t, None, |r| o.t.nom(r) == RACINE).ok_or_else(|| manque(MODELE))?;
    let avant = o.t.classes(racine).into_iter().find(|x| x.starts_with(PREFIXE));
    let choix = (c.option)("fiche_opacite").and_then(|v| v.parse::<u32>().ok()).filter(|v| actif && *v <= 100);
    let tuiles = match (c.couleur)("tuiles") {
        Some(v) if v == "panneau" => "0A0F1E".to_string(), // tuiles « comme le grand panneau » (couleurs_interface)
        v => hexa(v).unwrap_or_else(|| FM.into()),
    };
    let grande = hexa((c.couleur)("fiche")).unwrap_or_else(|| tuiles.clone());
    let voulue = choix.map(|n| format!("{PREFIXE}{n}-{tuiles}-{grande}").to_lowercase());
    if avant == voulue {
        return Ok((vec![], vec![]));
    }
    defaire(&mut o, racine);
    let msg = match (choix, &voulue) {
        (Some(n), Some(classe)) => {
            ajouter_classes(&mut o.t, racine, &[classe]);
            brancher_feuille(&mut o, racine);
            for (h, cible) in TUILES.iter().map(|x| (&tuiles, *x)).chain([(&grande, GRANDE)]) {
                let i = o.f.ajouter_regle(&[(FOND_ID, String::new(), vec![(4, rgb(h, n as f64 / 100.0))])])?;
                selecteur(&mut o, i, SPECIFICITE, &[&[(classe, 3)], &[(cible, 3)]]);
            }
            format!("fiche joueur : tuiles à {n} %")
        }
        _ => "fiche joueur : opacité du thème".into(),
    };
    Ok((vec![msg], ecrire(o, None)?))
}
