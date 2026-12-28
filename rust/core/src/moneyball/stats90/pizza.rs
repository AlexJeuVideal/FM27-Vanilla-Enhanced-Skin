//! Pizza de la fiche joueur, dessin moderne (v2.39, option `pizza_style`) : chaque poste de la pizza classique est redessiné
//! sur place. Mêmes données, postes, boutons, légende et paliers rouge -> vert, teintes adoucies ; le genre colore le nom.
//! Piste de fond pâle, parts jointives séparées par des traits de la couleur de la tuile, centre évidé, repères fins, liseré au bout de la part (il cache aussi le bord
//! crénelé du découpage). Le mode Moneyball a le même dessin (v2.41) : diamètre, étiquettes et textes d'après le cadre de
//! chaque place ([`Dessin::pour`]).

use super::*;

const CLASSE_PIZZA: &str = "uipicker-pizza-moderne-v7";
/// classes des bandes (piste, parts, liseré)
pub(in crate::moneyball) const PREFIXE: &str = "uipicker-pizza-";
/// centre évidé (part du rayon) : valeur 0 = au bord du creux
const CREUX: f64 = 0.14;
/// FM ne lisse pas les côtés d'une part : séparations de la couleur de la tuile, (largeur, opacité) du plus large au plus net
const SEPARATIONS: [(f64, f64); 3] = [(4.0, 0.35), (3.0, 0.55), (2.0, 1.0)];
const LISERE: f64 = 3.0;
/// xG évités, seule stat qui passe sous zéro : valeur au bord du creux (0 pour les autres)
const MINI_XGEV: f64 = -0.7;
const PALIERS: [[f64; 3]; 5] =
    [[0.80, 0.36, 0.34], [0.86, 0.54, 0.33], [0.87, 0.74, 0.40], [0.42, 0.70, 0.46], [0.23, 0.56, 0.42]];
const REPERES: [f64; 3] = [0.25, 0.50, 0.75];
/// du disque au coin de l'étiquette
const ECART_ETIQ: f64 = 12.0;
/// demi-hauteur maximum d'une étiquette (Petit : FM grossit les textes x 1,17)
const DEMI_HAUT: f64 = 21.0;
/// fiche, Grand / Moyen : dessin réduit, textes grossis (valeur, nom)
const TAILLES_REDUIT: (f64, f64) = (19.0, 14.0);
/// grossissement des textes par FM : Grand, Moyen, Petit
const GONFLE: [f64; 3] = [1.0, 1.09, 1.17];

/// mise en page d'une pizza dans son cadre
#[derive(Clone, Copy)]
pub(in crate::moneyball) struct Dessin {
    diametre: f64,
    /// demi-hauteur d'une étiquette
    haut: f64,
    /// (valeur, nom) ; None : tailles des classes de FM
    textes: Option<(f64, f64)>,
    /// étiquettes réparties en hauteur de chaque côté (petites places : elles se toucheraient en haut et en bas)
    colonnes: bool,
    /// du disque au coin de l'étiquette
    ecart: f64,
    /// noms courts ([`poste::NOMS`])
    courts: bool,
}

/// diamètre et demi-hauteur maximum d'une étiquette (17 = noms encore lisibles dans les petites places)
fn mesures(g: &Geo) -> (f64, f64) {
    let haut = (g.hg / 15.0).floor().clamp(17.0, DEMI_HAUT);
    (g.hg - 2.0 * ECART_ETIQ - 4.0 * haut - 4.0, haut)
}

