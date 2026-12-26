//! Fiche joueur en Petit, sous le polygone : la pizza des stats /90 du meilleur poste du joueur, à la place de Projets
//! (essai Python essai_fiche_pizza_poste v1, validé en jeu le 2026-12-25). Même dessin que la vue Pizza, en petit, noms courts ;
//! aucun bouton : les autres postes sont dans la vue Pizza. Projets est rangé dans une boîte cachée, rendu au retrait.

use super::*;

pub(super) const NOM: &str = "UIPickerPizzaPoste";
pub(super) const NOM_CACHE: &str = "UIPickerPizzaPosteCache";
const CLASSE: &str = "uipicker-pizza-poste-v1";
/// classes des bandes à nous : leur largeur dépend du diamètre
const PREFIXE: &str = "uipicker-pizzaposte-";
const ALIAS_PROJETS: &str = "PersonPersonalBlock_PersonShortTermPlan";
/// cadre du dessin (colonne de 400 px au plus, la moitié basse)
const LARGEUR: f64 = 376.0;
const HAUTEUR: f64 = 320.0;
const DIAMETRE: f64 = 184.0;

/// noms courts, ~85 px de chaque côté du disque : (stat, fr, en)
pub(in crate::moneyball) const NOMS: [(&str, &str, &str); 18] = [
    ("xg", "xG hors pén.", "Non-pen. xG"),
    ("xa", "xA", "xA"),
    ("tc", "Tirs cadrés", "On target"),
    ("tcp", "% cadrés", "% on target"),
    ("dri", "Dribbles", "Dribbles"),
    ("prog", "Passes prog.", "Prog. passes"),
    ("pas", "Passes", "Passes"),
    ("pasp", "% passes", "% passes"),
    ("cenp", "% centres", "% crosses"),
    ("rec", "Récup.", "Regains"),
    ("tac", "Tacles", "Tackles"),
    ("tacp", "% tacles", "% tackles"),
    ("int", "Interceptions", "Interceptions"),
    ("tet", "Têtes clés", "Key headers"),
    ("spr", "Sprints", "Sprints"),
    ("xgev", "xG évités", "xG prevented"),
    ("arr", "Arrêts", "Saves"),
    ("arrp", "% arrêts", "% saves"),
];

/// clé de la traduction : « Tirs cadrés » seul donnerait celle, plus longue, de « Tirs cadrés/90 »
pub(in crate::moneyball) fn cle_courte(cle: &str) -> String {
    format!("court {cle}")
}

pub(super) fn nom_court(cle: &str) -> String {
    let k = cle_courte(cle);
    let nom = traduit(&k);
    if nom != k {
        return nom;
    }
    NOMS.iter().find(|x| x.0 == cle).map_or(stat(cle).1, |x| x.1).to_string()
}

/// texte déjà traduit
pub(super) fn ecrire_texte(t: &mut Modele, r: i64, texte: &str) {
    sd_set(t, r, "text", Value::from(texte));
    sd_set(t, r, "DebugDisplay", Value::from(texte));
}

/// (zone, bloc Projets) du Petit : dernier enfant de la colonne du polygone ; None aussi quand Projets est déjà rangé
fn bloc_projets(t: &Modele) -> Option<(i64, i64)> {
    let col = premier(t, None, |t, r| t.nom(r) == COLONNE_POLYGONE)?;
    let petit = *t.enfants(col).last()?;
    let mut bloc = premier(t, Some(petit), |t, r| t.template_alias(r) == ALIAS_PROJETS)?;
    loop {
        let zone = t.parent_de(bloc)?;
        if t.parent_de(zone)? == petit {
            // titre, trait, projets
            return (t.enfants(bloc).len() == 3).then_some((zone, bloc));
        }
        bloc = zone;
    }
}

