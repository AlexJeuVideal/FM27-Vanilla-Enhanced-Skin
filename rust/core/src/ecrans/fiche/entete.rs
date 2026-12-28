//! En-tête : aiguillage de FM sur l'affichage [Grand = l'original retouché | Moyen, Petit = copies retouchées], bords et
//! hauteurs des blocs du dessous ; un seul dégradé du club, de l'en-tête jusque sous la page (essai_entete_grille v6).
//! Changer un réglage = VERSION + 1.

use super::*;
use crate::moneyball::T_SINGLE;
use crate::uiargs::write_varint;

const LOGO: f64 = 60.0;
const LOGO_PRET: f64 = 48.0;
/// HAUT + MARGE_HAUT + MARGE_BAS + 1 = 220, la hauteur d'avant : sinon la fiche tremble
const HAUT: f64 = 218.0;
const MARGE_HAUT: f64 = 12.0;
const MARGE_BAS: f64 = -11.0;
const INTERIEUR: f64 = 12.0;
const COTES: f64 = 16.0;
/// cartes en Grand, Moyen (même calcul que HAUT)
const AUTRES: [f64; 2] = [178.0, 248.0];
const GRAND_PHOTO: (f64, f64) = (125.0, 156.0);
const GRAND_PASTILLES: f64 = 0.88;
/// dessin d'entete_tuile, puis hauteur voulue
const MOYEN_MAILLOT: (f64, f64) = (229.0, 176.0);
const MOYEN_HAUT: f64 = 202.0;
const MOYEN_PHOTO: (f64, f64) = (176.0, 220.0);
/// bas du maillot et de la tête = bas du texte des sélections, depuis le milieu de la carte
const MOYEN_BAS: f64 = 97.0;
const MAILLOT: (f64, f64) = (208.0, 160.0);
const PHOTO: (f64, f64) = (154.0, HAUT - 2.0 * INTERIEUR - 2.0);
const NOM_GAUCHE: f64 = 33.0;
/// séparateurs de la grande tuile (de chaque côté d'Infos), depuis le bord droit
const INFOS: (f64, f64) = (770.0, 432.0);
const TACTIQUE: f64 = 140.0;
/// opacité de la couleur du club en haut ; 0 tout en bas
const FOND_FORCE: f32 = 0.85;

const MODELE: &str = "PlayerReportHeader";
const PREFIXE: &str = "UIPickerEnteteGrille";
const NOM: &str = "UIPickerEnteteGrille-v6";
const FOND: &str = "UIPickerEnteteGrilleFond-v6";
const FOND_P: &str = "UIPickerEnteteGrilleFond";
const LIGNE: &str = "UIPickerEnteteGrilleSelections";
/// copie cachée du dégradé de FM : sert à le remettre
const ORIGINE: &str = "UIPickerEnteteGrilleFondOrigine";
/// couleur (chemin) + opacité début / fin
const FN_DEGRADE: &str = "9f6121106098fd4478470df83d3e70ee";
const COULEUR_CLUB: &str = "teamcontainer.TitlebarBackgroundColour";
const TUILE: &str = "UIPickerEnteteTuile-v";
const CARTE: &str = "uipicker-entete-carte";
const MARQUE: &str = "uipicker-entete-grille-";

fn exact<const N: usize>(v: Vec<i64>, quoi: &str) -> Result<[i64; N]> {
    v.try_into().map_err(|_| manque(quoi))
}

fn est_carte(t: &Modele, r: i64) -> Result<()> {
    if t.classes(r).iter().any(|c| c == CARTE) { Ok(()) } else { Err(manque("carte")) }
}

/// contenu du mode Petit d'un aiguillage par affichage
fn petit(t: &Modele, r: i64, quoi: &str) -> Result<i64> {
    let k = t.enfants(r);
    if t.type_name(r).ends_with("BindableSwitchElement") && k.len() == 3 { Ok(k[2]) } else { Err(manque(quoi)) }
}

fn personne(t: &Modele, bloc: i64) -> Result<i64> {
    trouve(t, bloc, "PersonPicture", |r| t.template_alias(r) == "PersonPicture")
}

fn sens(t: &mut Modele, r: i64, colonne: bool) {
    let (a, b) = ("row-direction-normal", "column-direction-normal");
    garder_classes(t, r, |c| c != a && c != b);
    ajouter_classes(t, r, &[if colonne { b } else { a }]);
}

