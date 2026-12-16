//! selections_retirer (Rust seulement, 2026-12-15 ; reprend l'essai Python essai_retirer_selection v3, VALIDÉ en jeu).
//!
//! Effectif > Sélections (joueurs appelés en sélection) : bouton « Retirer de l'équipe » tout à droite de chaque ligne,
//! un clic (au lieu de cocher le joueur > Actions > Consignes en sélection > Retirer de l'équipe).
//!
//! - Action de FM : PlayerSetInternationalInstructions (FM.GamePlugin.ActionID 812597624, global-metadata), UNE action
//!   à trois choix (Aucunes / 45 min par match / Retirer de l'équipe).
//! - Cellule = PlayerScoutRecGradeCellShortenedWithBorder (FM, citée par rien), réécrite depuis l'original : le
//!   BindingExpect de PraisePlayerTrainingDevelopmentButtonCell (binding = joueur), une rangée, un FMActionButton de FM
//!   (ActionId = ACTION, texte visible) dont le gabarit (ActionsListWidget) = GABARIT.
//! - Gabarit = AgentChatCard (FM, cité par rien), réécrit : ActionsListWidget de FM à plat (BindingExpect, ActionValid,
//!   FirstRemapper : 1re entrée de action.Items -> PARENT, pas « item » : un BindingSetter ne relit jamais ce qu'il
//!   écrit), puis le BindingSetter « entrée n° N » de FM (BindListItemUsingIndexToDestination, celui de
//!   PortalNewsTimedTile_6x4) : item = PARENT.ChildList[CHOIX], puis GenericActionButtonWidget de FM (même événement
//!   que le choix du menu : ActionData / Event / ID + action). Pas de bouton quand FM refuse (Consignes « N/A »).
//! - Colonne : PlayerTableFactory (ui-tablefactories : refaite par moral_icone_seule, `outils::MORAL_AUTRES`) = copie
//!   de praise-training-development-button, sans titre ; vue ClubInternationalsPlayerExpectationTableView
//!   (ui-tableviews) : colonne au bout, 170 px.

use crate::cellule::{self, typ, Issue};
use crate::modele::Modele;
use crate::notes::Atelier;
use crate::styles::Feuille;
use crate::typetree::{Error, Result};
use crate::uiargs::{build_args, parse_args};
use crate::value::Value;

pub const MARQUEUR: &str = "selections_retirer";
pub const VERSION: i64 = 1;
pub const ACTION: i64 = 812597624;
/// n° du choix (0 = Aucunes, 1 = 45 min par match, 2 = Retirer de l'équipe)
const CHOIX: i32 = 2;
pub const CELLULE: &str = "PlayerScoutRecGradeCellShortenedWithBorder";
pub const GABARIT: &str = "AgentChatCard";
pub const GUID_CELLULE: &str = "935d88e1cac1f7f49a751d0c5d1b76c9";
pub const GUID_GABARIT: &str = "d56178857a763c84f8a79a4f740cc9a0";
const PREFIXE: &str = "UIPickerSelectionsRetirer";
/// marques de l'essai (essai_retirer_selection) : remplacées par la fonction
const PREFIXE_ESSAI: &str = "UIPickerEssaiRetirerSelection";
pub const FABRIQUE: &str = "PlayerTableFactory";
pub const VUE: &str = "ClubInternationalsPlayerExpectationTableView";
pub const COLONNE: &str = "uipicker-retirer-selection-button";
const COLONNE_SOURCE: &str = "praise-training-development-button";
const LARGEUR: f64 = 170.0;
const LARGEUR_MIN: f64 = 44.0;
const SRC_CELLULE: &str = "PraisePlayerTrainingDevelopmentButtonCell";
const SRC_GABARIT: &str = "ActionsListWidget";
const SRC_RANGEE: &str = "GenericActionButtonWidget";
const SRC_INDEX: &str = "PortalNewsTimedTile_6x4";
const VF_INDEX: &str = "21ee6b430323a494099e32901c5497cb"; // BindListItemUsingIndexToDestination
const TYPE_ENTREE: i64 = 2000040018; // une entrée d'action (item du gabarit de FM)
const PARENT: &str = "uipickerconsignes";

pub fn nom_cellule() -> String {
    format!("{PREFIXE}-v{VERSION}")
}

fn nom_gabarit() -> String {
    format!("{PREFIXE}Gabarit-v{VERSION}")
}

fn octets_value(b: Vec<u8>) -> Value {
    Value::List(b.into_iter().map(|x| Value::Int(x as i64)).collect())
}

fn args_de(f: &Value) -> Result<Vec<Vec<u8>>> {
    let b = crate::uiargs::argument_bytes(f).ok_or_else(|| Error("fonction visuelle sans arguments".into()))?;
    parse_args(&b)
}

