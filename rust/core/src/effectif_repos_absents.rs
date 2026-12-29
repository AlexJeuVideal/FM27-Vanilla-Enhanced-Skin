//! Bouton repos (`effectif_repos`) présent même si un joueur est en sélection ou en route ; port de essai_repos_absents v5,
//! validé en jeu le 2026-12-29.
//!
//! FM grise l'action d'une liste dès qu'UN joueur ne peut pas la recevoir ; `team.PlayersAvailableForTraining` écarte les
//! blessés mais garde les internationaux. Dans la boîte du bouton (il se cache seul quand la liste est refusée) :
//! - sonde sur la liste entière : la même action de FM, gabarit SONDE qui n'affiche rien et écrit REFUS et FAIT ;
//! - REFUS vrai seulement (aiguillage : sinon rien n'est construit) : une sonde par joueur ; refusé -> 0, accepté -> liste
//!   d'un joueur ; CombinedLists de FM réunit le tout (il saute les nombres) ; même bouton sur cette liste.
//! - les sondes restées ouvertes font ramer FM : chaque place part « Unset », une fonction de FM attend toutes ses entrées
//!   -> la liste n'existe qu'une fois tous les joueurs répondus ; TERMINE ferme alors les sondes. Un joueur sans réponse =
//!   pas de bouton, jamais une liste incomplète.
//! - un BindingSetter ne relit pas ce qu'il écrit -> réglages emboîtés ; StructList de FM = 10 places -> groupes de 10.

use std::collections::HashSet;

use crate::club_amical::guid_pid;
use crate::ecrans::absent;
use crate::ecrans::rang::{appelees, classe_de, rattacher, refs};
use crate::effectif_repos::{copie, parametre, premier, retirer_par_pred, sans_style, set_path, vider, Morceaux, LISTE};
use crate::modele::Modele;
use crate::notes::Atelier;
use crate::pouces::{chemin_arg, nommer, poser_arguments, reference, regle_aucune, sd_set};
use crate::staff::{variable, vide_fonction};
use crate::typetree::{Error, Result};
use crate::uiargs::write_varint;
use crate::value::Value;

pub const PREFIXE: &str = "UIPickerReposAbsents";
const NOM: &str = "UIPickerReposAbsents-v5";
pub const SONDE: &str = "CompetitionsLeagueTableStagesRow_Default_WithoutArrow";
const GUID_SONDE: &str = "8e0b406092f0df64396e6ead1babd6cf";
pub const NOM_SONDE: &str = "UIPickerReposAbsents-sonde-v4";
const TYPE_PERSONNE: i64 = 1145176065;
const REFUS: &str = "uipickerreposrefus";
/// FM a répondu pour cette liste
const FAIT: &str = "uipickerreposfait";
/// place sans joueur
const ABSENT: &str = "uipickerreposabsent";
/// toutes les réponses sont là
const TERMINE: &str = "uipickerrepostermine";
const JOUEUR: &str = "uipickerreposjoueur";
const SEUL: &str = "uipickerreposseul";
const LISTE_OK: &str = "uipickerreposok";
/// shortcut: 50 joueurs par équipe, au-delà ils ne sont pas reposés ; monter MAXI (100 au plus)
const MAXI: usize = 50;
const GROUPE: usize = 10;

pub const FONCTIONS_BUNDLE: &str = crate::club_amical::FONCTIONS_BUNDLE;
const FN_REUNIR: &str = "4585c8d446080a646b0005306b936486";
const FN_SEUL: &str = "d34187d8126e28f438807c0a93d2faf6";
/// (guid, nom dans FM, notre nom, fonction source, nœud) ; BindCreateListToDestination range un StructList, que
/// CombinedLists saute (il ne lit que les List) -> la liste d'un joueur passe par CreateChoiceList, qui rend une List
const CIBLES: [(&str, &str, &str, &str, &str); 2] = [
    (FN_REUNIR, "BindMultipleListsHasItemsToEnabled", "UIPickerReunirListes-v1", "BindGroupSIDropdown", "ListFunctions_CombinedLists"),
    (FN_SEUL, "BindListContainsValueToEnabled", "UIPickerListeSeule-v1", "BindCreateListSIDropdown", "ListFunctions_CreateChoiceList"),
];
/// BindListItemUsingIndexToDestinationIfNotNull
const FN_ELEMENT: &str = "1f968d66d61c9a443ae9625b7a6ef5e3";
/// BindAndSetToDestinationOnListItemCountComparison
const FN_NOMBRE: &str = "144abf01bdf168d499c2cc2350acb89e";
/// BindListHasItemsToDestination
const FN_REMPLIE: &str = "8f4d9972225be3e4ab4bb36a1eebbaf7";
/// BindAndSetAorBToDestinationOnCondition
const FN_CONDITION: &str = "7401d638fac886647b252bd4c3b8232c";
/// A si la référence existe, sinon B
const FN_SI_NUL: &str = "079b54afdf49eb242aba84c36407187b";
const OP_INF_EGAL: i32 = 1;

