//! Match en direct : pendant les temps faibles (écran des tuiles), photo du stade de l'équipe à domicile en fond de
//! tout l'écran, sous un voile sombre (port de `match/stade_match.py`, v3).
//!
//! Calque dans `OverviewHeader` : 1er enfant du parent de `#SIVisible_GameStarted` (copie de ce SIVisible sur
//! `match.IsInOverview`), dessiné avant le bandeau et l'écran des tuiles ; hauteur = largeur / RATIO (cale à marge
//! du bas en %), photo 16:9 entière dans tous les affichages d'infos du match. Dedans, de bas en haut : aplat couleur
//! du club, stade générique, photo du club (comme `club_page_bas`, chemins vers `match.HomeTeam.`), voile.
//! `OverviewHeader` est aussi écrit par `match_haut` : seulement nos éléments ajoutés / retirés, sur le modèle actuel.

use crate::club_page_bas::{binding_path_bytes, couleur, muter_arguments, pct, photo_club, premier, remplacer_arg_val, stade_defaut_sous};
use crate::modele::Modele;
use crate::pouces::Ecrit;
use crate::staff::{Lecture, Ouvert};
use crate::typetree::Result;
use crate::uiargs::{arg_type, build_args, parse_args};
use crate::value::Value;

pub const MARQUEUR: &str = "stade_match";
pub const NOM_MATCH: &str = "ui-visualtreeassets_assets_matchvisualtreeassetpreload.bundle";
pub const OPTION: &str = "stade_match_voile";
pub const VOILE_BASE: &str = "82";
const VOILE_RGB: [f64; 3] = [0.05, 0.06, 0.08];
const EQUIPE: &str = "match.HomeTeam.";
const RATIO: f64 = 1280.0 / 720.0;
const MODELE: &str = "OverviewHeader";
const SOURCE_VIDE: (&str, &str) = ("OverviewPrototype", "Empty");
const SOURCE_VISIBLE: &str = "SIVisible_GameStarted";
const PREFIXE: &str = "UIPickerStadeFond";
const PREFIXE_ESSAI: &str = "UIPickerStadeMatch";

/// Valeur du voile (option ; chiffres seulement, sinon la base).
pub fn voile(option: Option<&str>) -> String {
    match option {
        Some(v) if !v.is_empty() && v.chars().all(|c| c.is_ascii_digit()) => v.to_string(),
        _ => VOILE_BASE.to_string(),
    }
}

pub fn nom_racine(voile: &str) -> String {
    if voile == VOILE_BASE {
        format!("{PREFIXE}-v3")
    } else {
        format!("{PREFIXE}-v3-{voile}")
    }
}

fn nos(t: &Modele) -> Vec<i64> {
    t.parcours(None)
        .into_iter()
        .filter(|&r| {
            let n = t.nom(r);
            n.starts_with(PREFIXE) || n.starts_with(PREFIXE_ESSAI)
        })
        .collect()
}

/// nos éléments du plus haut niveau (les enfants partent avec eux)
fn hauts(t: &Modele) -> Vec<i64> {
    let n = nos(t);
    n.iter().copied().filter(|&r| t.parent_de(r).map_or(true, |p| !n.contains(&p))).collect()
}

fn sd_set(t: &mut Modele, r: i64, k: &str, v: Value) {
    if let Some(sd) = t.sd_mut(r) {
        sd.set(k, v);
    }
}

fn regle_vide(t: &mut Modele, r: i64) {
    if let Some(e) = t.elem_mut(r) {
        e.set("m_RuleIndex", Value::Int(-1));
    }
}

fn plein() -> Vec<(&'static str, Value)> {
    vec![
        ("position", Value::from("absolute")),
        ("left", Value::Float(0.0)),
        ("top", Value::Float(0.0)),
        ("right", Value::Float(0.0)),
        ("bottom", Value::Float(0.0)),
        ("width", pct(100.0)),
        ("height", pct(100.0)),
    ]
}