impl Dessin {
    /// `mode` : 0 Grand, 1 Moyen, 2 Petit ; étiquettes autour du disque si aucun texte n'en touche un autre (largeurs estimées)
    pub(in crate::moneyball) fn pour(g: &Geo, stats: &[(&str, f64)], echelle: f64, mode: usize) -> Self {
        let (diametre, haut) = mesures(g);
        let gonfle = GONFLE[mode];
        // comme un texte de FM à l'écran (16 et 12 px), sans dépasser la hauteur de l'étiquette
        let tailles = |h: f64| ((0.905 * h / gonfle).min(16.0 / echelle), (0.667 * h / gonfle).min(12.0 / echelle));
        let mut d = Dessin { diametre, haut, textes: Some(tailles(haut)), colonnes: false, ecart: ECART_ETIQ, courts: false };
        let n = stats.len();
        let petit = tailles(haut).1 * gonfle;
        let boites: Vec<[f64; 4]> = stats
            .iter()
            .enumerate()
            .map(|(k, (cle, _))| {
                let (x, y, cote) = d.point(g, k, n);
                let large = (0.56 * traduit(stat(cle).1).chars().count() as f64).max(4.5) * petit;
                [x - large * (1.0 - cote) / 2.0, x + large * (1.0 + cote) / 2.0, y - haut, y + haut]
            })
            .collect();
        d.colonnes = boites.iter().enumerate().any(|(i, a)| {
            boites[i + 1..].iter().any(|b| a[0] < b[1] && b[0] < a[1] && a[2] < b[3] - 1.0 && b[2] < a[3] - 1.0)
        });
        if d.colonnes {
            d.haut = haut.min(g.hg / n.div_ceil(2) as f64 / 2.0);
            d.textes = Some(tailles(d.haut));
        }
        d
    }

    /// petite place en affichage Petit, noms courts
    pub(super) fn petit(diametre: f64) -> Self {
        let haut = 19.0;
        let textes = Some((0.905 * haut / GONFLE[2], 0.667 * haut / GONFLE[2]));
        Dessin { diametre, haut, textes, colonnes: true, ecart: 10.0, courts: true }
    }

    /// (x, y, côté) de l'étiquette k : son coin le plus proche est à `ecart` du disque
    fn point(&self, g: &Geo, k: usize, n: usize) -> (f64, f64, f64) {
        let d = self.diametre / 2.0 + self.ecart;
        if self.colonnes {
            let droite = n.div_ceil(2); // à gauche, du bas vers le haut
            let (cote, i, m) = if k < droite { (1.0, k, droite) } else { (-1.0, n - 1 - k, n - droite) };
            let y = g.hg * (i as f64 + 0.5) / m as f64;
            let dy = ((y - g.hg / 2.0).abs() - self.haut).max(0.0);
            return (g.lg / 2.0 + cote * (d * d - dy * dy).max(0.0).sqrt().max(6.0), y, cote);
        }
        let a = ((k as f64 + 0.5) * 360.0 / n as f64).to_radians();
        let (sx, cy) = (a.sin(), -a.cos());
        let cote = if sx.abs() < 0.05 { 0.0 } else { sx.signum() };
        (g.lg / 2.0 + d * sx, g.hg / 2.0 + d * cy + self.haut * (1.6 * cy).clamp(-1.0, 1.0), cote)
    }
}

/// fraction du rayon d'une valeur (0 à 1)
pub(in crate::moneyball) fn creuser(b: f64) -> f64 {
    CREUX + (1.0 - CREUX) * b
}

fn vue(t: &Modele) -> Option<i64> {
    premier(t, None, |t, r| t.nom(r) == NOM_PIZZA_S90)
}

pub(super) fn est_moderne(t: &Modele) -> bool {
    vue(t).is_some_and(|r| a_classe(t, r, CLASSE_PIZZA))
}

/// `poser` : règle « .classe » avec le repère de l'écran qui la porte
pub(in crate::moneyball) fn regles_classes(
    f: &mut Feuille,
    g: &Geo,
    poser: fn(&mut Feuille, &str, Props) -> Result<()>,
) -> Result<()> {
    regles_bandes(f, mesures(g).0, PREFIXE, poser)
}

pub(in crate::moneyball) fn regles_bandes(
    f: &mut Feuille,
    diametre: f64,
    prefixe: &str,
    poser: fn(&mut Feuille, &str, Props) -> Result<()>,
) -> Result<()> {
    let rayon = diametre / 2.0;
    let mut bandes = vec![
        ("piste".to_string(), rayon * (1.0 - CREUX), [1.0, 1.0, 1.0], 0.05),
        ("lisere".to_string(), LISERE, [0.95, 0.96, 0.97], 0.9),
    ];
    let mut avant = 0.0;
    for (i, (borne, couleur)) in BORNES.iter().zip(PALIERS).enumerate() {
        bandes.push((format!("part-{i}"), rayon * (creuser(*borne) - creuser(avant)), couleur, 1.0));
        avant = *borne;
    }
    let rien = || vec![(4, rgba([0.0; 3], 0.0))];
    for (quoi, largeur, couleur, alpha) in bandes {
        poser(
            f,
            &format!("{prefixe}{quoi}"),
            vec![
                (-1, "--track-width".into(), vec![(2, fl(largeur))]),
                (-1, "--track-colour".into(), rien()),
                (-1, "--current-colour".into(), vec![(4, rgba(couleur, alpha))]),
                (-1, "--line-width".into(), vec![(2, fl(0.0))]),
                (-1, "--line-colour".into(), rien()),
            ],
        )?;
    }
    Ok(())
}

