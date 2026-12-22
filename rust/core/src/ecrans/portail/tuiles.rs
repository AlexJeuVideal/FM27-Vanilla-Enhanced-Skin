//! Portail : les tuiles de droite se fondent dans une seule colonne (flèche, choix et clic de FM gardés), et leur ordre de
//! base. Rien que des règles « .notre-classe .classe-de-FM » dans la feuille de PortalScreen : aucun modèle de tuile
//! touché. Les tuiles de FM : layout-tile-base-container > bouton (fond, survol) > surfaces-card-tile-border (calque vide
//! absolu : cadre, arrondi) + titre + states-templates-tile-content.
//! Le fond passe sur le calque vide, agrandi de la moitié de l'écart de la grille en haut et en bas : les fonds se touchent.
//! theme_fond (fond_portail) réécrit le même modèle : dans les deux ordres, chacun garde l'autre (notre élément porte une
//! règle ajoutée, donc theme_fond ne remet pas la feuille d'origine) ; ici on part donc toujours du modèle ACTUEL.
//! Qui a déjà rangé son Portail garde son ordre (CustomGridCompositions passe avant).

use super::*;

const VERSION: i64 = 4;
const MODELE: &str = "PortalScreen";
const CLASSE: &str = "uipicker-portail-tuiles-v";
/// propriété sans effet : nos règles
const REPERE: &str = "--uipicker-portail-tuiles";
/// GridLayoutSettings de FM : m_spacing
const ECART: f64 = 16.0;

/// ordre de base, de haut en bas : (nom de FM, sa description)
const TUILES: [(&str, &str); 8] = [
    ("TransferBudget", "RecruitmentTransferBudgetTileDescription"),
    ("WageBudget", "RecruitmentWageBudgetTileDescription"),
    ("Training", "SquadTrainingTileDescription"),
    ("DataHub", "DataHubTileDescription"),
    ("MedicalCentre", "SquadMedicalCentreTileDescription"),
    ("PlayerSearch", "RecruitmentPlayerSearchTileDescription"),
    ("MyProfile", "MyProfileTileDescription"),
    ("MyContract", "MyContractTileDescription"),
];
/// tuiles hors réserve : la hauteur garantie
const COMPOSITIONS: [(&str, usize); 3] = [("Portal-Large", 5), ("Portal-Medium", 4), ("Portal-Small", 4)];
const GARDEES: [&str; 2] = ["Messages", "PortalAdaptiveContent"];

const GAUCHE: i64 = 131089;
const DROITE: i64 = 131103;
const HAUT: i64 = 131104;
const BAS: i64 = 131080;
const HAUTEUR: i64 = 131087;
const EPAISSEUR: i64 = 262148;
const TRAIT_BAS: i64 = 131076;
const COULEUR_TRAIT: i64 = 262146;
const ARRONDI: i64 = 262147;
const DEBORD: i64 = 458768;

const TUILE: &str = ".layout-tile-base-container";
const BOUTON: &str = ".layout-tile-interaction-button-background";
const BOUTON_SURVOL: &str = ".layout-tile-interaction-button-background:hover";
const BOUTON_CLIC: &str = ".layout-tile-interaction-button-background:active:enabled";
const CADRE: &str = ".surfaces-card-tile-border";
const CONTENU: &str = ".states-templates-tile-content";
const CENTRE: &str = ".layout-block-base-container";