fn agrandir_maillot(o: &mut Ouvert, bloc: i64, avant: (f64, f64), haut: f64) -> Result<()> {
    let cadre = *o.t.enfants(bloc).first().ok_or_else(|| manque("maillot"))?;
    let f = haut / avant.1;
    fixe(o, cadre, Some(haut), Some(haut))?;
    let dessin = *o.t.enfants(cadre).first().ok_or_else(|| manque("maillot"))?;
    styler(o, dessin, css! { "left" => avant.0 * (f - 1.0) / 2.0, "top" => avant.1 * (f - 1.0) / 2.0 })?;
    echelle(o, dessin, f)
}

fn identite(o: &mut Ouvert, carte: i64) -> Result<()> {
    let [maillot, photo, lignes] = exact(o.t.enfants(carte), "photo / maillot / lignes")?;
    styler(o, carte, marges_int(INTERIEUR, INTERIEUR, COTES))?;
    let m = petit(&o.t, maillot, "maillot")?;
    agrandir_maillot(o, m, MAILLOT, PHOTO.1)?;
    let ph = petit(&o.t, photo, "photo")?;
    styler(o, ph, css! { "top" => 0 })?;
    let p = personne(&o.t, ph)?;
    fixe(o, p, Some(PHOTO.0), Some(PHOTO.1))?;
    // la 1re ligne en haut de la photo, la dernière (sélections | valeur) sur son bas
    let col = petit(&o.t, lignes, "lignes")?;
    styler(o, col, css! { "justify-content" => "space-between", "overflow" => "visible", "padding-left" => NOM_GAUCHE })?;
    let bas = *o.t.enfants(col).last().ok_or_else(|| manque("lignes"))?;
    fixe(o, bas, None, Some(24.0))?;
    styler(o, bas, css! { "align-items" => "flex-end", "overflow" => "visible" })?;
    let b = o.t.enfants(bas);
    let (Some(&g), Some(&d)) = (b.first(), b.last()) else { return Err(manque("lignes")) };
    styler(o, g, css! { "align-self" => "flex-end", "margin-bottom" => -3 })?;
    styler(o, d, css! { "align-self" => "flex-end" })?;
    for r in o.t.parcours(Some(d)) {
        if o.t.type_name(r).ends_with("SIButton") {
            styler(o, r, css! { "margin-bottom" => 0 })?;
        }
    }
    Ok(())
}

/// [logo][textes] de FM centrés ; ses marges partent (différentes pour les deux clubs d'un prêt)
fn logo_et_textes(o: &mut Ouvert, bloc: i64, logo: f64) -> Result<()> {
    for r in o.t.parcours(Some(bloc)) {
        garder_classes(&mut o.t, r, |c| !c.starts_with("margin-"));
        if o.t.template_alias(r) == "TeamIcon48px" {
            let m = (logo - 48.0) / 2.0;
            styler(o, r, css! { "margin-left" => m, "margin-right" => m + 10.0, "margin-top" => m, "margin-bottom" => m, "flex-shrink" => 0 })?;
            echelle(o, r, logo / 48.0)?;
        } else if o.t.classes(r).iter().any(|c| c == "global-text-secondary") {
            styler(o, r, css! { "margin-bottom" => 2 })?;
        }
    }
    styler(o, bloc, css! { "flex-direction" => "row", "justify-content" => "center", "align-items" => "center" })
}