/// taille = creux + (diamètre - creux) x (valeur - minimum) / (maximum - minimum) + plus (FM : min + pente x valeur)
fn regler_taille(t: &mut Modele, r: i64, diametre: f64, (minimum, maximum): (f64, f64), plus: f64) -> Result<()> {
    let mut args = args_de(t, r, "BindFunction")?;
    let singles: Vec<usize> = (0..args.len()).filter(|&i| args[i].0 == T_SINGLE).collect();
    if singles.len() < 2 {
        return Err(Error("échelle : arguments inattendus".into()));
    }
    let pente = diametre * (1.0 - CREUX) / (maximum - minimum);
    let zero = diametre * CREUX + plus - pente * minimum;
    args[singles[0]].1 = (zero as f32).to_le_bytes().to_vec();
    args[singles[1]].1 = ((zero + pente) as f32).to_le_bytes().to_vec();
    poser_args(t, r, "BindFunction", &args);
    Ok(())
}

/// piste + part découpée à la valeur (une bande par palier), puis liseré dans son propre calque
#[allow(clippy::too_many_arguments)]
fn part(c: &Ctx, t: &mut Modele, f: &mut Feuille, pv: i64, diametre: f64, k: usize, n: usize, chemin: &str, maximum: f64) -> Result<()> {
    let perdu = || Error("pizza : secteur inattendu".into());
    secteur(c, t, f, pv, k, n, chemin, maximum)?;
    let calque = t.enfants(pv).last().copied().ok_or_else(perdu)?;
    let clip = t.enfants(calque).first().copied().ok_or_else(perdu)?;
    let jauges = t.enfants(clip);
    let angle = k as f64 * 360.0 / n as f64;
    for (i, &j) in jauges.iter().enumerate() {
        t.set_classes(j, vec![format!("uipicker-pizza-part-{i}")]);
        let d = diametre * creuser(BORNES[i]);
        let css = [
            ("position", mot("absolute")),
            ("left", pc(50.0)),
            ("top", pc(50.0)),
            ("margin-left", fl(-d / 2.0)),
            ("margin-top", fl(-d / 2.0)),
            ("width", fl(d)),
            ("height", fl(d)),
        ];
        regle_ex(f, t, j, &css, Some(angle), None)?;
    }
    let bout = t.cloner(calque, pv, None)?;
    // la plus grande bande (100 %) sert de piste, et de liseré
    let piste = t.cloner(*jauges.last().ok_or_else(perdu)?, calque, Some(0))?;
    t.set_classes(piste, vec!["uipicker-pizza-piste".into()]);
    let clip2 = t.enfants(bout).first().copied().ok_or_else(perdu)?;
    let mut autres = t.enfants(clip2);
    let lisere = autres.pop().ok_or_else(perdu)?;
    for r in autres {
        retirer(t, r);
    }
    t.set_classes(lisere, vec!["uipicker-pizza-lisere".into()]);
    let sous_zero = chemin == stat("xgev").0;
    let bornes = (if sous_zero { MINI_XGEV } else { 0.0 }, maximum);
    regler_taille(t, clip, diametre, bornes, 0.0)?;
    regler_taille(t, clip2, diametre, bornes, 2.0)?;
    // au-delà du maximum, le liseré reste au bord du disque ; xG évités sous le minimum : taille négative, sans découpe FM dessine
    // le liseré à côté du disque
    let mut css = vec![
        ("width", fl(0.0)),
        ("height", fl(0.0)),
        ("min-width", fl(0.0)),
        ("min-height", fl(0.0)),
        ("flex-shrink", fl(0.0)),
        ("max-width", fl(diametre)),
        ("max-height", fl(diametre)),
    ];
    if sous_zero {
        css.push(("overflow", mot("hidden")));
    }
    regle(f, t, clip2, &css)?;
    let css = [("position", mot("absolute")), ("left", fl(0.0)), ("top", fl(0.0)), ("width", pc(100.0)), ("height", pc(100.0))];
    regle_ex(f, t, lisere, &css, Some(angle), None)
}