fn poser_args(f: &mut Value, args: &[Vec<u8>]) -> Result<()> {
    let var = f
        .get_mut("m_inputs")
        .and_then(|i| i.get_mut("m_variable"))
        .ok_or_else(|| Error("fonction visuelle sans m_inputs".into()))?;
    var.set("m_argumentBytes", octets_value(build_args(args)));
    Ok(())
}

/// argument `a` (type + valeur) avec une autre valeur
fn avec_valeur(a: &[u8], val: &[u8]) -> Result<Vec<u8>> {
    let (_, j) = crate::uiargs::arg_type(a)?;
    let mut out = a[..j].to_vec();
    out.extend_from_slice(val);
    Ok(out)
}

fn enfant(m: &Modele, r: i64, ty: &str, nom: Option<&str>) -> Option<i64> {
    m.enfants(r).into_iter().find(|k| typ(m, *k) == ty && nom.map_or(true, |n| m.nom(*k) == n))
}

fn vider(m: &mut Modele, r: i64) {
    for k in m.enfants(r) {
        m.retirer(k);
    }
}

fn nommer(m: &mut Modele, r: i64, nom: &str) {
    if let Some(sd) = m.sd_mut(r) {
        sd.set("name", Value::from(nom));
        sd.set("name_UxmlAttributeFlags", Value::Int(1));
    }
}

/// élément de FM recopié (classes et styles gardés), sans ses enfants sauf `garder`
fn copier(t: &mut Modele, f: &mut Feuille, s: &(Modele, Feuille), r: i64, parent: i64, nom: &str, garder: bool) -> Result<i64> {
    let n = t.cloner_externe(&s.0, r, parent, None)?;
    if !garder {
        vider(t, n);
    }
    f.copier_de(&s.1, t, n)?;
    nommer(t, n, nom);
    Ok(n)
}

fn source(ateliers: &[Atelier], n: &str) -> Result<(Modele, Feuille)> {
    cellule::source(ateliers, n)?.ok_or_else(|| Error(format!("{n} introuvable")))
}

// ---------- le gabarit : le bouton de FM du choix n° CHOIX ----------

fn construire_gabarit(t: &mut Modele, f: &mut Feuille, ateliers: &[Atelier]) -> Result<()> {
    let s = source(ateliers, SRC_GABARIT)?;
    let n = source(ateliers, SRC_INDEX)?;
    let m = &s.0;
    let att = m.racine().and_then(|r| enfant(m, r, "BindingExpect", None));
    let valide = att.and_then(|a| enfant(m, a, "SIVisible", Some("ActionValid")));
    let switch = valide.and_then(|v| enfant(m, v, "BindableSwitchElement", Some("ShowAllSwitch")));
    let premier = switch.and_then(|w| enfant(m, w, "BindingSetter", Some("FirstRemapper")));
    let bouton = premier.and_then(|p| m.enfants(p).into_iter().find(|k| !m.template_alias(*k).is_empty()));
    let pris = n.0.parcours(None).into_iter().find(|r| {
        typ(&n.0, *r) == "BindingSetter"
            && n.0.sd(*r).and_then(|sd| sd.get("BindFunction")).and_then(Value::as_list).is_some_and(|l| {
                l.iter().any(|x| x.get("m_target").and_then(|g| g.get("m_guid")).and_then(Value::as_str) == Some(VF_INDEX))
            })
    });
    let (Some(att), Some(valide), Some(premier), Some(bouton), Some(pris)) = (att, valide, premier, bouton, pris) else {
        return Err(Error(format!("{SRC_GABARIT} / {SRC_INDEX} : structure FM inattendue")));
    };
    let racine = t.racine().ok_or_else(|| Error(format!("{GABARIT} sans racine")))?;
    vider(t, racine);
    let ng = nom_gabarit();
    let a = copier(t, f, &s, att, racine, &ng, false)?;
    let v = copier(t, f, &s, valide, a, &format!("{ng}-valide"), false)?;
    // 1re entrée de l'action -> PARENT
    let p = copier(t, f, &s, premier, v, &format!("{ng}-premier"), false)?;
    {
        let sd = t.sd_mut(p).ok_or_else(|| Error("FirstRemapper sans données".into()))?;
        if let Some(var) = sd.get_mut("ReferenceVariables").and_then(Value::as_list_mut).and_then(|l| l.first_mut()) {
            var.set("m_name", Value::from(PARENT));
        }
        let fonc = sd
            .get_mut("BindFunction")
            .and_then(Value::as_list_mut)
            .and_then(|l| l.first_mut())
            .ok_or_else(|| Error("FirstRemapper sans fonction".into()))?;
        let mut args = args_de(fonc)?;
        if args.len() < 2 || crate::uiargs::arg_string(&args[1]).as_deref() != Some("item") {
            return Err(Error(format!("{SRC_GABARIT} : FirstRemapper a changé de forme (destination « item »)")));
        }
        args[1] = crate::uiargs::with_string(&args[1], PARENT)?;
        poser_args(fonc, &args)?;
    }
    // son choix n° CHOIX -> item
    let c = copier(t, f, &n, pris, p, &format!("{ng}-choix"), false)?;
    {
        let sd = t.sd_mut(c).ok_or_else(|| Error("BindingSetter sans données".into()))?;
        let mut var = Value::map();
        let mut ty = Value::map();
        ty.set("id", Value::Int(TYPE_ENTREE));
        var.set("m_type", ty);
        var.set("m_initToNull", Value::Int(1));
        var.set("m_name", Value::from("item"));
        sd.set("ReferenceVariables", Value::List(vec![var]));
        sd.set("ValueVariables", Value::List(vec![]));
        let mut fonc = sd
            .get("BindFunction")
            .and_then(Value::as_list)
            .and_then(|l| {
                l.iter().find(|x| x.get("m_target").and_then(|g| g.get("m_guid")).and_then(Value::as_str) == Some(VF_INDEX))
            })
            .cloned()
            .ok_or_else(|| Error("fonction n° N introuvable".into()))?;
        let mut args = args_de(&fonc)?;
        if args.len() < 3 {
            return Err(Error(format!("{SRC_INDEX} : fonction n° N a changé de forme")));
        }
        args[0] = crate::uiargs::with_string(&args[0], &format!("{PARENT}.ChildList"))?;
        args[1] = crate::uiargs::with_string(&args[1], "item")?;
        args[2] = avec_valeur(&args[2], &CHOIX.to_le_bytes())?;
        poser_args(&mut fonc, &args)?;
        sd.set("BindFunction", Value::List(vec![fonc]));
    }
    // le bouton de FM (GenericActionButtonWidget)
    copier(t, f, &s, bouton, c, &format!("{ng}-bouton"), true)?;
    t.copier_usings(&s.0, bouton);
    Ok(())
}

