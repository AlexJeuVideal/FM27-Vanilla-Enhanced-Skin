//! Le rang du joueur (« 3/100 ») à côté de ses stats : fiche (vue Stats, pizzas), Data équipe, Data du championnat (essais
//! Python essai_rang_fiche v8 et essai_rang_data v6, validés en jeu le 2026-12-28).
//! FM ne donne ni rang ni percentile : c'est la place dans ses classements, qu'il coupe à 100 joueurs (`calcul::PLAFOND`).
//! Fiche et Data du championnat : percentile (« P87 ») avec le mod (`mod_stats`) et une liste complète, sinon le rang ; effectif et clubs : le rang.
//! Avec le mod : pizzas au percentile et choix de la saison (`pizza`), choix de la saison dans Data du championnat (`saison`).
//! Posé après tout ce qui écrit la fiche et les pages Data ; se défait sur place. Partie absente (fiche_stats90 ou page Data
//! coupée, mode Moneyball) : sautée.

mod calcul;
pub(crate) use calcul::{appelees, classe_de, rattacher, refs};
mod data;
mod fiche;
mod pizza;
mod saison;

use super::portail::{mettre, nommer};
use super::prets::RAPPORT;
use super::*;
use crate::hierarchie::{LISTE_SOURCE, OP_SUP};
use crate::moneyball::{args_de, poser_args, FN_ECHELLE, T_BOOL, T_CHEMIN, T_SINGLE};
use crate::pouces::chemin_arg;
use crate::staff::{path_arg, variable, vide_fonction};
use crate::uiargs::write_varint;

const PREFIXE: &str = "UIPickerRang";
/// px : hauteur d'une étiquette de la fiche
const HAUT: f64 = 12.0;
const OP_DIFFERENT: i32 = 5;
/// liste pleine, donc coupée par FM : gris en dessous (au-delà du 25e), la couleur n'y est pas sûre
const SUR: i32 = 75;
/// BindAndSetAorBToDestinationOnIntComparison
const FN_CHOIX: &str = "c4a44b7871191264db60b54fb75c714a";
const A_OP: &[u8] = b"SI.VisualScripting.EnumVisualArg`1[SI.VisualScripting.GeneralVisualFunction+ComparisonOperator]";
const GRIS_CLASSE: &str = "global-text-secondary";

/// un argument de fonction de FM
fn arg(ty: &[u8], v: &[u8]) -> Vec<u8> {
    let mut a = write_varint(ty.len() as u64);
    a.extend(ty);
    a.extend(v);
    a
}

fn arg_chemin(c: &str) -> Vec<u8> {
    arg(T_CHEMIN, &chemin_arg(c))
}

fn fonction(guid: &str, args: &[Vec<u8>]) -> Value {
    let mut f = vide_fonction();
    poser(&mut f, &["m_target", "m_guid"], Value::from(guid));
    poser_arguments(&mut f, args);
    f
}

/// « vers = vrai si a op b, sinon faux », tous des noms de variables
fn si_var(vrai: &str, faux: &str, vers: &str, a: &str, op: i32, b: &str) -> Value {
    let mut args = [vrai, faux, vers].map(arg_chemin).to_vec();
    args.push(arg(T_BOOL, &[0]));
    args.push(arg(A_OP, &op.to_le_bytes()));
    args.extend([a, b].map(arg_chemin));
    fonction(FN_CHOIX, &args)
}

const FEUILLE: [&str; 5] = ["m_Rules", "floats", "dimensions", "colors", "strings"];

/// classe qui garde les tailles de la feuille d'avant nous
fn tailles_feuille(o: &Ouvert, marque: &str) -> String {
    let l = FEUILLE.map(|k| o.f.valeur.get(k).and_then(Value::as_list).map_or(0, <[Value]>::len).to_string());
    format!("{marque}{}", l.join("-"))
}

fn lire_tailles(classe: &str, marque: &str) -> Option<Vec<usize>> {
    let l: Vec<usize> = classe.strip_prefix(marque)?.split('-').filter_map(|n| n.parse().ok()).collect();
    (l.len() == FEUILLE.len()).then_some(l)
}

/// nos règles sont à la fin de la feuille : enlevées, sauf si une autre fonction a écrit après nous
fn rendre_feuille(o: &mut Ouvert, tailles: &[usize]) {
    let haute = o.t.parcours(None).into_iter().filter_map(|r| o.t.elem(r)?.get("m_RuleIndex")?.as_i64()).max().unwrap_or(-1);
    if haute >= tailles[0] as i64 {
        return;
    }
    for (k, &n) in FEUILLE.iter().zip(tailles) {
        if let Some(l) = o.f.valeur.get_mut(k).and_then(Value::as_list_mut) {
            l.truncate(n);
        }
    }
    o.f.modifiee = true;
}