/// côtés des n parts, du centre au bord ; `depart` : premier côté, en parts (0 = en haut)
pub(in crate::moneyball) fn separations(t: &mut Modele, f: &mut Feuille, pv: i64, diametre: f64, n: usize, depart: f64) -> Result<()> {
    let d = diametre + 4.0;
    for i in 0..n {
        let rayon = plain(t, pv, None, &[], "")?;
        let css = [
            ("position", mot("absolute")),
            ("left", pc(50.0)),
            ("top", pc(50.0)),
            ("margin-left", fl(-d / 2.0)),
            ("margin-top", fl(-d / 2.0)),
            ("width", fl(d)),
            ("height", fl(d)),
        ];
        regle_ex(f, t, rayon, &css, Some((i as f64 + depart) * 360.0 / n as f64), None)?;
        crate::hierarchie::sans_clic(t, rayon);
        for (l, opacite) in SEPARATIONS {
            let trait_ = plain(t, rayon, None, &[crate::ecrans::CLASSE_FOND], "")?;
            let css = [
                ("position", mot("absolute")),
                ("left", fl((d - l) / 2.0)),
                ("top", fl(0.0)),
                ("width", fl(l)),
                ("height", fl(d / 2.0)),
                ("opacity", fl(opacite)),
            ];
            regle(f, t, trait_, &css)?;
            crate::hierarchie::sans_clic(t, trait_);
        }
    }
    Ok(())
}

/// valeur en gros, nom en petit ; le coin le plus proche est à `ecart` du disque, le texte part vers l'extérieur
#[allow(clippy::too_many_arguments)]
fn etiquette(c: &Ctx, t: &mut Modele, f: &mut Feuille, pv: i64, k: usize, n: usize, cle: &str, dessin: &Dessin) -> Result<bool> {
    let (x, y, cote) = dessin.point(&c.g, k, n);
    let cale = if cote == 0.0 {
        "center"
    } else if cote > 0.0 {
        "flex-start"
    } else {
        "flex-end"
    };
    let boite = plain(t, pv, None, &[], "")?;
    regle(
        f,
        t,
        boite,
        &[
            ("position", mot("absolute")),
            ("top", fl(y - dessin.haut)),
            ("width", fl(c.g.ll)),
            ("left", fl(x - c.g.ll * (1.0 - cote) / 2.0)),
            ("height", fl(2.0 * dessin.haut)),
            ("justify-content", mot("center")),
            ("align-items", mot(cale)),
        ],
    )?;
    let (v, ok) = valeur_stat(c, t, boite, cle)?;
    t.set_classes(v, vec!["heading-small-16px".into(), "global-text-primary".into()]);
    let nom = texte_fixe(t, &c.src.nombre, boite, stat(cle).1, &["body-xs-regular", "global-text-secondary"])?;
    if dessin.courts {
        poste::ecrire_texte(t, nom, &poste::nom_court(cle));
    }
    let mut css = vec![("color", rgba(GENRES[genre(cle)].1, 1.0))];
    if let Some((gros, petit)) = dessin.textes {
        css.push(("font-size", fl(petit)));
        regle(f, t, v, &[("font-size", fl(gros))])?;
    }
    regle(f, t, nom, &css)?;
    Ok(ok)
}