/// rien à refaire : pas de Projets visible, et notre pizza (s'il y en a une) à cette version et dans cette langue
pub(super) fn en_place(t: &Modele) -> bool {
    bloc_projets(t).is_none() && nommes(t, NOM).into_iter().all(|r| a_classe(t, r, &sx(CLASSE)))
}

/// titre + trait comme Projets, puis le dessin ; nombre de valeurs sans chemin remplacé
fn poste(c: &Ctx, t: &mut Modele, f: &mut Feuille, sw: i64, trait_fm: i64, libelle: &str, stats: &[(&str, f64)]) -> Result<usize> {
    let boite = plain(t, sw, None, &["align-self-stretch", "column-direction-normal"], "")?;
    let titre = texte_fixe(t, &c.src.nombre, boite, "Stats /90", &["body-sm-strong"])?;
    if libelle != "Tous" {
        ecrire_texte(t, titre, &format!("{} - {}", traduit("Stats /90"), traduit(libelle)));
    }
    t.cloner(trait_fm, boite, None)?;
    let centre = plain(t, boite, None, &["align-self-stretch", "align-items-center"], "")?;
    let pv = copie(t, &c.src.variables, centre, None, false, false)?;
    sd_set(t, pv, "ValueVariables_UxmlAttributeFlags", Value::Int(1));
    if t.sd(pv).and_then(|sd| sd.get("ReferenceVariables")).is_some() {
        sd_set(t, pv, "ReferenceVariables", Value::List(vec![]));
    }
    regle(f, t, pv, &[("width", fl(LARGEUR)), ("height", fl(HAUTEUR)), ("flex-shrink", fl(0.0))])?;
    let erreurs = pizza::dessiner(c, t, f, pv, stats, &pizza::Dessin::petit(DIAMETRE))?;
    for r in t.parcours(Some(pv)) {
        let cl = t.classes(r);
        if cl.iter().any(|x| x.starts_with(pizza::PREFIXE)) {
            t.set_classes(r, cl.iter().map(|x| x.replace(pizza::PREFIXE, PREFIXE)).collect());
        }
    }
    Ok(erreurs)
}

/// None : pas de bloc Projets en Petit ; sinon le nombre de valeurs sans chemin remplacé
pub(super) fn poser(fiche: &Ctx, t: &mut Modele, f: &mut Feuille) -> Result<Option<usize>> {
    let Some((zone, projets)) = bloc_projets(t) else { return Ok(None) };
    let trait_fm = t.enfants(projets)[1];
    let g = Geo { lg: LARGEUR, hg: HAUTEUR, ..geo(DIAMETRE, 0.0, 0.0, 150.0, 0.0) };
    let c = Ctx { g, sujet: fiche.sujet.clone(), src: fiche.src, moderne: true, nue: false };
    pizza::regles_bandes(f, DIAMETRE, PREFIXE, regle_classe_s90)?;
    let debut = f.nombre_regles()?;
    let racine = plain(t, zone, None, &["align-self-stretch", "column-direction-normal", &sx(CLASSE)], NOM)?;
    attacher(t, racine);
    let sw = copie(t, &c.src.aiguillage, racine, None, false, false)?;
    lier(t, sw, VAR_POSTE_S90, true);
    t.set_classes(sw, vec!["align-self-stretch".into()]);
    let mut erreurs = 0;
    for (libelle, stats) in POSTES.iter() {
        erreurs += poste(&c, t, f, sw, trait_fm, libelle, stats)?;
    }
    sans_souris(t, racine);
    let cache = plain(t, zone, index_de(t, zone, projets), &[], NOM_CACHE)?;
    poser_regle(f, t, cache, display_none())?;
    t.deplacer(projets, cache, None)?;
    pizza::une_fois(t, f, debut);
    Ok(Some(erreurs))
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn chaque_stat_des_postes_a_un_nom_court() {
        for (cle, _) in POSTES.iter().flat_map(|(_, stats)| stats.iter()) {
            assert!(NOMS.iter().any(|x| x.0 == *cle), "{cle}");
        }
    }
}