/// club, ou club parent + club du prêt / trait / [niveau, potentiel] | [dispos, une par ligne]
fn club(o: &mut Ouvert, carte: i64) -> Result<()> {
    let [cale, contenu] = exact(o.t.enfants(carte), "carte du club")?;
    o.t.retirer(cale);
    styler(o, carte, css! { "flex-basis" => 0 })?;
    let [gauche, vide, niveaux] = exact(o.t.enfants(contenu), "contenu du club")?;
    let [haut, transfert, pret] = exact(o.t.enfants(gauche), "club / dispos")?;
    o.t.retirer(vide);
    sens(&mut o.t, contenu, true);
    styler(o, contenu, fus(css! { "flex-direction" => "column", "align-items" => "stretch", "justify-content" => "flex-start" }, marges_int(INTERIEUR, COTES, COTES)))?;
    styler(o, gauche, css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-height" => 0, "justify-content" => "center" })?;
    let trait_ = || crate::hierarchie::rgba(BORD);
    let bas = boite(
        o,
        contenu,
        css! { "flex-shrink" => 0, "align-self" => "stretch", "align-items" => "center", "padding-top" => 10, "border-top-width" => 1, "border-top-color" => trait_() },
        &["row-direction-normal"],
        "",
    )?;
    let moitie = css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "justify-content" => "center" };
    let g = boite(o, bas, fus(moitie.clone(), css! { "align-items" => "center" }), &["column-direction-normal"], "")?;
    o.t.deplacer(niveaux, g, None)?;
    styler(o, niveaux, css! { "margin-left" => 0, "flex-grow" => 0 })?;
    let d2 = boite(
        o,
        bas,
        fus(moitie, css! { "align-self" => "stretch", "padding-left" => COTES, "border-left-width" => 1, "border-left-color" => trait_() }),
        &["column-direction-normal"],
        "",
    )?;
    for d in [transfert, pret] {
        o.t.deplacer(d, d2, None)?;
        styler(o, d, css! { "flex-grow" => 0, "flex-shrink" => 0, "align-self" => "stretch", "margin-bottom" => 0 })?;
        let ligne = *o.t.enfants(d).first().ok_or_else(|| manque("dispo"))?;
        sens(&mut o.t, ligne, false);
        styler(o, ligne, css! { "flex-direction" => "row", "align-items" => "center", "justify-content" => "space-between", "height" => 24 })?;
        let titre = *o.t.enfants(ligne).first().ok_or_else(|| manque("titre de la dispo"))?;
        regle_vide(&mut o.t, titre);
        styler(o, titre, css! { "white-space" => "nowrap", "flex-shrink" => 0, "margin-right" => 8 })?;
    }
    // club seul, ou les deux clubs du prêt en moitiés égales (noms courts : ceux du Large)
    let sw = *o.t.enfants(haut).first().ok_or_else(|| manque("club"))?;
    let ici = petit(&o.t, sw, "club")?;
    let large = o.t.enfants(sw)[0];
    styler(o, ici, css! { "align-self" => "stretch" })?;
    let k = *o.t.enfants(ici).first().ok_or_else(|| manque("club"))?;
    styler(o, k, css! { "align-self" => "stretch", "justify-content" => "center" })?;
    let nomme = |o: &Ouvert, racine: i64, nom: &str| trouve(&o.t, racine, nom, |r| o.t.nom(r) == nom);
    let etat = nomme(o, ici, "IsAtTeam")?;
    let seul = nomme(o, ici, "SingleClub")?;
    let vieux = nomme(o, ici, "LoanTrialClub")?;
    let source = nomme(o, large, "LoanTrialClub")?;
    styler(o, etat, css! { "flex-grow" => 1 })?;
    logo_et_textes(o, seul, LOGO)?;
    let i = crate::hierarchie::index_de(&o.t, etat, vieux);
    let duo = o.t.cloner(source, etat, Some(i))?;
    o.t.retirer(vieux);
    styler(o, duo, css! { "flex-direction" => "row", "align-self" => "stretch", "align-items" => "center" })?;
    let deux: [i64; 2] = exact(o.t.enfants(duo), "les deux clubs du prêt")?;
    for c in deux {
        logo_et_textes(o, c, LOGO_PRET)?;
        styler(o, c, css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "overflow" => "hidden", "margin-bottom" => 0 })?;
    }
    Ok(())
}

/// [cale, carte absolue] de Progression / Efficacité ; largeur(écart) = celle du bloc, écart compris
fn carte_droite(o: &mut Ouvert, bloc: i64, largeur: impl Fn(f64) -> f64) -> Result<i64> {
    let [cale, carte] = exact(o.t.enfants(bloc), "carte de droite")?;
    let id = crate::styles::propriete("width").map(|p| p.0);
    let ecart = regle_de(o, cale)?
        .iter()
        .find(|p| Some(p.0) == id)
        .and_then(|p| p.2.first()?.1.get("value")?.as_f64())
        .ok_or_else(|| manque("écart de la carte de droite"))?;
    fixe(o, bloc, Some(largeur(ecart)), None)?;
    styler(o, carte, marges_int(INTERIEUR, COTES, COTES))?;
    Ok(carte)
}

/// colonne de gauche à largeur fixe : les libellés du tableau prennent le reste
fn efficacite(o: &mut Ouvert, carte: i64) -> Result<()> {
    let t = &o.t;
    let quoi = "colonnes d'efficacité";
    let mut r = trouve(t, carte, "tableau d'efficacité", |r| t.nom(r) == "table")?;
    let mut p = t.parent_de(r).ok_or_else(|| manque(quoi))?;
    while r != carte && !t.classes(p).iter().any(|c| c == "row-direction-normal") {
        r = p;
        p = t.parent_de(r).ok_or_else(|| manque(quoi))?;
    }
    let [gauche, droite] = exact(t.enfants(p), quoi)?;
    if droite != r {
        return Err(manque(quoi));
    }
    styler(o, gauche, css! { "width" => TACTIQUE, "flex-grow" => 0, "flex-shrink" => 0, "flex-basis" => TACTIQUE, "margin-right" => 8 })
}