fn regles() -> Vec<(Vec<&'static str>, Vec<Prop>)> {
    let auto = || vec![(1, Value::Int(2))];
    let debord = |v: &str| vec![(DEBORD, vec![(7, Value::from(v))])];
    let fond = |v: Vec<(i64, Value)>| vec![(FOND_ID, v)];
    let fond_fm = || var("--layout-ui-tiles-interaction-surface-light-default");
    let survol = || var("--layout-ui-tiles-interaction-surface-light-hover");
    let rien = || var("--colours-alpha-transparent-0");
    let opaque = || vec![(2, Value::Float(1.0))]; // l'opacité de la variable seule, réglée par l'app
    vec![
        (vec![".messages-tile-background"], fond(fond_fm())),
        (vec![TUILE], debord("visible")),
        (vec![TUILE, CONTENU], debord("hidden")), // le contenu reste coupé au bord de sa tuile
        (vec![TUILE, BOUTON], fond(rien())),
        (vec![TUILE, BOUTON_SURVOL], fond(rien())),
        (vec![TUILE, BOUTON_CLIC], fond(rien())),
        (
            vec![TUILE, CADRE],
            vec![
                (HAUT, vec![px(-ECART / 2.0)]),
                (BAS, vec![px(-ECART / 2.0)]),
                (HAUTEUR, auto()),
                (GAUCHE, vec![px(0.0)]),
                (DROITE, vec![px(0.0)]),
                (ARRONDI, vec![px(0.0)]),
                (EPAISSEUR, vec![px(0.0)]),
                (TRAIT_BAS, vec![px(1.0)]),
                (COULEUR_TRAIT, var("--colours-alpha-light-12")),
                (FOND_ID, fond_fm()),
                (OPACITE, opaque()),
            ],
        ),
        (vec![TUILE, BOUTON_SURVOL, CADRE], fond(survol())),
        // tuile de match : son image est derrière le cadre
        (vec![TUILE, "#background-gradient", CADRE], fond(rien())),
        // bloc central : comme FM
        (vec![CENTRE, TUILE], debord("hidden")),
        (vec![CENTRE, TUILE, CONTENU], debord("visible")),
        (vec![CENTRE, TUILE, BOUTON], fond(fond_fm())),
        (vec![CENTRE, TUILE, BOUTON_SURVOL], fond(survol())),
        (vec![CENTRE, TUILE, BOUTON_CLIC], fond(survol())),
        (
            vec![CENTRE, TUILE, CADRE],
            vec![
                (HAUT, auto()),
                (BAS, auto()),
                (HAUTEUR, vec![(3, pct(100.0))]),
                (GAUCHE, auto()),
                (DROITE, auto()),
                (ARRONDI, var("--layout-modules-block-radius")),
                (EPAISSEUR, var("--global-border-width-tile-card")),
                (COULEUR_TRAIT, var("--colours-alpha-light-20")),
                (FOND_ID, rien()),
                (OPACITE, opaque()),
            ],
        ),
        (vec![CENTRE, TUILE, BOUTON_SURVOL, CADRE], fond(rien())),
    ]
}

fn regle_de_rang(t: &Modele, r: i64) -> i64 {
    t.elem(r).and_then(|e| e.get("m_RuleIndex")).and_then(Value::as_i64).unwrap_or(-1)
}

/// la grille des tuiles, si elle est seule
fn grille(t: &Modele) -> Result<i64> {
    let g = t.trouver(|t, r| t.elem(r).is_some_and(|e| txt(e, "m_FullTypeName").ends_with("MultiGridLayoutElement")));
    if let &[g] = g.as_slice() { Ok(g) } else { Err(absent(format!("{MODELE} : grille des tuiles"))) }
}

/// retire nos classes, règles et le lien vers la feuille ; vrai s'il y avait quelque chose
fn nettoyer(c: &Contexte, o: &mut Ouvert) -> Result<bool> {
    let a_nous = |r: &Value| {
        r.get("m_Properties").and_then(Value::as_list).unwrap_or(&[]).iter().any(|p| txt(p, "m_CustomName") == REPERE)
    };
    let pid = o.f.path_id;
    let mut fait = false;
    for r in o.t.parcours(None) {
        if !o.t.classes(r).iter().any(|c| c.starts_with(CLASSE)) {
            continue;
        }
        garder_classes(&mut o.t, r, |c| !c.starts_with(CLASSE));
        regle_vide(&mut o.t, r); // FM n'en met pas sur la grille (vérifié à la pose)
        if let Some(l) = o.t.elem_mut(r).and_then(|e| e.get_mut("m_Stylesheets")).and_then(Value::as_list_mut) {
            l.retain(|s| s.get("m_PathID").and_then(Value::as_i64) != Some(pid));
        }
        fait = true;
    }
    if !fait {
        return Ok(false);
    }
    let utile = o.t.parcours(None).into_iter().map(|r| regle_de_rang(&o.t, r)).max().unwrap_or(-1);
    // plus aucune règle ajoutée utilisée : la feuille de FM, telle quelle
    let orig = c.l.ouvrir(MODELE, true)?.ok_or_else(|| absent(MODELE))?;
    if utile < orig.f.nombre_regles()? as i64 {
        o.f.valeur = orig.f.valeur.clone();
    } else if let Some(l) = o.f.valeur.get_mut("m_Rules").and_then(Value::as_list_mut) {
        for r in l.iter_mut().filter(|r| a_nous(r)) {
            r.set("m_ComplexSelectors", Value::List(vec![]));
        }
        while l.len() as i64 - 1 > utile && l.last().is_some_and(a_nous) {
            l.pop(); // numéros des autres règles inchangés
        }
    }
    o.f.modifiee = true;
    Ok(true)
}

