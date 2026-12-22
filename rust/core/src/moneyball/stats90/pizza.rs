//! Pizza de la fiche joueur, dessin moderne (v2.39, option `pizza_style`) : chaque poste de la pizza classique est redessiné
//! sur place. Mêmes données, postes, boutons, légende et paliers rouge -> vert, teintes adoucies ; le genre colore le nom.
//! Piste de fond pâle, parts espacées, centre évidé, repères fins, liseré au bout de la part (il cache aussi le bord
//! crénelé du découpage). Le mode Moneyball garde sa pizza.

use super::*;

const CLASSE_PIZZA: &str = "uipicker-pizza-moderne-v2";
const DIAMETRE: f64 = 440.0;
/// centre évidé (part du rayon) : valeur 0 = au bord du creux
const CREUX: f64 = 0.14;
const ECART: f64 = 2.4;
const LISERE: f64 = 3.0;
const PALIERS: [[f64; 3]; 5] =
    [[0.80, 0.36, 0.34], [0.86, 0.54, 0.33], [0.87, 0.74, 0.40], [0.42, 0.70, 0.46], [0.23, 0.56, 0.42]];
const REPERES: [f64; 3] = [0.25, 0.50, 0.75];
/// du disque au coin de l'étiquette
const ECART_ETIQ: f64 = 12.0;
/// demi-hauteur d'une étiquette (Petit : FM grossit les textes x 1,17)
const DEMI_HAUT: f64 = 21.0;
/// Grand / Moyen : dessin réduit, textes grossis (valeur, nom)
const TAILLES_REDUIT: (f64, f64) = (19.0, 14.0);

/// fraction du rayon d'une valeur (0 à 1)
fn creuser(b: f64) -> f64 {
    CREUX + (1.0 - CREUX) * b
}

fn vue(t: &Modele) -> Option<i64> {
    premier(t, None, |t, r| t.nom(r) == NOM_PIZZA_S90)
}

pub(super) fn est_moderne(t: &Modele) -> bool {
    vue(t).is_some_and(|r| a_classe(t, r, CLASSE_PIZZA))
}