enum Arg<'a> {
    C(&'a str),
    L(&'a [String]),
    B(bool),
    E(i32),
    Op(i32),
}
use Arg::{Op, B, C, E, L};

fn fonction(guid: &str, args: &[Arg]) -> Value {
    let brut = |ty: &str, v: Vec<u8>| [write_varint(ty.len() as u64), ty.as_bytes().to_vec(), v].concat();
    let args: Vec<Vec<u8>> = args
        .iter()
        .map(|a| match a {
            C(c) => brut("SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]", chemin_arg(c)),
            L(l) => {
                assert!(l.len() <= GROUPE, "StructList de FM : 10 places");
                let mut v = write_varint(l.len() as u64);
                l.iter().for_each(|c| v.extend(chemin_arg(c)));
                brut("SI.VisualScripting.StructListVisualArg`1[SI.Bindable.BindingPath]", v)
            }
            B(b) => brut("SI.VisualScripting.BooleanVisualArg", vec![u8::from(*b)]),
            E(n) => brut("SI.VisualScripting.Int32VisualArg", n.to_le_bytes().to_vec()),
            Op(n) => brut(
                "SI.VisualScripting.EnumVisualArg`1[SI.VisualScripting.GeneralVisualFunction+ComparisonOperator]",
                n.to_le_bytes().to_vec(),
            ),
        })
        .collect();
    let mut f = vide_fonction();
    set_path(&mut f, &["m_target", "m_guid"], Value::from(guid));
    poser_arguments(&mut f, &args);
    f
}

/// BindingSetter de FM : fonctions, variables (nom, valeur de départ), JOUEUR en référence
fn reglage(t: &mut Modele, mx: &Morceaux, parent: i64, fonctions: Vec<Value>, variables: &[(&str, &str)], joueur: bool) -> Result<i64> {
    let b = copie(t, &mx.sa, mx.premier, parent, None)?;
    let sd = t.sd_mut(b).ok_or_else(|| absent("BindingSetter"))?;
    sd.set("name", Value::from(""));
    let mut references = vec![];
    if joueur {
        let mut r = sd.get("ReferenceVariables").and_then(|l| l.index(0)).cloned().ok_or_else(|| absent("ReferenceVariables"))?;
        r.set("m_name", Value::from(JOUEUR));
        let mut ty = Value::map();
        ty.set("id", Value::Int(TYPE_PERSONNE));
        r.set("m_type", ty);
        references.push(r);
    }
    let variables = variables.iter().map(|(n, v)| variable(n, v)).collect();
    for (k, v) in [("ReferenceVariables", references), ("ValueVariables", variables), ("BindFunction", fonctions)] {
        sd.set(k, Value::List(v));
        sd.set(&format!("{k}_UxmlAttributeFlags"), Value::Int(1));
    }
    t.set_classes(b, vec![]);
    regle_aucune(t, b);
    Ok(b)
}

/// la même action de FM que le bouton repos, sur `liste`
fn intensite(t: &mut Modele, mx: &Morceaux, parent: i64, liste: &str, gabarit: &str) -> Result<i64> {
    let b = t.cloner_externe(&mx.si, mx.intensite, parent, None)?;
    t.copier_usings(&mx.si, mx.intensite);
    sd_set(t, b, "name", Value::from(""));
    sans_style(t, b);
    t.set_classes(b, vec![]);
    for r in t.parcours(Some(b)) {
        if t.type_name(r) == "FM.UI.FMActionButton" {
            let mut chemin = Value::map();
            chemin.set("m_path", Value::from(liste));
            for (k, v) in [("RecordsBinding", chemin), ("ActionsListWidget", reference(gabarit))] {
                sd_set(t, r, k, v);
                sd_set(t, r, &format!("{k}_UxmlAttributeFlags"), Value::Int(1));
            }
            t.set_classes(r, vec![]);
        }
    }
    Ok(b)
}

/// aiguillage de FM sur un booléen : 1er enfant si faux, 2e si vrai ; ne construit que la branche affichée
fn aiguillage(t: &mut Modele, mx: &Morceaux, parent: i64, chemin: &str) -> Result<i64> {
    let s = copie(t, &mx.si, mx.intensite, parent, None)?;
    let sd = t.sd_mut(s).ok_or_else(|| absent("aiguillage"))?;
    sd.set("name", Value::from(""));
    set_path(sd, &["Binding", "m_direct", "Path", "m_path"], Value::from(chemin));
    t.set_classes(s, vec![]);
    regle_aucune(t, s);
    Ok(s)
}

pub(crate) fn construire_sonde(t: &mut Modele, mx: &Morceaux) -> Result<()> {
    let racine = vider(t)?;
    let a = copie(t, &mx.sa, mx.racine_actions, racine, None)?;
    let sd = t.sd_mut(a).ok_or_else(|| absent("BindingExpect"))?;
    // une variable écrite depuis un modèle inclus doit être un paramètre facultatif de ce modèle
    for n in [REFUS, FAIT] {
        let mut p = parametre(sd, n, 0, 1)?;
        set_path(&mut p, &["defaultValue", "m_scopeValue", "m_serializedData"], Value::from("Bool|0|"));
        sd.get_mut("Parameters").ok_or_else(|| absent("Parameters"))?.push(p);
    }
    t.set_classes(a, vec![]);
    let p = mx.premier_de(t, a, "action.Items", "item")?;
    let ecrire = vec![
        fonction(FN_SI_NUL, &[C("item"), C("item.Disabled"), C("const.False"), C(REFUS), B(true)]),
        fonction(FN_SI_NUL, &[C("item"), C("const.True"), C("item.Disabled"), C(FAIT), B(true)]), // après REFUS
    ];
    reglage(t, mx, p, ecrire, &[], false)?;
    nommer(t, a, NOM_SONDE);
    sans_style(t, racine);
    Ok(())
}

/// le tri, au bout de la boîte du bouton repos ; faux = déjà là
pub(crate) fn construire(t: &mut Modele, mx: &Morceaux, boite: i64, gabarit: &str) -> Result<bool> {
    if premier(t, |t, r| t.nom(r) == NOM).is_some() {
        return Ok(false);
    }
    retirer(t);
    let v = reglage(t, mx, boite, vec![], &[(REFUS, "Bool|0|"), (FAIT, "Bool|0|")], false)?;
    nommer(t, v, NOM);
    intensite(t, mx, v, LISTE, GUID_SONDE)?;
    let s = aiguillage(t, mx, v, REFUS)?;
    reglage(t, mx, s, vec![], &[], false)?; // liste acceptée : rien, le bouton d'origine est là
    let oks: Vec<String> = (0..MAXI).map(|k| format!("{LISTE_OK}{k}")).collect();
    let groupes: Vec<String> = (0..MAXI.div_ceil(GROUPE)).map(|i| format!("{LISTE_OK}groupe{i}")).collect();
    let mut places: Vec<(&str, &str)> = oks.iter().chain(&groupes).map(|n| (n.as_str(), "Unset")).collect();
    places.extend([(LISTE_OK, "Unset"), (TERMINE, "Bool|0|")]);
    let w = reglage(t, mx, s, vec![], &places, false)?;
    let tri = aiguillage(t, mx, w, TERMINE)?;
    let sondes = reglage(t, mx, tri, vec![], &[], false)?;
    reglage(t, mx, tri, vec![], &[], false)?; // trié : plus aucune sonde
    for (k, ok) in oks.iter().enumerate() {
        let k = k as i32;
        let lire = vec![
            fonction(FN_ELEMENT, &[C(LISTE), C(JOUEUR), E(k), B(false), B(false)]),
            fonction(FN_NOMBRE, &[C(ABSENT), C(LISTE), Op(OP_INF_EGAL), E(k), B(false)]),
        ];
        let j = reglage(t, mx, sondes, lire, &[(REFUS, "Bool|0|"), (FAIT, "Bool|0|"), (ABSENT, "Bool|0|"), (SEUL, "Unset")], true)?;
        let a = aiguillage(t, mx, j, ABSENT)?;
        let seul = [JOUEUR.to_string()];
        let l = reglage(t, mx, a, vec![fonction(FN_SEUL, &[L(&seul), C(SEUL)])], &[], false)?;
        let zero = fonction(FN_CONDITION, &[C("const.Zero"), C("const.Zero"), C(ok), B(true), C(ABSENT), B(true)]);
        reglage(t, mx, a, vec![zero], &[], false)?;
        intensite(t, mx, l, JOUEUR, GUID_SONDE)?;
        let x = aiguillage(t, mx, l, FAIT)?;
        reglage(t, mx, x, vec![], &[], false)?; // FM n'a pas encore répondu : la place reste « Unset »
        let garder = fonction(FN_CONDITION, &[C(SEUL), C("const.Zero"), C(ok), B(true), C(REFUS), B(true)]);
        reglage(t, mx, x, vec![garder], &[], false)?;
    }
    let reunir = oks.chunks(GROUPE).zip(&groupes).map(|(p, n)| fonction(FN_REUNIR, &[L(p), C(n)])).collect();
    let g = reglage(t, mx, w, reunir, &[], false)?;
    let g = reglage(t, mx, g, vec![fonction(FN_REUNIR, &[L(&groupes), C(LISTE_OK)])], &[], false)?;
    let g = reglage(t, mx, g, vec![fonction(FN_REMPLIE, &[C(LISTE_OK), C(TERMINE), B(false), B(false)])], &[], false)?;
    let b = intensite(t, mx, g, LISTE_OK, gabarit)?;
    t.set_classes(b, vec!["margin-left-global-gap-regular".into()]);
    Ok(true)
}

pub(crate) fn retirer(t: &mut Modele) -> bool {
    retirer_par_pred(t, |n| n.starts_with(PREFIXE))
}

// ---------- les fonctions « réunir des listes » et « liste d'un joueur »
fn noeud<'a>(g: &'a Value, debut: &str) -> Result<&'a Value> {
    refs(g).iter().find(|r| classe_de(r).starts_with(debut)).ok_or_else(|| absent(debut))
}