/// un poste, dans l'élément qui porte la variable de l'arc ; nombre de valeurs sans chemin remplacé
pub(in crate::moneyball) fn dessiner(
    c: &Ctx,
    t: &mut Modele,
    f: &mut Feuille,
    pv: i64,
    stats: &[(&str, f64)],
    dessin: &Dessin,
) -> Result<usize> {
    let n = stats.len();
    for r in t.enfants(pv) {
        retirer(t, r);
    }
    let arc = (ECHELLE_ARC as f64 * 1.0 / n as f64).round() as i64;
    sd_set(t, pv, "ValueVariables", Value::List(vec![var(VAR_ARC, &format!("Int|{arc}|"))]));
    for b in REPERES {
        let d = dessin.diametre * creuser(b);
        let cercle = plain(t, pv, None, &[], "")?;
        let css = vec![
            ("position", mot("absolute")),
            ("left", fl((c.g.lg - d) / 2.0)),
            ("top", fl((c.g.hg - d) / 2.0)),
            ("width", fl(d)),
            ("height", fl(d)),
        ];
        regle(f, t, cercle, &plus(plus(css, bordure(1.0, rgba([1.0; 3], 0.10))), rond(9999.0)))?;
    }
    for (k, (cle, maximum)) in stats.iter().enumerate() {
        part(c, t, f, pv, dessin.diametre, k, n, stat(cle).0, *maximum)?;
    }
    separations(t, f, pv, dessin.diametre, n, 0.0)?;
    // rond du milieu, 2 px de plus que le liseré d'une part à zéro : sinon un cercle blanc en pointillés (vu en jeu)
    let d = dessin.diametre * creuser(0.0) + 4.0;
    let rond_ = plain(t, pv, None, &[crate::ecrans::CLASSE_FOND], "")?;
    let css = vec![
        ("position", mot("absolute")),
        ("left", fl((c.g.lg - d) / 2.0)),
        ("top", fl((c.g.hg - d) / 2.0)),
        ("width", fl(d)),
        ("height", fl(d)),
    ];
    regle(f, t, rond_, &plus(css, rond(9999.0)))?;
    let mut erreurs = 0;
    for (k, (cle, _)) in stats.iter().enumerate() {
        erreurs += usize::from(!etiquette(c, t, f, pv, k, n, cle, dessin)?);
    }
    sans_souris(t, pv);
    Ok(erreurs)
}

/// redessine les postes de la pizza classique (un élément par poste et par affichage : celui qui porte la variable de l'arc) ;
/// nombre de valeurs sans chemin remplacé
pub(super) fn moderniser(c: &Ctx, t: &mut Modele, f: &mut Feuille) -> Result<usize> {
    let pizza = vue(t).ok_or_else(|| Error("pizza introuvable".into()))?;
    let postes: Vec<i64> = t
        .parcours(Some(pizza))
        .into_iter()
        .filter(|&r| {
            let vars = t.sd(r).and_then(|sd| sd.get("ValueVariables")).and_then(Value::as_list).unwrap_or(&[]);
            vars.iter().any(|v| v.get("m_name").and_then(Value::as_str) == Some(VAR_ARC))
        })
        .collect();
    if postes.len() != POSTES.len() * MODES_FICHE.len() {
        return Err(Error(format!("pizza : {} postes, structure inconnue", postes.len())));
    }
    regles_classes(f, &c.g, regle_classe_s90)?;
    let (diametre, haut) = mesures(&c.g);
    let debut = f.nombre_regles()?;
    let mut erreurs = 0;
    for (i, &pv) in postes.iter().enumerate() {
        let reduit = MODES_FICHE[i / POSTES.len()].0 < 1.0;
        let dessin = Dessin { diametre, haut, textes: reduit.then_some(TAILLES_REDUIT), colonnes: false, ecart: ECART_ETIQ, courts: false };
        erreurs += dessiner(c, t, f, pv, POSTES[i % POSTES.len()].1, &dessin)?;
    }
    une_fois(t, f, debut);
    ajouter(t, pizza, &[CLASSE_PIZZA]);
    Ok(erreurs)
}

/// règles ajoutées depuis `debut` : une seule de chaque (mêmes styles pour les 3 affichages), sans celles que rien n'utilise
pub(in crate::moneyball) fn une_fois(t: &mut Modele, f: &mut Feuille, debut: usize) {
    let Some(regles) = f.valeur.get_mut("m_Rules").and_then(Value::as_list_mut) else { return };
    let neuves = regles.split_off(debut);
    let mut places = std::collections::HashMap::new();
    for r in t.parcours(None) {
        let Some(k) = usize::try_from(regle_de(t, r)).ok().and_then(|i| i.checked_sub(debut)) else { continue };
        let Some(regle) = neuves.get(k) else { continue };
        let place = *places.entry(format!("{:?}", regle.get("m_Properties"))).or_insert_with(|| {
            regles.push(regle.clone());
            regles.len() - 1
        });
        if let Some(e) = t.elem_mut(r) {
            e.set("m_RuleIndex", Value::Int(place as i64));
        }
    }
}
