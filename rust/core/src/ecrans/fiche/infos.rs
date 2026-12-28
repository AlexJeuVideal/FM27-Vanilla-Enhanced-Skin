//! Colonne Infos en Petit (essai_infos_petit v6) : caractéristiques à place fixe qui défilent, Entraînement en bas, légende
//! Clé / Préférables sur le trait de Pour / Contre (sous la colonne Gardien chez un gardien).
//! La légende reste dans le remapper `isinpossession` de FM : en dehors, ses couleurs sont fausses.

use super::*;

const MODELE: &str = "PlayerAttributesLargeBlock";
const TRAITS: &str = "PlayerTraitsFrameList";
const PREFIXE: &str = "UIPickerInfosPetit";
const NOM: &str = "UIPickerInfosPetitTraits-v6";
/// classes à nous : …r<règle d'avant>, …largeur
const MARQUE: &str = "uipicker-infos-petit-";
const LARGEUR: &str = "width-100-percent";
/// largeur (%) de la colonne Physique, 3e tiers du tableau
const PHYSIQUE: f64 = 32.7;
/// marge au-dessus du trait de Pour / Contre
const TRAIT: f64 = 8.0;
const LEGENDE: f64 = 40.0;
/// bas du dernier attribut du gardien : titre 19 + 13 lignes de 28
const GARDIEN: f64 = 383.0;
const BAS: f64 = 8.0;
/// autour d'éléments d'origine : à remettre en place au retrait
const ENVELOPPES: [&str; 2] = ["UIPickerInfosPetitTraits-v", "UIPickerInfosPetitLegendeAutres"];
/// vues Pizza / Stats : copies de la vue attributs
const COPIES: [&str; 2] = ["UIPickerStats90Pizza", "UIPickerStats90Vue"];
const COLONNE: &str = "column-direction-normal";
const CLE: &str = "AttributesKey";
const TABLEAU: &str = "AttributesTableTemplate";

fn dans_copie(t: &Modele, mut r: i64) -> bool {
    while let Some(p) = t.parent_de(r) {
        if COPIES.contains(&t.nom(p).as_str()) {
            return true;
        }
        r = p;
    }
    false
}

fn reste() -> Css {
    css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-height" => 0 }
}

/// élément `modele` recopié vide
fn enveloppe(o: &mut Ouvert, modele: i64, parent: i64, index: Option<usize>, nom: &str, css: Css) -> Result<i64> {
    let v = o.t.cloner_simple(modele, parent, index)?;
    nommer(&mut o.t, v, &format!("{PREFIXE}{nom}"));
    fixer_classes(&mut o.t, v, &["align-self-stretch", COLONNE]);
    if !css.is_empty() {
        styler(o, v, css)?;
    }
    Ok(v)
}

fn caracteristiques(c: &Contexte, o: &mut Ouvert, info: i64, petit: i64, hors: i64) -> Result<()> {
    let src = c.actuel(TRAITS)?;
    let instance = trouve(&o.t, info, "caractéristiques", |r| o.t.template_alias(r) == TRAITS)?;
    let p = o.t.parent_de(instance).unwrap_or(info);
    if p != info {
        return Err(manque("caractéristiques dans Infos"));
    }
    let i = crate::hierarchie::index_de(&o.t, info, instance);
    let e = enveloppe(o, hors, info, Some(i), "Traits-v6", css! { "flex-shrink" => 0 })?;
    o.t.deplacer(instance, e, None)?;
    let v = enveloppe(o, petit, info, Some(i + 1), "TraitsPetit", reste())?;
    let r = src.t.racine().and_then(|r| src.t.enfants(r).first().copied()).ok_or_else(|| manque(TRAITS))?;
    o.t.copier_usings(&src.t, r);
    let copie = o.t.cloner_externe(&src.t, r, v, None)?;
    o.f.copier_de(&src.f, &mut o.t, copie)?;
    let nomme = |o: &Ouvert, nom: &str| trouve(&o.t, copie, nom, |r| o.t.nom(r) == nom);
    let titre = nomme(o, "TraitsTitleFrame")?;
    let mut r = nomme(o, "UIPickerTraitsDefilement")?;
    sans_style(o, r, crate::styles::propriete("max-height").map_or(0, |p| p.0))?;
    // toute la chaîne remplit la place, le titre garde sa hauteur
    while r != v {
        styler(o, r, reste())?;
        r = o.t.parent_de(r).ok_or_else(|| manque(TRAITS))?;
    }
    styler(o, titre, css! { "flex-shrink" => 0 })
}