fn lu(v: &Value, chemin: &[&str]) -> Result<Value> {
    chemin.iter().try_fold(v, |v, k| v.get(k)).cloned().ok_or_else(|| absent(chemin.join(".")))
}

/// BindCreateListToDestination dont le nœud « créer » devient `n` (pris dans `source`)
fn graphe(a: &Atelier, cible: &Value, nom: &str, source: &str, n: &str) -> Result<Value> {
    let lire = |n: &str| a.lire(a.par_nom(n).ok_or_else(|| absent(n))?);
    let mut g = lire("BindCreateListToDestination")?;
    let (lien, vieux, ecrire) = (noeud(&g, "BindNode")?.clone(), noeud(&g, "ListFunctions_")?.clone(), noeud(&g, "VisualFunctionLibrary_SetBinding")?.clone());
    let mut reunir = noeud(&lire(source)?, n)?.clone();
    let mut poser = noeud(&lire("BindNItemsFromListToDestination")?, "VisualFunctionLibrary_SetListBinding")?.clone();
    let mut lien2 = lien.clone();
    // à la place des anciens nœuds, mêmes numéros
    reunir.set("rid", lu(&vieux, &["rid"])?);
    poser.set("rid", lu(&ecrire, &["rid"])?);
    set_path(&mut lien2, &["data", "m_outputAsyncExecSocket", "m_destinationID"], lu(&reunir, &["data", "m_execInExecInput", "m_id"])?);
    let sorties = lu(&lien, &["data", "m_outputAsyncExecSocket", "m_dataOutputSockets"])?;
    let entree = sorties.index(0).and_then(|s| s.get("m_id")).cloned().ok_or_else(|| absent("sortie de BindNode"))?;
    set_path(&mut reunir, &["data", "m_dataInValues", "m_sourceID"], entree);
    if lu(&reunir, &["data", "m_dataInAllowDuplicates"]).is_ok() {
        // chaque joueur n'est donné qu'une fois
        let mut vide = Value::map();
        vide.set("m_idBytes", Value::List(vec![Value::Int(0); 16]));
        set_path(&mut reunir, &["data", "m_dataInAllowDuplicates", "m_sourceID"], vide);
        let avant = lu(&reunir, &["data", "m_dataInAllowDuplicates", "m_defaultSocketValue", "m_value"]).ok();
        let mut oui = Value::map();
        oui.set("m_value", crate::pouces::comme(avant.as_ref(), 1));
        set_path(&mut reunir, &["data", "m_dataInAllowDuplicates", "m_defaultSocketValue"], oui);
    }
    set_path(&mut reunir, &["data", "m_execOutExecOutput", "m_destinationID"], lu(&poser, &["data", "m_execInExecInput", "m_id"])?);
    set_path(&mut poser, &["data", "m_dataInValue", "m_sourceID"], lu(&reunir, &["data", "m_dataOutList", "m_id"])?);
    for k in ["m_dataInTarget", "m_dataInDest", "m_dataInForceUpdate"] {
        set_path(&mut poser, &["data", k, "m_sourceID"], lu(&ecrire, &["data", k, "m_sourceID"])?);
    }
    let l = g.get_mut("references").and_then(|r| r.get_mut("RefIds")).and_then(Value::as_list_mut).ok_or_else(|| absent("RefIds"))?;
    for (ancien, neuf) in [(lien, lien2), (vieux, reunir), (ecrire, poser)] {
        *l.iter_mut().find(|r| **r == ancien).ok_or_else(|| absent("nœud"))? = neuf;
    }
    rattacher(&mut g, &lu(cible, &["m_id"])?);
    for k in ["m_GameObject", "m_Enabled", "m_Script", "m_id"] {
        g.set(k, lu(cible, &[k])?);
    }
    g.set("m_Name", Value::from(nom));
    g.set("m_name", Value::from(nom));
    Ok(g)
}