fn vide(t: &mut Modele, s: &Modele, modele: i64, parent: i64, index: Option<usize>) -> Result<i64> {
    let r = t.cloner_externe(s, modele, parent, index)?;
    t.set_classes(r, vec![]);
    regle_vide(t, r);
    sd_set(t, r, "name", Value::from(""));
    sd_set(t, r, "name_UxmlAttributeFlags", Value::Int(0));
    Ok(r)
}

/// chemins « Team.… » des arguments du chargeur d'images -> `equipe` (« match.HomeTeam. ») ; l'objet ET ses 3 couleurs :
/// une couleur qui vise l'objet = InvalidCastException vers Color32 chez FM (Portail v15)
pub(crate) fn vers_domicile(t: &mut Modele, r: i64, equipe: &str) -> Result<()> {
    let Some(sd) = t.sd_mut(r) else { return Ok(()) };
    muter_arguments(sd, b"BindingPath", &mut |raw| {
        let mut args = parse_args(raw)?;
        for a in args.iter_mut() {
            let (ty, j) = arg_type(a)?;
            if ty.starts_with("SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]") {
                let rest = &a[j..];
                if rest.len() >= 2 {
                    let chemin = String::from_utf8_lossy(&rest[2..]).to_string();
                    if let Some(suite) = chemin.strip_prefix("Team.") {
                        *a = remplacer_arg_val(a, &binding_path_bytes(&format!("{equipe}{suite}")))?;
                    }
                }
            }
        }
        Ok(build_args(&args))
    })
}

fn poser(l: &Lecture, o: &mut Ouvert, voile: &str) -> Result<String> {
    let src = l.ouvrir(SOURCE_VIDE.0, false)?;
    let modele_vide = src.as_ref().and_then(|s| premier(&s.t, None, |t, r| t.nom(r) == SOURCE_VIDE.1));
    let visible = premier(&o.t, None, |t, r| t.nom(r) == SOURCE_VISIBLE);
    let (Some(src), Some(modele_vide), Some(visible)) = (src, modele_vide, visible) else {
        return Ok(format!(
            "#{} ({}) / #{} introuvables (le jeu a changé ?)",
            SOURCE_VIDE.1, SOURCE_VIDE.0, SOURCE_VISIBLE
        ));
    };
    let Some(racine) = o.t.parent_de(visible) else {
        return Ok(format!("#{SOURCE_VISIBLE} : parent introuvable"));
    };
    let (t, f) = (&mut o.t, &mut o.f);
    // 1er enfant : dessiné sous le bandeau et sous l'écran des tuiles
    let seul = t.cloner_simple(visible, racine, Some(0))?;
    t.set_classes(seul, vec![]);
    regle_vide(t, seul);
    if let Some(sd) = t.sd_mut(seul) {
        sd.set("name", Value::from(nom_racine(voile)));
        sd.set("name_UxmlAttributeFlags", Value::Int(1));
        if let Some(b) = sd.get_mut("Binding") {
            b.set("m_kind", Value::Int(1));
            if let Some(p) = b.get_mut("m_direct").and_then(|d| d.get_mut("Path")) {
                p.set("m_path", Value::from("match.IsInOverview"));
            }
        }
        sd.set("InvertDirectBinding", Value::Int(0));
        sd.set("InvertDirectBinding_UxmlAttributeFlags", Value::Int(1));
    }
    f.styler(
        t,
        seul,
        &[
            ("position", Value::from("absolute")),
            ("left", Value::Float(0.0)),
            ("right", Value::Float(0.0)),
            ("top", Value::Float(0.0)),
            ("width", pct(100.0)),
            ("overflow", Value::from("hidden")),
        ],
    )?;
    // hauteur = largeur / RATIO : cale (dans le flux) à marge du bas en % (calculée sur la largeur)
    let cale = vide(t, &src.t, modele_vide, seul, Some(0))?;
    sd_set(t, cale, "name", Value::from(format!("{PREFIXE}Cale")));
    sd_set(t, cale, "name_UxmlAttributeFlags", Value::Int(1));
    let marge = (100.0 / RATIO * 10000.0).round() / 10000.0;
    f.styler(
        t,
        cale,
        &[
            ("width", pct(100.0)),
            ("height", Value::Float(0.0)),
            ("flex-shrink", Value::Float(0.0)),
            ("padding-bottom", pct(marge)),
        ],
    )?;
    let cadre = vide(t, &src.t, modele_vide, seul, Some(0))?;
    sd_set(t, cadre, "name", Value::from(format!("{PREFIXE}Cadre")));
    sd_set(t, cadre, "name_UxmlAttributeFlags", Value::Int(1));
    let mut css = plein();
    css.push(("overflow", Value::from("hidden")));
    f.styler(t, cadre, &css)?;
    let Some(photo) = photo_club(l, t, f, cadre, Some(0))? else {
        return Ok("AboutClubTile_4x8 : image du logo introuvable".into());
    };
    vers_domicile(t, photo, EQUIPE)?;
    if let Some(err) = stade_defaut_sous(l, t, f, cadre, photo, &format!("{EQUIPE}Club.TitlebarBackgroundColour"))? {
        return Ok(err);
    }
    let v = vide(t, &src.t, modele_vide, cadre, None)?; // dernier enfant : par-dessus la photo
    let alpha = voile.parse::<f64>().unwrap_or(82.0) / 100.0;
    let mut css = plein();
    css.push(("background-color", couleur([VOILE_RGB[0], VOILE_RGB[1], VOILE_RGB[2], alpha])));
    f.styler(t, v, &css)?;
    for r in t.parcours(Some(seul)) {
        sd_set(t, r, "pickingMode", Value::Int(1)); // Ignore : les clics passent au bandeau et aux tuiles
        sd_set(t, r, "pickingMode_UxmlAttributeFlags", Value::Int(1));
    }
    Ok(format!("photo du stade à domicile en fond de l'écran des tuiles (voile {voile} %)"))
}

