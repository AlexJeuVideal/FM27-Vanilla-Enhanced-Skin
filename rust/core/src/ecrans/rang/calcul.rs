//! Le calcul : place d'un élément dans une liste, et percentile = 100 x (total - place) / (total - 1), pour la couleur.
//! FM ne divise pas dans ses liaisons, mais une de ses fonctions a un nœud « pourcentage ». 4 fonctions visuelles que rien ne
//! cite (ni GUID dans les bundles, ni m_PathID d'une autre fonction : sinon FM plante, vu le 2026-12-28) sont réécrites.

use super::*;
use crate::club_amical::{guid_pid, id_neuf};
use crate::ecrans::data_equipe::liste_mut;
use std::collections::HashSet;

/// FM coupe ses classements de joueurs à 100 ; plus (mod BepInEx) ou moins = la liste est complète
pub(super) const PLAFOND: i32 = 100;
/// bornes de la pizza, puis ses couleurs, de la pire à la meilleure ; vert foncé éclairci : illisible en petit
const BORNES: [i32; 4] = [25, 50, 75, 95];
const COULEURS: [[f64; 3]; 5] =
    [crate::moneyball::COULEURS[0], crate::moneyball::COULEURS[1], crate::moneyball::COULEURS[2], crate::moneyball::COULEURS[3], [0.06, 0.62, 0.27]];

const FN_PERCENTILE: &str = "99297152029607d49a933ca65d6c9c98";
const FN_PLACE: &str = "518d9032932ab38449410a4bdb58bff2";
const FN_INVERSE: &str = "4f4968e98c5bb4744be5b6206d5d063c";
const FN_ETAPE: &str = "f0a484a4782df554c8a5809caa8323a4";
/// BindListItemsCount de FM : nombre d'éléments d'une liste
const FN_NOMBRE: &str = "96d2a04b75016c74980995c0eee24c2e";
/// (guid, nom dans FM, notre nom) ; mêmes noms que l'essai Python v2 : même graphe
const CIBLES: [(&str, &str, &str); 4] = [
    (FN_PERCENTILE, "BindAndMapIntToVisible", "UIPickerPercentile-v2"),
    (FN_PLACE, "BindIndexOrLessToSwitch", "UIPickerPlaceDansListe-v2"),
    (FN_INVERSE, "BindTypedValueToVisible", "UIPickerPercentileInverse-v2"),
    (FN_ETAPE, "BindIntBetweenPropertiesToVisible", "UIPickerEtapeJoueur-v1"),
];
const SOCLE: &str = "BindListItemsCountWithOffsetToDestination";
const N_POURCENT: &str = "GeneralVisualFunction_CalculatePercentBetweenValuesAndDifference_int_int_int_int_bool";
const N_INDEX: &str = "VisibleFunctions_GetIndexOfValueInList";
const N_PLUS: &str = "GeneralVisualFunction_Add_int_int_int";
const N_MOINS: &str = "GeneralVisualFunction_Subtract_int_int_int";
const N_LIRE: &str = "TypedValueVisualFunctionLibrary_GetInt";
const N_LISTE: &str = "TypedValueVisualFunctionLibrary_GetTypedList";
const N_CREER: &str = "TypedValueVisualFunctionLibrary_IntToTypedValue";
const N_ECRIRE: &str = "VisualFunctionLibrary_SetBinding";
const MONOBEHAVIOUR: i32 = 114;

/// (conditions sur le percentile, couleur), une seule vraie à la fois
pub(super) fn bandes() -> Vec<(Vec<(i32, i32)>, [f64; 3])> {
    let bas = |i: usize| i.checked_sub(1).map(|i| (OP_SUP, BORNES[i] - 1));
    let haut = |i: usize| BORNES.get(i).map(|b| (OP_INF_EGAL, b - 1));
    COULEURS.iter().enumerate().map(|(i, c)| (bas(i).into_iter().chain(haut(i)).collect(), *c)).collect()
}

/// première bande sûre quand la liste est pleine
pub(super) fn premiere_sure() -> usize {
    BORNES.iter().position(|b| *b == SUR).map_or(0, |i| i + 1)
}

fn appel(guid: &str, a: &str, b: &str, cible: &str) -> Value {
    fonction(guid, &[arg_chemin(a), arg_chemin(b), arg_chemin(cible), arg(T_BOOL, &[1])])
}