fn morceaux(t: &Modele, tuile: i64) -> Result<[i64; 8]> {
    exact(t.enfants(tuile), "8 morceaux de l'en-tête")
}

fn marges_tuile() -> Css {
    css! {
        "padding-top" => 8, "padding-bottom" => 0, "padding-left" => 0, "padding-right" => 0, "margin-bottom" => MARGE_BAS,
        "margin-top" => MARGE_HAUT - 8.0,
    }
}

/// copie du mode Petit
fn cartes(o: &mut Ouvert, tuile: i64) -> Result<()> {
    styler(o, tuile, marges_tuile())?;
    let [cale, ident, _, carte_club, progression, eff, pc1, pc2] = morceaux(&o.t, tuile)?;
    let c = petit(&o.t, cale, "cale")?;
    let c = trouve(&o.t, c, "cale", |r| o.t.enfants(r).is_empty())?;
    fixe(o, c, None, Some(HAUT))?;
    o.t.retirer(pc1); // Pour / Contre de Large et de Moyen
    o.t.retirer(pc2);
    identite(o, ident)?;
    club(o, carte_club)?;
    let a = carte_droite(o, progression, |_| INFOS.0 - INFOS.1)?;
    let b = carte_droite(o, eff, |e| INFOS.1 + e / 2.0)?;
    efficacite(o, b)?;
    for c in [ident, carte_club, a, b] {
        est_carte(&o.t, c)?;
        styler(o, c, bordure())?;
    }
    Ok(())
}

/// Moyen / Grand : marges, hauteur et bordures du Petit ; ni les largeurs relatives ni le contenu
fn cadres(o: &mut Ouvert, tuile: i64, haut: f64) -> Result<()> {
    let k = morceaux(&o.t, tuile)?;
    let mut boites = vec![k[1], k[3]];
    for b in &k[4..] {
        boites.push(*o.t.enfants(*b).get(1).ok_or_else(|| manque("carte"))?);
    }
    retouche(o, tuile, MARQUE, fus(marges_tuile(), css! { "min-height" => haut + 9.0, "max-height" => haut + 9.0 }))?;
    for c in boites {
        est_carte(&o.t, c)?;
        retouche(o, c, MARQUE, bordure())?;
    }
    Ok(())
}

/// maillot et tête : même bas, celui du texte des sélections
fn identite_moyen(o: &mut Ouvert, carte: i64) -> Result<()> {
    let k = o.t.enfants(carte);
    let moyen = |i: usize| k.get(i).and_then(|r| o.t.enfants(*r).get(1).copied()).ok_or_else(|| manque("maillot / photo"));
    let (maillot, photo) = (moyen(0)?, moyen(1)?);
    agrandir_maillot(o, maillot, MOYEN_MAILLOT, MOYEN_HAUT)?;
    styler(o, maillot, css! { "top" => MOYEN_BAS - MOYEN_HAUT / 2.0 })?;
    let p = personne(&o.t, photo)?;
    fixe(o, p, Some(MOYEN_PHOTO.0), Some(MOYEN_PHOTO.1))?;
    styler(o, photo, css! { "top" => MOYEN_BAS - MOYEN_PHOTO.1 / 2.0 })
}

