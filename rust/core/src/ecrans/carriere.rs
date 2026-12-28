//! Stats carrière d'un joueur : le tableau du haut (une ligne par saison) reçoit les stats que FM ne montre que dans le détail
//! de la saison cliquée, championnat seul (essai_saisons_data v3, gardé par le joueur le 2026-12-28).
//! Colonnes `uipicker-saison-*` de CareerStatsTableFactory = celles du détail de FM (titre, cellule, largeur). Un tableau qui
//! cite une colonne absente peut planter : la fabrique refaite sans nous = reposer (SUIVANTS de catalogue.py).

use super::*;

const MODELE: &str = "CareerStatsBlock";
const CIBLE: &str = "CareerStatsTableFactory";
const SOURCE: &str = "CareerStatsSeasonStatsTableFactory";
const PREFIXE: &str = "uipicker-saison-";
const CLASSE_P: &str = "uipicker-saisons-data-";
const CLASSE: &str = "uipicker-saisons-data-v3";
/// la note reste la dernière colonne
const AVANT: &str = "average-rating";
const JOUEUR: [&str; 8] =
    ["shots-on-target-percentage", "dribbles-per-90", "tackles-per-90", "yellow", "red", "pass-percentage", "fouls", "fouls-against"];
const GARDIEN: [&str; 7] = ["conceded", "conceded-per-90", "yellow", "red", "pass-percentage", "fouls", "fouls-against"];
const TABLEAUX: [(&str, &[&str]); 2] = [("StreamedTable-NotGoalkeeper", &JOUEUR), ("StreamedTable-Goalkeeper", &GARDIEN)];

/// noms des colonnes d'une liste de FM : nombre, puis 1 + longueur + nom
fn lire_liste(b: &[u8]) -> Option<Vec<String>> {
    let mut i = 1;
    let mut noms = Vec::new();
    for _ in 0..*b.first()? {
        let n = *b.get(i + 1)? as usize;
        noms.push(String::from_utf8(b.get(i + 2..i + 2 + n)?.to_vec()).ok()?);
        i += 2 + n;
    }
    (i == b.len()).then_some(noms)
}

fn ecrire_liste(noms: &[String]) -> Vec<u8> {
    let mut b = vec![noms.len() as u8];
    for n in noms {
        b.extend([1, n.len() as u8]);
        b.extend(n.as_bytes());
    }
    b
}

/// liste de FM + nos colonnes avant la note
fn voulue(noms: &[String], ajouts: &[&str]) -> Option<Vec<String>> {
    let mut l: Vec<String> = noms.iter().filter(|n| !n.starts_with(PREFIXE)).cloned().collect();
    let i = l.iter().position(|n| n == AVANT)?;
    l.splice(i..i, ajouts.iter().map(|a| format!("{PREFIXE}{a}")));
    Some(l)
}

fn bloc(c: &Contexte, ajouter: bool) -> Result<Pose> {
    let mut o = c.actuel(MODELE)?;
    let mut change = false;
    for (nom, colonnes) in TABLEAUX {
        let illisible = || Error("liste de colonnes de Stats carrière illisible (mise à jour de FM ?)".into());
        let r = premier(&o.t, None, |r| o.t.nom(r) == nom).ok_or_else(|| absent(nom))?;
        let mut args = arguments_de(o.t.sd(r).and_then(|d| d.get("InitFunction")).ok_or_else(|| absent(nom))?)?;
        let a = args.first_mut().ok_or_else(illisible)?;
        let (_, j) = arg_type(a)?;
        let noms = lire_liste(&a[j..]).ok_or_else(illisible)?;
        let veut = voulue(&noms, if ajouter { colonnes } else { &[] }).ok_or_else(illisible)?;
        let mut classes: Vec<String> = o.t.classes(r).into_iter().filter(|x| !x.starts_with(CLASSE_P)).collect();
        if ajouter {
            classes.push(CLASSE.into());
        }
        if veut == noms && classes == o.t.classes(r) {
            continue;
        }
        a.truncate(j);
        a.extend(ecrire_liste(&veut));
        if let Some(f) = o.t.sd_mut(r).and_then(|d| d.get_mut("InitFunction")) {
            poser_arguments(f, &args);
        }
        o.t.set_classes(r, classes);
        change = true;
    }
    if !change {
        return Ok((true, vec![], vec![]));
    }
    let msg = if ajouter { "Stats carrière : stats en plus, saison par saison" } else { "Stats carrière : tableau de FM remis" };
    Ok((true, vec![msg.into()], ecrire(o, None)?))
}

/// copie d'une colonne du détail de FM, championnat seul
fn colonne(source: &Value, stat: &str) -> Value {
    let mut c = source.clone();
    c.set("m_id", Value::from(format!("{PREFIXE}{stat}").as_str()));
    let changer = |b: &mut Value| {
        let p = txt(b, "m_path");
        let fin = p.split_once('.').map_or(p.as_str(), |x| x.1);
        b.set("m_path", Value::from(format!("binding.seasonstatleagueonly.{fin}").as_str()));
    };
    if let Some(b) = c.get_mut("m_sortBinding") {
        changer(b);
    }
    for v in c.get_mut("m_valueBindings").and_then(Value::as_list_mut).into_iter().flatten() {
        if let Some(b) = v.get_mut("to") {
            changer(b);
        }
    }
    c
}

fn fabrique(a: &mut [Atelier], _origine: &[Option<Atelier>], retirer: bool, _classique: bool) -> Result<Vec<String>> {
    let a = &mut a[0];
    let (pid, mut cible) = super::data_equipe::objet(a, CIBLE)?;
    let (_, source) = super::data_equipe::objet(a, SOURCE)?;
    let lignes = |v: &Value| v.get("m_rowData").and_then(Value::as_list).map(<[Value]>::to_vec).unwrap_or_default();
    let (avant, modeles) = (lignes(&cible), lignes(&source));
    let mut l: Vec<Value> = avant.iter().filter(|c| !txt(c, "m_id").starts_with(PREFIXE)).cloned().collect();
    if !retirer {
        for stat in JOUEUR.iter().chain(GARDIEN.iter().filter(|g| !JOUEUR.contains(g))) {
            l.push(colonne(modeles.iter().find(|c| txt(c, "m_id") == *stat).ok_or_else(|| absent(stat))?, stat));
        }
    }
    if l == avant {
        return Ok(vec![]);
    }
    cible.set("m_rowData", Value::List(l));
    a.poser(pid, cible);
    Ok(vec!["Stats carrière : colonnes".into()])
}

pub const ECRAN: Ecran = Ecran {
    nom: "carriere_data",
    parent: None,
    appliquer: |c| bloc(c, true),
    retirer: |c, _| bloc(c, false),
    bundles: &["ui-tablefactories_assets_all.bundle"],
    autres: Some(fabrique),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colonnes_avant_la_note() {
        let l = vec!["year".to_string(), AVANT.to_string()];
        assert_eq!(lire_liste(&ecrire_liste(&l)), Some(l.clone()));
        let v = voulue(&l, &["yellow"]).unwrap();
        assert_eq!(v, ["year", "uipicker-saison-yellow", AVANT]);
        assert_eq!(voulue(&v, &[]), Some(l));
        assert_eq!(lire_liste(&[2, 1, 4, b'y']), None);
    }
}