fn regles_classes(f: &mut Feuille) -> Result<()> {
    let rayon = DIAMETRE / 2.0;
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
        regle_classe_s90(
            f,
            &format!("uipicker-pizza-{quoi}"),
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

/// taille = creux + (DIAMETRE - creux) x valeur / maximum + plus (FM : min + pente x valeur)
fn regler_taille(t: &mut Modele, r: i64, maximum: f64, plus: f64) -> Result<()> {
    let mut args = args_de(t, r, "BindFunction")?;
    let singles: Vec<usize> = (0..args.len()).filter(|&i| args[i].0 == T_SINGLE).collect();
    if singles.len() < 2 {
        return Err(Error("échelle : arguments inattendus".into()));
    }
    let mini = DIAMETRE * CREUX + plus;
    args[singles[0]].1 = (mini as f32).to_le_bytes().to_vec();
    args[singles[1]].1 = ((mini + DIAMETRE * (1.0 - CREUX) / maximum) as f32).to_le_bytes().to_vec();
    poser_args(t, r, "BindFunction", &args);
    Ok(())
}

/// piste + part découpée à la valeur (une bande par palier), puis liseré dans son propre calque
#[allow(clippy::too_many_arguments)]
fn part(c: &Ctx, t: &mut Modele, f: &mut Feuille, pv: i64, k: usize, n: usize, chemin: &str, maximum: f64) -> Result<()> {
    let perdu = || Error("pizza : secteur inattendu".into());
    secteur(c, t, f, pv, k, n, chemin, maximum)?;
    let calque = t.enfants(pv).last().copied().ok_or_else(perdu)?;
    let clip = t.enfants(calque).first().copied().ok_or_else(perdu)?;
    let jauges = t.enfants(clip);
    let angle = k as f64 * 360.0 / n as f64 + ECART / 2.0;
    for (i, &j) in jauges.iter().enumerate() {
        t.set_classes(j, vec![format!("uipicker-pizza-part-{i}")]);
        let d = DIAMETRE * creuser(BORNES[i]);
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
    regler_taille(t, clip, maximum, 0.0)?;
    regler_taille(t, clip2, maximum, 2.0)?;
    // au-delà du maximum, le liseré reste au bord du disque
    regle(
        f,
        t,
        clip2,
        &[
            ("width", fl(0.0)),
            ("height", fl(0.0)),
            ("min-width", fl(0.0)),
            ("min-height", fl(0.0)),
            ("flex-shrink", fl(0.0)),
            ("max-width", fl(DIAMETRE)),
            ("max-height", fl(DIAMETRE)),
        ],
    )?;
    let css = [("position", mot("absolute")), ("left", fl(0.0)), ("top", fl(0.0)), ("width", pc(100.0)), ("height", pc(100.0))];
    regle_ex(f, t, lisere, &css, Some(angle), None)
}

/// valeur en gros, nom en petit ; le coin le plus proche est à ECART_ETIQ du disque, le texte part vers l'extérieur
#[allow(clippy::too_many_arguments)]
fn etiquette(c: &Ctx, t: &mut Modele, f: &mut Feuille, pv: i64, k: usize, n: usize, cle: &str, reduit: bool) -> Result<bool> {
    let a = ((k as f64 + 0.5) * 360.0 / n as f64).to_radians();
    let (sx, cy) = (a.sin(), -a.cos());
    let d = DIAMETRE / 2.0 + ECART_ETIQ;
    let x = c.g.lg / 2.0 + d * sx;
    let y = c.g.hg / 2.0 + d * cy + DEMI_HAUT * (1.6 * cy).clamp(-1.0, 1.0);
    let (cote, cale) = if sx.abs() < 0.05 {
        (0.0, "center")
    } else if sx > 0.0 {
        (1.0, "flex-start")
    } else {
        (-1.0, "flex-end")
    };
    let boite = plain(t, pv, None, &[], "")?;
    regle(
        f,
        t,
        boite,
        &[
            ("position", mot("absolute")),
            ("top", fl(y - DEMI_HAUT)),
            ("width", fl(c.g.ll)),
            ("left", fl(x - c.g.ll * (1.0 - cote) / 2.0)),
            ("height", fl(2.0 * DEMI_HAUT)),
            ("justify-content", mot("center")),
            ("align-items", mot(cale)),
        ],
    )?;
    let (v, ok) = valeur_stat(c, t, boite, cle)?;
    t.set_classes(v, vec!["heading-small-16px".into(), "global-text-primary".into()]);
    let nom = texte_fixe(t, &c.src.nombre, boite, stat(cle).1, &["body-xs-regular", "global-text-secondary"])?;
    let mut css = vec![("color", rgba(GENRES[genre(cle)].1, 1.0))];
    if reduit {
        css.push(("font-size", fl(TAILLES_REDUIT.1)));
        regle(f, t, v, &[("font-size", fl(TAILLES_REDUIT.0))])?;
    }
    regle(f, t, nom, &css)?;
    Ok(ok)
}

fn dessiner(c: &Ctx, t: &mut Modele, f: &mut Feuille, pv: i64, stats: &[(&str, f64)], reduit: bool) -> Result<usize> {
    let n = stats.len();
    for r in t.enfants(pv) {
        retirer(t, r);
    }
    let arc = (ECHELLE_ARC as f64 * (360.0 / n as f64 - ECART) / 360.0).round() as i64;
    sd_set(t, pv, "ValueVariables", Value::List(vec![var(VAR_ARC, &format!("Int|{arc}|"))]));
    for b in REPERES {
        let d = DIAMETRE * creuser(b);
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
        part(c, t, f, pv, k, n, stat(cle).0, *maximum)?;
    }
    let mut erreurs = 0;
    for (k, (cle, _)) in stats.iter().enumerate() {
        erreurs += usize::from(!etiquette(c, t, f, pv, k, n, cle, reduit)?);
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
    regles_classes(f)?;
    let debut = f.nombre_regles()?;
    let mut erreurs = 0;
    for (i, &pv) in postes.iter().enumerate() {
        let reduit = MODES_FICHE[i / POSTES.len()].0 < 1.0;
        erreurs += dessiner(c, t, f, pv, POSTES[i % POSTES.len()].1, reduit)?;
    }
    une_fois(t, f, debut);
    ajouter(t, pizza, &[CLASSE_PIZZA]);
    Ok(erreurs)
}

/// règles ajoutées depuis `debut` : une seule de chaque (mêmes styles pour les 3 affichages), sans celles que rien n'utilise
fn une_fois(t: &mut Modele, f: &mut Feuille, debut: usize) {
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