/// `inverse` : le premier du classement est le pire
pub(super) fn percentile(place: &str, total: &str, cible: &str, inverse: bool) -> Value {
    appel(if inverse { FN_INVERSE } else { FN_PERCENTILE }, total, place, cible)
}

/// cible = 256 x numéro du joueur + étape : une liste par joueur, FM garde les siennes et les redonne à tout le monde
pub(super) fn etape_joueur(joueur: &str, etape: &str, cible: &str) -> Value {
    appel(FN_ETAPE, joueur, etape, cible)
}

/// 1 = premier, 0 = absent de la liste
pub(super) fn place(liste: &str, element: &str, cible: &str) -> Value {
    appel(FN_PLACE, liste, element, cible)
}

/// `dernier` : dernier réglage de la fonction de FM, tel que vu en jeu (vrai sur la fiche, faux dans les pages Data)
pub(super) fn nombre(liste: &str, cible: &str, dernier: bool) -> Value {
    fonction(FN_NOMBRE, &[arg_chemin(liste), arg_chemin(cible), arg(T_BOOL, &[u8::from(dernier)])])
}

// ------------------------------------------------------------------------------------------------- les graphes
pub(crate) fn classe_de(r: &Value) -> &str {
    va(r, &["type", "class"]).and_then(Value::as_str).unwrap_or("")
}

pub(crate) fn refs(g: &Value) -> &[Value] {
    va(g, &["references", "RefIds"]).and_then(Value::as_list).unwrap_or(&[])
}

fn noeud_de<'a>(g: &'a Value, classe: &str) -> Result<&'a Value> {
    refs(g).iter().find(|r| classe_de(r) == classe).ok_or_else(|| absent(classe))
}

fn rid(r: &Value) -> i64 {
    r.get("rid").and_then(Value::as_i64).unwrap_or(-1)
}

enum Entree {
    /// sortie d'un autre nœud
    De(Value),
    Fixe(i64),
}
use Entree::{De, Fixe};

/// le socle de FM vidé de ses nœuds de calcul : il lit deux données (a, b) et en écrit une
struct Graphe<'a> {
    socle: &'a Value,
    refs: Vec<Value>,
    a: Value,
    b: Value,
    graine: u64,
}