fn entrainement(o: &mut Ouvert, info: i64) -> Result<()> {
    let bloc = trouve(&o.t, info, "entraînement", |r| o.t.nom(r) == "UIPickerEntrainementRapide")?;
    retouche(o, bloc, MARQUE, css! { "flex-shrink" => 0 })?;
    let menus = trouve(&o.t, bloc, "menus d'entraînement", |r| o.t.nom(r) == "Dropdowns")?;
    retouche(o, menus, MARQUE, css! { "margin-bottom" => BAS })?; // affichés en Petit seulement
    let groupes = o.t.enfants(menus);
    if groupes.len() != 4 {
        return Err(manque("4 menus d'entraînement"));
    }
    for g in groupes {
        let [libelle, menu] = <[i64; 2]>::try_from(o.t.enfants(g)).map_err(|_| manque("4 menus d'entraînement"))?;
        retouche(o, g, MARQUE, css! { "margin-top" => 8 })?;
        retouche(o, libelle, MARQUE, css! { "margin-bottom" => 3 })?;
        if !o.t.classes(menu).iter().any(|c| c == LARGEUR) {
            ajouter_classes(&mut o.t, menu, &[LARGEUR, &format!("{MARQUE}largeur")]);
        }
    }
    Ok(())
}

/// légende du Petit dans la boîte, avec les couleurs avec / sans ballon
fn remplir(o: &mut Ouvert, b: i64, petit: i64, remapper: i64, cle: i64) -> Result<i64> {
    let m = enveloppe(o, remapper, b, None, "LegendeBallon", reste())?;
    let v = o.t.cloner_simple(petit, m, None)?;
    nommer(&mut o.t, v, &format!("{PREFIXE}LegendePetit"));
    poser_classes(&mut o.t, v, &["align-self-stretch"]);
    let k = o.t.cloner(cle, v, None)?;
    poser_classes(&mut o.t, k, &["align-self-centre"]);
    Ok(v)
}

fn legende(o: &mut Ouvert, petit: i64) -> Result<()> {
    let ancienne = trouve(&o.t, petit, "légende", |r| o.t.template_alias(r) == CLE)?;
    let remapper_de = |r: i64| {
        let p = o.t.parent_de(r)?;
        o.t.enfants(p).into_iter().find(|&k| o.t.nom(k) == "AttributesKeyRemapper").map(|k| (p, k))
    };
    let pc = premier(&o.t, None, |r| o.t.nom(r) == "UIPickerPourContreBas" && remapper_de(r).is_some() && !dans_copie(&o.t, r))
        .ok_or_else(|| manque("Pour / Contre"))?;
    let (table, remapper) = remapper_de(pc).ok_or_else(|| manque("Pour / Contre"))?;
    let nom = format!("{PREFIXE}LegendeChamp");
    let b = boite(
        o,
        pc,
        css! { "position" => "absolute", "top" => TRAIT - LEGENDE, "right" => 0, "height" => LEGENDE, "width" => pct(PHYSIQUE) },
        &[COLONNE],
        &nom,
    )?;
    o.t.vers_visible(b, petit, "person.IsGoalkeeper", true, &nom)?;
    remplir(o, b, petit, remapper, ancienne)?;
    legende_gardien(o, table, petit, remapper, ancienne)?;
    // Moyen / Grand : à sa place, seulement remise dans le remapper
    let autre = premier(&o.t, None, |r| {
        r != ancienne && o.t.template_alias(r) == CLE && o.t.parent_de(r).is_some_and(|p| o.t.nom(p) == "UIPickerSmallGauche")
    })
    .ok_or_else(|| manque("légende de Moyen / Grand"))?;
    let p = o.t.parent_de(autre).ok_or_else(|| manque("légende de Moyen / Grand"))?;
    let i = crate::hierarchie::index_de(&o.t, p, autre);
    let m = enveloppe(o, remapper, p, Some(i), "LegendeAutres", css! { "flex-grow" => 0, "flex-shrink" => 0 })?;
    o.t.deplacer(autre, m, None)?;
    retouche(o, petit, MARQUE, css! { "flex-grow" => 0 })?;
    retouche(o, ancienne, MARQUE, css! { "display" => AUCUN })
}