/// éléments d'origine : `retouche` seulement ; la ligne ajoutée porte notre nom
fn identite_grand(o: &mut Ouvert, carte: i64) -> Result<()> {
    let quoi = "4 lignes à gauche, 5 à droite (Grand)";
    let [_, kp, kl] = exact(o.t.enfants(carte), quoi)?;
    let un = |o: &Ouvert, r: i64| o.t.enfants(r).first().copied().ok_or_else(|| manque(quoi));
    let (photo, lignes) = (un(o, kp)?, un(o, kl)?);
    let (w, h) = GRAND_PHOTO;
    let haut = || css! { "height" => h, "min-height" => h, "max-height" => h };
    let cadre = un(o, photo)?;
    retouche(o, cadre, MARQUE, haut())?;
    let p = personne(&o.t, photo)?;
    retouche(o, p, MARQUE, fus(css! { "width" => w, "min-width" => w, "max-width" => w }, haut()))?;
    let colonnes = un(o, lignes)?;
    let [gauche, droite] = exact(o.t.enfants(colonnes), quoi)?;
    let g: [i64; 4] = exact(o.t.enfants(gauche), quoi)?;
    let d: [i64; 5] = exact(o.t.enfants(droite), quoi)?;
    let [_, selections] = exact(o.t.enfants(g[3]), quoi)?;
    let ligne = o.t.cloner_simple(d[4], gauche, None)?; // même hauteur que la valeur, en face
    nommer(&mut o.t, ligne, LIGNE);
    styler(o, ligne, css! { "justify-content" => "flex-start" })?;
    let s = o.t.cloner(selections, ligne, None)?;
    styler(o, s, css! { "margin-left" => 0, "margin-bottom" => 4 })?; // 4 = comme le bouton de la valeur
    retouche(o, selections, MARQUE, css! { "display" => AUCUN })?;
    retouche(o, g[3], MARQUE, css! { "margin-bottom" => 2 })?;
    for col in [gauche, droite] {
        retouche(o, col, MARQUE, css! { "justify-content" => "space-between" })?;
    }
    Ok(())
}

fn pastilles(o: &mut Ouvert, bloc: i64) -> Result<()> {
    let listes: Vec<i64> = o.t.parcours(Some(bloc)).into_iter().filter(|&r| o.t.type_name(r).ends_with("WrappedObjectList")).collect();
    if listes.is_empty() {
        return Err(manque("pastilles Pour / Contre"));
    }
    for r in listes {
        retouche(o, r, MARQUE, css! { "max-height" => 120 })?; // 4 rangées au lieu de 3
        echelle(o, r, GRAND_PASTILLES)?;
    }
    Ok(())
}

/// SIGradient : couleur du club, opacité `debut` (haut) -> `fin` (bas), à la place de la fonction opaque de FM
fn degrade_transparent(t: &mut Modele, g: i64, debut: f32, fin: f32) -> Result<()> {
    let sd = t.sd_mut(g).ok_or_else(|| manque("dégradé"))?;
    let f = sd.get_mut("BindGradientFunc").ok_or_else(|| manque("dégradé"))?;
    let chemin = arguments_de(f)?.into_iter().next().filter(|a| a.windows(COULEUR_CLUB.len()).any(|w| w == COULEUR_CLUB.as_bytes()));
    let mut args = vec![chemin.ok_or_else(|| manque(COULEUR_CLUB))?];
    for v in [debut, fin] {
        let mut a = write_varint(T_SINGLE.len() as u64);
        a.extend(T_SINGLE);
        a.extend(v.to_le_bytes());
        args.push(a);
    }
    crate::ecrans::poser(f, &["m_target", "m_guid"], Value::from(FN_DEGRADE));
    poser_arguments(f, &args);
    sd.set("GradientDirection", Value::Int(0));
    Ok(())
}

fn copie_degrade(o: &mut Ouvert, degrade: i64, nom: &str, css: Css) -> Result<i64> {
    let g = o.t.cloner_simple(degrade, degrade, Some(0))?;
    nommer(&mut o.t, g, nom);
    sans_clic(&mut o.t, g);
    fixer_classes(&mut o.t, g, &[]);
    styler(o, g, fus(css! { "position" => "absolute", "left" => 0, "top" => 0 }, css))?;
    Ok(g)
}

/// (dégradé de FM, son parent qui assombrit l'en-tête de 20 %)
fn entete_fm(t: &Modele) -> Result<(i64, i64)> {
    let racine = t.racine().ok_or_else(|| manque(MODELE))?;
    Ok((
        trouve(t, racine, "dégradé de l'en-tête", |r| t.nom(r) == "PlayerReportHeaderGradient")?,
        trouve(t, racine, "fond de l'en-tête", |r| t.classes(r).iter().any(|c| c == "entity-background-header"))?,
    ))
}

/// le fond du thème se voit partout ; la couleur du club fond dedans, sans arrêt net au-dessus des tuiles
fn fond(o: &mut Ouvert) -> Result<()> {
    let (degrade, voile) = entete_fm(&o.t)?;
    copie_degrade(o, degrade, ORIGINE, css! { "width" => 0, "height" => 0, "opacity" => 0 })?;
    let g = copie_degrade(o, degrade, FOND, css! { "right" => 0, "bottom" => 0 })?;
    degrade_transparent(&mut o.t, g, FOND_FORCE, 0.0)?;
    degrade_transparent(&mut o.t, degrade, 0.0, 0.0)?;
    styler(o, degrade, css! { "overflow" => "visible" })?; // .sigradient de FM rogne ce qui dépasse
    styler(o, voile, css! { "background-color" => crate::hierarchie::rgba([0.0; 4]) })
}