impl Graphe<'_> {
    fn new(socle: &Value, graine: u64) -> Result<Graphe<'_>> {
        let ecrire = noeud_de(socle, N_ECRIRE)?;
        let lien = noeud_de(socle, "BindNode")?;
        let mut l: Vec<Value> =
            refs(socle).iter().filter(|r| ["EntryNode", "BindNode", "VisualDataGetterNode"].contains(&classe_de(r))).cloned().collect();
        l.push(ecrire.clone());
        let entree = va(ecrire, &["data", "m_execInExecInput", "m_id"]).ok_or_else(|| absent("entrée du nœud d'écriture"))?;
        let n = l.iter_mut().find(|r| rid(r) == rid(lien)).ok_or_else(|| absent("BindNode"))?;
        poser(n, &["data", "m_outputAsyncExecSocket", "m_destinationID"], entree.clone());
        let sorties = va(lien, &["data", "m_outputAsyncExecSocket", "m_dataOutputSockets"]).and_then(Value::as_list);
        let ids: Vec<Value> = sorties.unwrap_or(&[]).iter().filter_map(|s| s.get("m_id").cloned()).collect();
        let [a, b] = <[Value; 2]>::try_from(ids).map_err(|_| absent("les deux données du socle"))?;
        Ok(Graphe { socle, refs: l, a, b, graine })
    }

    /// un nœud de FM recopié, identifiants neufs ; toutes ses entrées doivent être données. Rend sa sortie.
    fn noeud(&mut self, source: &Value, classe: &str, entrees: Vec<(&str, Entree)>) -> Result<Value> {
        let mut r = noeud_de(source, classe)?.clone();
        let libre = refs(self.socle).iter().chain(&self.refs).map(rid).max().unwrap_or(0) + 1;
        r.set("rid", Value::Int(libre));
        let d = r.get_mut("data").ok_or_else(|| absent(classe))?;
        if d.get("m_id").is_some() {
            d.set("m_id", id_neuf(&mut self.graine));
        }
        let cles: Vec<String> = d.as_map().unwrap_or(&[]).iter().map(|(k, _)| k.clone()).collect();
        for k in &cles {
            if let Some(v) = d.get_mut(k).filter(|v| v.get("m_id").is_some()) {
                v.set("m_id", id_neuf(&mut self.graine));
            }
        }
        if cles.iter().filter(|k| k.starts_with("m_dataIn")).count() != entrees.len() {
            return Err(absent(format!("entrées de {classe}")));
        }
        for (k, e) in entrees {
            let p = d.get_mut(&format!("m_dataIn{k}")).ok_or_else(|| absent(format!("{classe} : {k}")))?;
            match e {
                De(id) => p.set("m_sourceID", id),
                Fixe(v) => {
                    p.set("m_sourceID", mapv(vec![("m_idBytes", Value::List(vec![Value::Int(0); 16]))]));
                    let v = comme_avant(va(p, &["m_defaultSocketValue", "m_value"]), v);
                    p.set("m_defaultSocketValue", mapv(vec![("m_value", v)]))
                }
            };
        }
        let sortie = cles.iter().find(|k| k.starts_with("m_dataOut")).and_then(|k| va(d, &[k, "m_id"])).cloned();
        self.refs.push(r);
        sortie.ok_or_else(|| absent(format!("sortie de {classe}")))
    }

    fn finir(mut self, sortie: Value, cible: &Value, nom: &str) -> Result<Value> {
        poser(self.refs.iter_mut().find(|r| classe_de(r) == N_ECRIRE).ok_or_else(|| absent(N_ECRIRE))?, &["data", "m_dataInValue", "m_sourceID"], sortie);
        let mut g = self.socle.clone();
        let gardes: HashSet<i64> = self.refs.iter().map(rid).collect();
        let anciens: HashSet<i64> = refs(self.socle).iter().map(rid).collect();
        let noeuds = liste_mut(&mut g, &["m_nodes"])?;
        noeuds.retain(|n| gardes.contains(&rid(n)));
        noeuds.extend(self.refs.iter().map(rid).filter(|i| !anciens.contains(i)).map(|i| mapv(vec![("rid", Value::Int(i))])));
        poser(&mut g, &["references", "RefIds"], Value::List(self.refs));
        let id = cible.get("m_id").ok_or_else(|| absent(nom))?;
        rattacher(&mut g, id);
        for k in ["m_GameObject", "m_Enabled", "m_Script", "m_id"] {
            g.set(k, cible.get(k).cloned().ok_or_else(|| absent(k))?);
        }
        g.set("m_Name", Value::from(nom));
        g.set("m_name", Value::from(nom));
        Ok(g)
    }
}

/// même genre que la valeur de FM : un booléen reste un booléen
fn comme_avant(avant: Option<&Value>, v: i64) -> Value {
    crate::pouces::comme(avant, v)
}

/// tout nœud, entrée ou sortie appartient à la fonction réécrite, sinon FM plante
pub(crate) fn rattacher(v: &mut Value, id: &Value) {
    match v {
        Value::Map(m) => {
            for (k, x) in m.iter_mut() {
                if k == "m_parentID" { *x = id.clone() } else { rattacher(x, id) }
            }
        }
        Value::List(l) => l.iter_mut().for_each(|x| rattacher(x, id)),
        _ => {}
    }
}

fn graphe(a: &Atelier, guid: &str, cible: &Value, nom: &str) -> Result<Value> {
    let lire = |n: &str| a.lire(a.par_nom(n).ok_or_else(|| absent(n))?);
    let s = lire(SOCLE)?;
    if cible.get("m_Script") != s.get("m_Script") {
        return Err(absent(format!("{nom} : fonction du même genre que {SOCLE}")));
    }
    let graine = guid.bytes().fold(0u64, |h, b| h.wrapping_mul(31).wrapping_add(u64::from(b)));
    let mut g = Graphe::new(&s, graine)?;
    let (x, y) = (g.a.clone(), g.b.clone());
    let n = if guid == FN_PLACE {
        let liste = g.noeud(&s, N_LISTE, vec![("Value", De(x))])?;
        let i = g.noeud(&lire("BindStepperToIndexOfValueInList")?, N_INDEX, vec![("List", De(liste)), ("Value", De(y))])?;
        g.noeud(&lire("BindSITextAsRowIndex")?, N_PLUS, vec![("A", De(i)), ("B", Fixe(1))])?
    } else if guid == FN_ETAPE {
        let plus = lire("BindSITextAsRowIndex")?;
        let mut n = g.noeud(&s, N_LIRE, vec![("Value", De(x))])?;
        for _ in 0..8 {
            n = g.noeud(&plus, N_PLUS, vec![("A", De(n.clone())), ("B", De(n))])?;
        }
        let etape = g.noeud(&s, N_LIRE, vec![("Value", De(y))])?;
        g.noeud(&plus, N_PLUS, vec![("A", De(n)), ("B", De(etape))])?
    } else {
        let total = g.noeud(&s, N_LIRE, vec![("Value", De(x))])?;
        let place = g.noeud(&s, N_LIRE, vec![("Value", De(y))])?;
        let ecart = if guid == FN_INVERSE { vec![("A", De(place)), ("B", Fixe(1))] } else { vec![("A", De(total.clone())), ("B", De(place))] };
        let ecart = g.noeud(&s, N_MOINS, ecart)?;
        let autres = g.noeud(&s, N_MOINS, vec![("A", De(total)), ("B", Fixe(1))])?;
        let entrees = vec![("A", De(autres)), ("B", Fixe(0)), ("Difference", De(ecart)), ("SetDiffToZeroIfNegative", Fixe(1))];
        g.noeud(&lire("BindElementWidthFromValuesAndDiff")?, N_POURCENT, entrees)?
    };
    let sortie = g.noeud(&s, N_CREER, vec![("Value", De(n))])?;
    g.finir(sortie, cible, nom)
}