fn existe(t: &Modele, r: i64) -> bool {
    t.elem(r).is_some()
}

/// un modèle en cours ; une règle par style, partagée (479 étiquettes sur la fiche)
struct Dessin<'a> {
    p: P<'a>,
    regles: HashMap<String, i64>,
}

impl<'a> Dessin<'a> {
    fn new(c: &'a Contexte<'a>, src: &'a Sources, o: Ouvert) -> Dessin<'a> {
        let mut p = P::new(o, src, c, PREFIXE);
        p.remap_de = Some(RAPPORT);
        Dessin { p, regles: HashMap::new() }
    }

    fn t(&mut self) -> &mut Modele {
        &mut self.p.o.t
    }

    /// le style de `r`, à la place de celui qu'il avait
    fn regle(&mut self, r: i64, css: Css) -> Result<i64> {
        let cle = format!("{css:?}");
        regle_vide(self.t(), r);
        if let Some(&i) = self.regles.get(&cle) {
            if let Some(e) = self.t().elem_mut(r) {
                e.set("m_RuleIndex", Value::Int(i));
            }
        } else if !css.is_empty() {
            self.p.style(r, css)?;
            let i = self.t().elem(r).and_then(|e| e.get("m_RuleIndex")).and_then(Value::as_i64).unwrap_or(-1);
            self.regles.insert(cle, i);
        }
        Ok(r)
    }

    /// un élément de FM sans enfants, classes ni style
    fn copier(&mut self, modele: &str, quoi: &str, parent: i64, pred: impl Fn(&Modele, i64) -> bool) -> Result<i64> {
        let (s, r) = self.p.trouver(modele, quoi, pred)?;
        let t = self.t();
        let n = t.cloner_externe(&s.t, r, parent, None)?;
        vider(t, n);
        t.set_classes(n, vec![]);
        if let Some(e) = t.elem_mut(n) {
            e.set("m_SerializedDataOverride", Value::List(vec![]));
        }
        regle_vide(t, n);
        nommer(t, n, "");
        sans_clic(t, n);
        Ok(n)
    }

    fn boite(&mut self, parent: i64, nom: &str, css: Css) -> Result<i64> {
        let r = vide(&mut self.p.o, self.p.src, parent, nom)?;
        sans_clic(self.t(), r);
        self.regle(r, css)
    }

    /// variables remplies par des fonctions de FM ; un enfant lit ce que son parent a écrit
    fn regler(&mut self, parent: i64, variables: &[&str], fonctions: Vec<Value>) -> Result<i64> {
        self.reglage(parent, variables.iter().map(|n| variable(n, "Int|0|")).collect(), fonctions)
    }

    /// pareil, avec leurs valeurs de départ
    fn reglage(&mut self, parent: i64, variables: Vec<Value>, fonctions: Vec<Value>) -> Result<i64> {
        let r = self.copier("YouthSetupTile_4x2", "régleur", parent, |t, r| typ(t, r) == "BindingSetter")?;
        for (k, v) in [("BindFunction", fonctions), ("ValueVariables", variables), ("ReferenceVariables", vec![])] {
            mettre(self.t(), r, k, Value::List(v));
        }
        Ok(r)
    }

    fn variables(&mut self, parent: i64, valeurs: &[(&str, String)]) -> Result<i64> {
        let r = self.copier("CompetitionSiteTeamStatsTile_Nx8", "variables", parent, |t, r| t.nom(r) == "BindingTypes")?;
        let l = valeurs.iter().map(|(n, x)| variable(n, x)).collect();
        mettre(self.t(), r, "ValueVariables", Value::List(l));
        Ok(r)
    }

    /// toutes les conditions (donnée, opérateur, valeur) ; rend le dernier emboîté
    fn si(&mut self, mut parent: i64, chemin: &str, conditions: &[(i32, i32)]) -> Result<i64> {
        for &(op, v) in conditions {
            parent = self.p.si_entier(parent, chemin, op, v)?;
            sans_clic(self.t(), parent);
        }
        Ok(parent)
    }

    /// la case montrée quand deux nombres de FM sont égaux, puis celle montrée sinon
    fn egaux(&mut self, parent: i64, a: &str, b: &str) -> Result<[i64; 2]> {
        let [non, oui] = self.p.c_compare(parent, a, OP_EGAL, b)?;
        let sw = self.t().parent_de(oui).ok_or_else(|| absent("comparaison de FM"))?;
        mettre(self.t(), sw, "AlwaysInstantiate", Value::Int(0));
        for r in [sw, oui, non] {
            sans_clic(self.t(), r);
            regle_vide(self.t(), r);
        }
        Ok([oui, non])
    }

    /// une ligne (modèle `guid`, qui la lit sous le nom « ligne ») par élément de la liste
    fn liste(&mut self, parent: i64, chemin: &str, guid: &str, css: Css) -> Result<i64> {
        let li = self.copier(LISTE_SOURCE.0, "liste", parent, |t, r| t.nom(r) == LISTE_SOURCE.1)?;
        let sd = self.t().sd(li).ok_or_else(|| absent("liste"))?;
        let lien = path_arg(sd.get("VisualFuncBinding").unwrap_or(&Value::None), chemin)?;
        let mut modele = sd.get("ItemTemplate").cloned().ok_or_else(|| absent("liste"))?;
        modele.set("m_AssetGUID", Value::from(guid));
        for (k, v) in [
            ("ItemUssClassName", Value::from("")),
            ("ItemParamName", Value::from("ligne")),
            ("ItemTemplate", modele),
            ("VisualFuncBinding", lien),
        ] {
            mettre(self.t(), li, k, v);
        }
        self.regle(li, css)
    }

    /// le modèle vidé et ce qu'il lit : (nom, type, valeur par défaut ou None = obligatoire). Il ne voit rien d'autre.
    fn racine(&mut self, nom: &str, params: &[(&str, i64, Option<&str>)], css: Css) -> Result<i64> {
        let haut = self.t().racine().ok_or_else(|| absent(nom))?;
        vider(self.t(), haut);
        let e = self.copier("PlayerNameCell", "paramètre binding", haut, |t, r| typ(t, r) == "BindingExpect")?;
        let l = self.t().sd(e).and_then(|d| d.get("Parameters")).and_then(Value::as_list).and_then(<[Value]>::first).cloned();
        let p0 = l.ok_or_else(|| absent("paramètre binding"))?;
        let l = params.iter().map(|(n, i, defaut)| {
            let mut p = p0.clone();
            p.set("name", Value::from(*n));
            p.set("type", mapv(vec![("id", Value::Int(*i))]));
            p.set("m_serialisedType", Value::Int(*i));
            p.set("isOptional", Value::Int(i64::from(defaut.is_some())));
            if let Some(d) = defaut {
                poser(&mut p, &["defaultValue", "m_kind"], Value::Int(0));
                poser(&mut p, &["defaultValue", "m_scopeValue", "m_serializedData"], Value::from(*d));
            }
            p
        });
        let l = Value::List(l.collect());
        mettre(self.t(), e, "Parameters", l);
        nommer(self.t(), e, nom);
        self.regle(e, css)
    }
}

/// ce que rend une partie
type Partie = (Vec<String>, Vec<Ecrit>);

fn appliquer(c: &Contexte) -> Result<Pose> {
    let src = c.sources()?;
    let (mut msgs, mut ecrits) = pizza::installer(c, Some(&src))?;
    let (m, e) = data::installer(c, &src)?;
    msgs.extend(m);
    ecrits.extend(e);
    let (m, e) = saison::installer(c, Some(&src))?;
    msgs.extend(m);
    ecrits.extend(e);
    if msgs.is_empty() {
        msgs.push("rang : ni stats sur la fiche ni page Data, rien à poser".into());
    }
    Ok((true, msgs, ecrits))
}

fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    let (mut msgs, mut ecrits) = pizza::installer(c, None)?;
    let (m, e) = saison::installer(c, None)?;
    msgs.extend(m);
    ecrits.extend(e);
    let (m, e) = data::retirer(c, &data::PAGES, &data::GABARITS)?;
    msgs.extend(m);
    ecrits.extend(e);
    Ok((true, msgs, ecrits))
}

fn autres(a: &mut [Atelier], o: &[Option<Atelier>], retirer: bool, _classique: bool) -> Result<Vec<String>> {
    let mut faits = calcul::fonctions(&mut a[0], o[0].as_ref(), retirer)?;
    if data::colonnes(&mut a[1], retirer)? {
        faits.push("rang : colonnes des pages Data".into());
    }
    if data::vues(&mut a[2], retirer)? {
        faits.push("rang : vues de l'onglet Joueurs".into());
    }
    Ok(faits)
}

pub const ECRAN: Ecran = Ecran {
    nom: "rang_stats",
    parent: None,
    appliquer,
    retirer,
    bundles: &["ui-visualfunctions_assets_all.bundle", "ui-tablefactories_assets_all.bundle", "ui-tableviews_assets_all.bundle"],
    autres: Some(autres),
};