/// réécrit les deux fonctions de FM sans usage, ou les remet ; vrai = quelque chose a changé
pub fn fonctions(a: &mut Atelier, orig: Option<&Atelier>, retirer: bool) -> Result<bool> {
    let mut a_faire = Vec::new();
    for (guid, origine, nom, source, n) in CIBLES {
        let pid = guid_pid(a, guid).ok_or_else(|| absent(format!("fonction de FM {origine}")))?;
        let mut cible = a.lire(pid)?;
        let actuel = lu(&cible, &["m_Name"])?.as_str().unwrap_or("").to_string();
        let posee = actuel.starts_with("UIPicker");
        if if retirer { !posee } else { actuel == nom } {
            continue;
        }
        if posee {
            cible = orig.and_then(|o| o.lire(pid).ok()).ok_or_else(|| absent(format!("sauvegarde de {origine}")))?;
        }
        if lu(&cible, &["m_Name"])?.as_str() != Some(origine) {
            return Err(absent(format!("fonction de FM {origine}")));
        }
        a_faire.push((pid, cible, nom, source, n));
    }
    if a_faire.is_empty() {
        return Ok(false);
    }
    if !retirer {
        let prises: HashSet<i64> = appelees(a)?;
        if a_faire.iter().any(|x| prises.contains(&x.0)) {
            return Err(Error("une autre fonction de FM appelle maintenant celle du bouton repos, rien écrit".into()));
        }
        for x in &mut a_faire {
            x.1 = graphe(a, &x.1, x.2, x.3, x.4)?;
        }
    }
    a_faire.into_iter().for_each(|(pid, g, ..)| a.poser(pid, g));
    Ok(true)
}