/// fonctions que d'autres fonctions de FM appellent : jamais une cible
pub(crate) fn appelees(a: &Atelier) -> Result<HashSet<i64>> {
    let mut l = HashSet::new();
    for pid in a.paths().into_iter().filter(|p| a.classe_de(*p) == Some(MONOBEHAVIOUR)) {
        let tt = a.lire(pid)?;
        let appels = refs(&tt).iter().filter(|r| classe_de(r) == "InvokeNode");
        l.extend(appels.filter_map(|r| va(r, &["data", "m_targetFunction", "m_PathID"]).and_then(Value::as_i64)));
    }
    Ok(l)
}

pub(super) fn fonctions(a: &mut Atelier, orig: Option<&Atelier>, retirer: bool) -> Result<Vec<String>> {
    let mut a_faire = Vec::new();
    for (guid, origine, nom) in CIBLES {
        let pid = guid_pid(a, guid).ok_or_else(|| absent(format!("fonction de FM {origine}")))?;
        let actuel = a.lire(pid)?;
        let posee = txt(&actuel, "m_Name").starts_with("UIPicker");
        if if retirer { posee } else { txt(&actuel, "m_Name") != nom } {
            let cible = if posee { orig.and_then(|o| o.lire(pid).ok()).ok_or_else(|| absent(format!("sauvegarde de {origine}")))? } else { actuel };
            if txt(&cible, "m_Name") != origine {
                return Err(absent(format!("fonction de FM {origine}")));
            }
            a_faire.push((guid, pid, cible, nom));
        }
    }
    if a_faire.is_empty() {
        return Ok(vec![]);
    }
    if retirer {
        a_faire.into_iter().for_each(|(_, pid, cible, _)| a.poser(pid, cible));
        return Ok(vec!["rang : fonctions de FM remises".into()]);
    }
    let appelees = appelees(a)?;
    if let Some(x) = a_faire.iter().find(|x| appelees.contains(&x.1)) {
        return Err(Error(format!("{} : une autre fonction de FM l'appelle maintenant, rien écrit", txt(&x.2, "m_Name"))));
    }
    let graphes = a_faire.iter().map(|(guid, pid, cible, nom)| Ok((*pid, graphe(a, guid, cible, nom)?))).collect::<Result<Vec<_>>>()?;
    graphes.into_iter().for_each(|(pid, g)| a.poser(pid, g));
    Ok(vec!["rang : 4 fonctions de FM sans usage réécrites".into()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_seule_couleur_par_percentile() {
        let numero = |p: i32| {
            let vraies: Vec<usize> = bandes()
                .iter()
                .enumerate()
                .filter(|(_, (c, _))| c.iter().all(|&(op, v)| if op == OP_SUP { p > v } else { p <= v }))
                .map(|x| x.0)
                .collect();
            assert_eq!(vraies.len(), 1, "percentile {p}");
            vraies[0]
        };
        let l: Vec<usize> = [0, 24, 25, 49, 50, 74, 75, 94, 95, 100].map(numero).to_vec();
        assert_eq!(l, [0, 0, 1, 1, 2, 2, 3, 3, 4, 4]);
        assert_eq!(premiere_sure(), 3);
    }
}