/// par-dessus les 2 tableaux du gardien (recopié en Grand, modèle inclus sinon) : un seul est affiché à la fois
fn legende_gardien(o: &mut Ouvert, table: i64, petit: i64, remapper: i64, cle: i64) -> Result<()> {
    let inclus = |t: &Modele, k: i64| t.parcours(Some(k)).into_iter().any(|r| t.template_alias(r) == TABLEAU);
    let hotes: Vec<i64> = o
        .t
        .enfants(table)
        .into_iter()
        .filter(|&k| inclus(&o.t, k) || o.t.parcours(Some(k)).into_iter().any(|r| o.t.nom(r) == "IsGoalkeeper"))
        .collect();
    if !hotes.iter().any(|&k| inclus(&o.t, k)) {
        return Err(manque("tableau du gardien"));
    }
    let nom = format!("{PREFIXE}LegendeGardien");
    for hote in hotes {
        let b = boite(
            o,
            hote,
            css! { "position" => "absolute", "top" => GARDIEN, "bottom" => -TRAIT, "left" => 0, "width" => pct(PHYSIQUE) },
            &[COLONNE],
            &nom,
        )?;
        o.t.vers_visible(b, petit, "person.IsGoalkeeper", false, &nom)?;
        let v = remplir(o, b, petit, remapper, cle)?;
        styler(o, v, css! { "justify-content" => "center" })?;
    }
    Ok(())
}

pub(super) fn defaire(t: &mut Modele) -> Result<bool> {
    let mut n = false;
    for r in t.trouver(|t, r| t.nom(r).starts_with(PREFIXE)) {
        if t.reference(r).is_none() {
            continue;
        }
        let nom = t.nom(r);
        if ENVELOPPES.iter().any(|e| nom.starts_with(e)) { deballer(t, r)? } else { t.retirer(r) }
        n = true;
    }
    n |= rendre(t, MARQUE);
    let notre = format!("{MARQUE}largeur");
    for r in t.trouver(|t, r| t.classes(r).contains(&notre)) {
        garder_classes(t, r, |c| c != notre && c != LARGEUR);
        n = true;
    }
    Ok(n)
}

pub(super) fn poser(c: &Contexte) -> Result<Partie> {
    let mut o = c.actuel(MODELE)?;
    let nous = o.t.trouver(|t, r| t.nom(r).starts_with(PREFIXE));
    // une vue refaite par-dessus nous nous a recopiés : on se retire de partout, puis on se repose
    if nous.iter().any(|&r| o.t.nom(r) == NOM) && !nous.iter().any(|&r| dans_copie(&o.t, r)) {
        return Ok((vec![], vec![]));
    }
    defaire(&mut o.t)?;
    let info = premier(&o.t, None, |r| o.t.nom(r) == "InfoBlockFrame" && !dans_copie(&o.t, r)).ok_or_else(|| manque("colonne Infos"))?;
    let hors_petit = |r: i64| o.t.classes(r).iter().any(|c| c == "uipicker-small-gauche-hors");
    let gauches: Vec<i64> = o.t.enfants(info).into_iter().filter(|&r| o.t.nom(r) == "UIPickerSmallGauche").collect();
    let petit = gauches.iter().copied().find(|&r| !hors_petit(r));
    let hors = gauches.iter().copied().find(|&r| hors_petit(r));
    let (Some(petit), Some(hors)) = (petit, hors) else { return Err(manque("repères du Petit (fiche joueur +)")) };
    caracteristiques(c, &mut o, info, petit, hors)?;
    entrainement(&mut o, info)?;
    legende(&mut o, petit)?;
    Ok((vec!["colonne Infos rangée en Petit, légende sous les attributs".into()], ecrire(o, None)?))
}

pub(super) fn retirer(c: &Contexte) -> Result<Partie> {
    let mut o = c.actuel(MODELE)?;
    if !defaire(&mut o.t)? {
        return Ok((vec![], vec![]));
    }
    Ok((vec!["colonne Infos d'avant remise".into()], ecrire(o, None)?))
}