fn finir(mut o: Ouvert, ecrits: &mut Vec<Ecrit>) {
    o.t.finir();
    if o.f.modifiee {
        ecrits.push((o.i, o.f.path_id, o.f.valeur));
    }
    ecrits.push((o.i, o.pid, o.t.vers_value()));
}

/// `l` = `[match, global, gameworld]`. Renvoie (ok, déjà appliqué, messages, écrits).
pub fn appliquer(l: &Lecture, voile: &str) -> Result<(bool, bool, Vec<String>, Vec<Ecrit>)> {
    let Some(mut o) = l.ouvrir(MODELE, false)? else {
        return Ok((false, false, vec![format!("{MODELE} : introuvable (renommé par une mise à jour ?), ignoré")], vec![]));
    };
    let nom = nom_racine(voile);
    let vieux = hauts(&o.t);
    if vieux.iter().any(|&r| o.t.nom(r) == nom) {
        return Ok((true, true, vec![format!("{MODELE} : déjà appliqué")], vec![]));
    }
    for &r in &vieux {
        o.t.retirer(r);
    }
    let msg = poser(l, &mut o, voile)?;
    let ligne = format!("{MODELE} : {msg}{}", if vieux.is_empty() { "" } else { " ; ancienne version remplacée" });
    if msg.contains("introuvable") {
        return Ok((false, false, vec![ligne], vec![]));
    }
    let mut ecrits = Vec::new();
    finir(o, &mut ecrits);
    Ok((true, false, vec![ligne], ecrits))
}

pub fn retirer(l: &Lecture) -> Result<(Vec<String>, Vec<Ecrit>)> {
    let Some(mut o) = l.ouvrir(MODELE, false)? else { return Ok((vec!["rien à retirer".into()], vec![])) };
    let vieux = hauts(&o.t);
    if vieux.is_empty() {
        return Ok((vec!["rien à retirer".into()], vec![]));
    }
    for r in vieux {
        o.t.retirer(r);
    }
    let mut ecrits = Vec::new();
    finir(o, &mut ecrits);
    Ok((vec![format!("{MODELE} : fond du stade retiré")], ecrits))
}