// ---------- la cellule : FMActionButton de FM avec notre gabarit ----------

fn construire_cellule(t: &mut Modele, f: &mut Feuille, ateliers: &[Atelier]) -> Result<()> {
    let s = source(ateliers, SRC_CELLULE)?;
    let r = source(ateliers, SRC_RANGEE)?;
    let att = s.0.racine().and_then(|x| enfant(&s.0, x, "BindingExpect", None));
    let bouton = att.and_then(|a| enfant(&s.0, a, "FMActionButton", None));
    let ve = r.0.parcours(None).into_iter().find(|x| typ(&r.0, *x) == "VisualElement");
    let (Some(att), Some(bouton), Some(ve)) = (att, bouton, ve) else {
        return Err(Error(format!("{SRC_CELLULE} / {SRC_RANGEE} : structure FM inattendue")));
    };
    let racine = t.racine().ok_or_else(|| Error(format!("{CELLULE} sans racine")))?;
    vider(t, racine);
    let nc = nom_cellule();
    let a = copier(t, f, &s, att, racine, &nc, false)?;
    let rangee = copier(t, f, &r, ve, a, &format!("{nc}-rangee"), false)?;
    t.set_classes(rangee, vec!["row-direction-normal".into(), "align-items-center".into()]);
    if let Some(e) = t.elem_mut(rangee) {
        e.set("m_RuleIndex", Value::Int(-1));
    }
    let b = copier(t, f, &s, bouton, rangee, &format!("{nc}-bouton"), false)?;
    if let Some(sd) = t.sd_mut(b) {
        let mut g = Value::map();
        g.set("m_AssetGUID", Value::from(GUID_GABARIT));
        g.set("m_SubObjectName", Value::from(""));
        g.set("m_SubObjectType", Value::from(""));
        for (k, v) in [
            ("ActionId", Value::Int(ACTION)),
            ("ShowOnlyFirstButton", Value::Int(0)),
            ("GrowToWidth", Value::Int(0)),
            ("ActionsListWidget", g),
        ] {
            sd.set(k, v);
            sd.set(&format!("{k}_UxmlAttributeFlags"), Value::Int(1));
        }
    }
    // la cellule de FM cache le texte (pouce seul) : ici le texte de FM
    let classes: Vec<String> = t.classes(b).into_iter().filter(|c| c != "hide-action-text").collect();
    t.set_classes(b, classes);
    Ok(())
}

fn sale(noms: &[String]) -> bool {
    noms.iter().any(|n| n.starts_with(PREFIXE))
}