/// (posé maintenant ?, écritures)
pub(super) fn fondre(c: &Contexte) -> Result<(bool, Vec<Ecrit>)> {
    let classe = format!("{CLASSE}{VERSION}");
    let mut o = c.actuel(MODELE)?;
    let g = grille(&o.t)?;
    if o.t.classes(g).contains(&classe) {
        return Ok((false, vec![]));
    }
    nettoyer(c, &mut o)?;
    let feuilles = o.t.elem(g).and_then(|e| e.get("m_Stylesheets")).and_then(Value::as_list).is_some_and(|l| !l.is_empty());
    if regle_de_rang(&o.t, g) >= 0 || feuilles {
        return Err(Error("la grille du Portail a déjà un style (le jeu a changé ?), rien enregistré".into()));
    }
    let nous = format!(".{classe}");
    let repere = VERSION as f64;
    for (cibles, props) in regles() {
        let etapes: Vec<(&str, bool)> = std::iter::once(nous.as_str()).chain(cibles).map(|s| (s, false)).collect();
        regle(&mut o, &etapes, props, Some((REPERE, repere)), 1)?;
    }
    ajouter_classes(&mut o.t, g, &[&classe]);
    brancher_feuille(&mut o, g);
    let i = o.f.ajouter_regle(&[(-1, REPERE.to_string(), vec![(2, Value::Float(repere))])])?; // sans effet : retient theme_fond
    if let Some(e) = o.t.elem_mut(g) {
        e.set("m_RuleIndex", Value::Int(i as i64));
    }
    Ok((true, ecrire(o, None)?))
}

pub(super) fn defondre(c: &Contexte) -> Result<Vec<Ecrit>> {
    let mut o = c.actuel(MODELE)?;
    if nettoyer(c, &mut o)? { ecrire(o, None) } else { Ok(vec![]) }
}

/// compositions du Portail : nos tuiles d'abord, les autres en réserve (affichées si l'écran est assez haut)
pub(super) fn ordre(a: &mut Atelier, orig: &Atelier, retirer: bool) -> Result<bool> {
    let mut fait = false;
    for (nom, places) in COMPOSITIONS {
        let p = a.par_nom(nom).ok_or_else(|| absent(nom))?;
        let mut tt = orig.lire(orig.par_nom(nom).ok_or_else(|| absent(nom))?)?;
        if !retirer {
            let blocs = tt.get("m_gridComponents").and_then(Value::as_list).unwrap_or(&[]).to_vec();
            let element = |n: &str| blocs.iter().find(|c| txt(c, "m_elementID") == n).cloned();
            let modele = element("DataHub").filter(|_| GARDEES.iter().all(|n| element(n).is_some()));
            let modele = modele.ok_or_else(|| absent(format!("{nom} : tuiles de FM")))?;
            let tuile = |(element, description): (&str, &str), rang: usize, reserve: bool| -> Result<Value> {
                let d = a.par_nom(description).ok_or_else(|| absent(description))?;
                let mut c = modele.clone();
                c.set("m_elementID", Value::from(element));
                c.set("m_gridElementConfigs", Value::List(vec![])); // vide : FM prend la version 4 x 2
                c.set("m_configDescriptions", Value::List(vec![mapv(vec![("m_FileID", Value::Int(0)), ("m_PathID", Value::Int(d))])]));
                poser(&mut c, &["m_location", "y"], Value::Int(2 * rang as i64));
                if reserve {
                    c.set("m_isOptional", Value::Int(1));
                    c.set("m_features", Value::Int(0));
                }
                Ok(c)
            };
            let mut neufs: Vec<Value> = blocs.iter().filter(|c| GARDEES.contains(&txt(c, "m_elementID").as_str())).cloned().collect();
            for (k, t) in TUILES[..places].iter().enumerate() {
                neufs.push(tuile(*t, k, false)?);
            }
            let reserve: Vec<Value> = TUILES[places..].iter().enumerate().map(|(k, t)| tuile(*t, k, true)).collect::<Result<_>>()?;
            tt.set("m_gridComponents", Value::List(neufs));
            // seulement là où FM a une réserve
            if va(&tt, &["m_optionalSlices", "m_bottom"]).and_then(Value::as_list).is_some_and(|l| !l.is_empty()) {
                poser(&mut tt, &["m_optionalSlices", "m_bottom"], Value::List(reserve));
            }
        }
        fait |= poser_si(a, p, tt)?;
    }
    Ok(fait)
}