/// bannières à polygone / Progression seulement (cale de 191 px en Petit), pas la petite de 152 px
fn grande(o: &Ouvert, cale: i64) -> Result<bool> {
    let id = crate::styles::propriete("min-height").map(|p| p.0);
    for r in o.t.parcours(Some(cale)) {
        if regle_de(o, r)?.iter().any(|p| Some(p.0) == id && p.2.first().and_then(|v| v.1.get("value")?.as_f64()) == Some(191.0)) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn construire(o: &mut Ouvert, couleur: bool) -> Result<()> {
    let tuiles: Vec<i64> = o.t.parcours(None).into_iter().filter(|&r| o.t.nom(r).starts_with(TUILE)).collect();
    let mut faits = 0;
    for tuile in tuiles {
        let Some(contenu) = o.t.enfants(tuile).first().copied() else { continue };
        let Some(cale) = o.t.enfants(contenu).first().copied() else { continue };
        if !grande(o, cale)? {
            continue;
        }
        let sw = o.t.cloner_simple(cale, tuile, None)?; // aiguillage de FM sur l'affichage, vide
        nommer(&mut o.t, sw, NOM);
        fixer_classes(&mut o.t, sw, &["align-self-stretch"]);
        styler(o, sw, css! { "flex-grow" => 1, "flex-shrink" => 0 })?;
        let moyen = o.t.cloner(contenu, sw, None)?;
        let p = o.t.cloner(contenu, sw, None)?;
        cartes(o, p)?;
        o.t.deplacer(contenu, sw, Some(0))?;
        cadres(o, contenu, AUTRES[0])?;
        let k = morceaux(&o.t, contenu)?;
        identite_grand(o, k[1])?;
        pastilles(o, k[6])?;
        cadres(o, moyen, AUTRES[1])?;
        let k = morceaux(&o.t, moyen)?;
        identite_moyen(o, k[1])?;
        faits += 1;
    }
    if faits == 0 {
        return Err(manque("en-tête en tuiles du skin"));
    }
    if couleur { fond(o) } else { Ok(()) }
}

fn defaire(o: &mut Ouvert) -> Result<bool> {
    let mut n = rendre(&mut o.t, MARQUE);
    if let Some(copie) = premier(&o.t, None, |r| o.t.nom(r) == ORIGINE) {
        let (degrade, voile) = entete_fm(&o.t)?;
        for k in ["BindGradientFunc", "GradientDirection"] {
            if let Some(v) = o.t.sd(copie).and_then(|d| d.get(k)).cloned() {
                sd_set(&mut o.t, degrade, k, v);
            }
        }
        let id = |n| crate::styles::propriete(n).map_or(0, |p| p.0);
        sans_style(o, degrade, id("overflow"))?;
        sans_style(o, voile, id("background-color"))?;
    }
    for r in o.t.trouver(|t, r| t.nom(r).starts_with(PREFIXE)) {
        if o.t.reference(r).is_none() {
            continue;
        }
        let nom = o.t.nom(r);
        if nom.starts_with(FOND_P) || nom == LIGNE { o.t.retirer(r) } else { deballer(&mut o.t, r)? }
        n = true;
    }
    Ok(n)
}

pub(super) fn poser(c: &Contexte) -> Result<Partie> {
    let mut o = c.actuel(MODELE)?;
    // « bloc » : la couleur du club de FM, opaque et arrêtée net sous l'en-tête ; « non » : pas de couleur
    let couleur = !matches!((c.option)("entete_couleur_club").as_deref(), Some("bloc" | "non"));
    if a_nom(&o.t, NOM) && a_nom(&o.t, FOND) == couleur {
        return Ok((vec![], vec![]));
    }
    defaire(&mut o)?;
    construire(&mut o, couleur)?;
    Ok((vec!["en-tête calé sur les blocs, 3 affichages".into()], ecrire(o, None)?))
}

pub(super) fn retirer(c: &Contexte) -> Result<Partie> {
    let mut o = c.actuel(MODELE)?;
    if !defaire(&mut o)? {
        return Ok((vec![], vec![]));
    }
    Ok((vec!["en-tête d'avant remis".into()], ecrire(o, None)?))
}