fn a_nous(noms: &[String]) -> bool {
    noms.iter().any(|n| n.starts_with(PREFIXE) || n.starts_with(PREFIXE_ESSAI))
}

/// Gabarit puis cellule (depuis leurs originaux) ; issues (gabarit, cellule).
pub fn modeles_appliquer(ateliers: &mut [Atelier], originaux: &[Option<Atelier>]) -> Result<(Issue, Issue)> {
    let (ng, nc) = (nom_gabarit(), nom_cellule());
    let g = cellule::reecrire(ateliers, originaux, GABARIT, &|n| n.iter().any(|x| *x == ng), &sale, &construire_gabarit)?;
    if !g.ok() {
        return Ok((g, Issue::Introuvable));
    }
    let c = cellule::reecrire(ateliers, originaux, CELLULE, &|n| n.iter().any(|x| *x == nc), &sale, &construire_cellule)?;
    Ok((g, c))
}

/// Cellule et gabarit remis d'origine (aussi ceux de l'essai) ; messages.
pub fn modeles_retirer(ateliers: &mut [Atelier], originaux: &[Option<Atelier>]) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for m in [CELLULE, GABARIT] {
        if let Some(x) = cellule::remettre(ateliers, originaux, m, &a_nous)? {
            out.push(x);
        }
    }
    Ok(out)
}

// ---------- colonne (ui-tablefactories) et vue (ui-tableviews) ----------

fn poser_si_change(a: &mut Atelier, pid: i64, tt: Value) -> Result<bool> {
    if a.octets_pour(pid, &tt)? == a.octets_pour(pid, &a.lire(pid)?)? {
        return Ok(false);
    }
    a.poser(pid, tt);
    Ok(true)
}

fn est_nous(v: &Value, cle: &str) -> bool {
    v.get(cle).and_then(Value::as_str) == Some(COLONNE)
}

/// Notre colonne dans PlayerTableFactory (ou retirée) ; vrai si changé.
pub fn fabrique_appliquer(a: &mut Atelier, retirer: bool) -> Result<bool> {
    let Some(pid) = a.noms().into_iter().find(|(_, n)| n == FABRIQUE).map(|(p, _)| p) else {
        return Ok(false);
    };
    let mut tt = a.lire(pid)?;
    let Some(rows) = tt.get("m_rowData").and_then(Value::as_list) else { return Ok(false) };
    let mut voulu: Vec<Value> = rows.iter().filter(|r| !est_nous(r, "m_id")).cloned().collect();
    if !retirer {
        let Some(mut r) = rows.iter().find(|r| r.get("m_id").and_then(Value::as_str) == Some(COLONNE_SOURCE)).cloned() else {
            return Err(Error(format!("{FABRIQUE} : colonne {COLONNE_SOURCE} introuvable")));
        };
        r.set("m_id", Value::from(COLONNE));
        if let Some(u) = r.get_mut("m_uxmlRef") {
            u.set("m_AssetGUID", Value::from(GUID_CELLULE));
        }
        let mut sans = Value::map();
        sans.set("GameID", Value::Int(0));
        r.set("m_translationID", sans);
        voulu.push(r);
    }
    tt.set("m_rowData", Value::List(voulu));
    poser_si_change(a, pid, tt)
}

/// Notre colonne au bout de la vue des sélections (ou retirée) ; vrai si changé.
pub fn vue_appliquer(a: &mut Atelier, retirer: bool) -> Result<bool> {
    let Some(pid) = a.noms().into_iter().find(|(_, n)| n == VUE).map(|(p, _)| p) else {
        return Err(Error(format!("{VUE} introuvable")));
    };
    let mut tt = a.lire(pid)?;
    let cfg = tt
        .get_mut("m_tableView")
        .and_then(|v| v.get_mut("m_tableConfig"))
        .and_then(Value::as_list_mut)
        .ok_or_else(|| Error(format!("{VUE} sans m_tableConfig")))?;
    cfg.retain(|c| !est_nous(c, "m_columnID"));
    if !retirer {
        let mut c = cfg.last().cloned().ok_or_else(|| Error(format!("{VUE} vide")))?;
        c.set("m_columnID", Value::from(COLONNE));
        if let Some(m) = c.get_mut("m_columnMetadata") {
            m.set("m_widthOverride", Value::Float(LARGEUR));
            m.set("m_minWidthOverride", Value::Float(LARGEUR_MIN));
            let mut sans = Value::map();
            sans.set("GameID", Value::Int(0));
            m.set("m_titleTranslationIdOverride", sans);
            m.set("m_sortingDisabled", Value::Int(1));
        }
        cfg.push(c);
    }
    poser_si_change(a, pid, tt)
}
