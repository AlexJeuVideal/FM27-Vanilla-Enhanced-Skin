//! La grille de tuiles du rapport de match (ui-tileslayouts) : disposition de départ, choix du ⌄, nos 5 tuiles.
//! Écrit : 5 descriptions citées par rien, les 2 listes de choix de la page, ses compositions, et 2 ensembles + 2 compositions
//! cités par rien pour l'affichage Moyen.

use super::dynamique::{pid_de, poser_si, xy};
use super::*;

pub const BUNDLES: &[&str] = &[crate::outils::DYNAMIQUE_BUNDLE];
/// Nom des compositions : à augmenter SEULEMENT si PLACES change (FM garde la disposition du joueur sous ce nom)
const DISPOSITION: i64 = 7;

pub(super) const DOMICILE: &str = "UIPickerRapportDomicile";
pub(super) const EXTERIEUR: &str = "UIPickerRapportExterieur";
pub(super) const ANALYSTE: &str = "UIPickerRapportAnalyste";
pub(super) const STATS: &str = "UIPickerRapportStats";
pub(super) const EVENEMENTS: &str = "UIPickerRapportEvenements";

pub(super) struct Tuile {
    pub id: &'static str,
    /// description et modèle libres, guid du modèle
    description: &'static str,
    pub modele: &'static str,
    guid: &'static str,
    tailles: &'static [(i64, i64)],
    /// tuile de FM dont on reprend les données
    donnees: &'static str,
}
const GRANDES: &[(i64, i64)] = &[(5, 8), (7, 8), (4, 8), (4, 6), (6, 6), (6, 8), (8, 6), (8, 8)];
pub(super) const TUILES: [Tuile; 5] = [
    Tuile { id: DOMICILE, description: "PlayerReportCompareOtherTileDescription", modele: "FMMenuOptionDropDownRow", guid: "7647aeb8c6a3e114bbcf5c420834a1b1", tailles: GRANDES, donnees: "HomeTeamFormationAdaptive" },
    Tuile { id: EXTERIEUR, description: "ClubScreenControlPanelBarBlockDescription", modele: "NationNameDropdownRow", guid: "90e2d7e8d1820b8419a4981ab5634c8e", tailles: GRANDES, donnees: "AwayTeamFormationAdaptive" },
    Tuile { id: ANALYSTE, description: "ManagerPresetsRadioGroupBlockDescription", modele: "ManagerValueDropdownRow", guid: "c593c1a81b087ae43bd05d58c05934a4", tailles: &[(2, 2), (3, 2), (4, 2), (4, 4)], donnees: "HomeTeamFormationAdaptive" },
    Tuile { id: STATS, description: "ManagerPresetsGridSelectorBlockDescription", modele: "DropdownWithIconAndArrow", guid: "8b44aab9818e1dc49be428978b35e6d8", tailles: &[(2, 6), (2, 8), (3, 6), (3, 8), (4, 6), (4, 8)], donnees: "HomeTeamFormationAdaptive" },
    Tuile { id: EVENEMENTS, description: "ExternalNewsTileDescription", modele: "LoadGameSavefileOptionDropDownRow", guid: "5ef5f9e21fbd95a42ac116e763278893", tailles: &[(4, 2), (4, 4), (4, 6)], donnees: "HomeTeamFormationAdaptive" },
];

/// titres dans le ⌄
pub(super) fn titres(tx: &dyn Fn(&str, &str) -> String) -> [(&'static str, String); 5] {
    [
        (DOMICILE, tx("Tactique et cartes (domicile)", "Tactics and maps (home)")),
        (EXTERIEUR, tx("Tactique et cartes (extérieur)", "Tactics and maps (away)")),
        (ANALYSTE, tx("Avis de l'analyste", "Analyst's view")),
        (STATS, tx("Stats du match (étroites)", "Match stats (narrow)")),
        (EVENEMENTS, tx("Événements (liste)", "Events (list)")),
    ]
}

pub(super) fn titre_variable(id: &str) -> String {
    id.to_lowercase() + "titre"
}

/// tuiles de FM qui marchent avec un match joué, absentes de la liste de cette page : ID -> données demandées
const EN_PLUS: [(&str, &[&str]); 4] = [
    ("MatchReport", &["isonmainscreen", "fixture"]),
    ("PreviousMeetings", &["isonmainscreen", "fixture"]),
    ("DataHubPostMatch", &["isonmainscreen", "team", "fixture"]),
    ("TopPerformers", &["isonmainscreen", "match", "fixture", "team", "ishometeam"]),
];
/// autre match, match du joueur
const ENSEMBLES: [&str; 2] = ["PastMatchTeamReportGridCompositionSet", "PastMatchTeamReportHumanGridCompositionSet"];
/// affichage Moyen : (ensemble, composition), copiés de ceux de la page
pub(super) const JEUX_MOYEN: [(&str, &str); 2] = [
    ("AgentChatCardGridCompositionSet", "AgentChatCardGridComposition"),
    ("TransferRoomResponsesCardGridCompositionSet", "TransferRoomResponsesCardGridComposition"),
];

/// (tuile, x, y, largeur, hauteur, largeur maxi, hauteur maxi). FM répartit les colonnes en trop au prorata de (maxi - mini)
/// puis arrondit : symétrique seulement si tout est au mini ou au maxi.
type Place = (&'static str, i64, i64, i64, i64, i64, i64);
const STATS_FM: &str = "MatchStatsStandAlone";
/// à la place de l'analyste quand le joueur n'a pas joué ce match (en Grand : stats plus hautes)
const REMPLACANTE: &str = "PreviousMeetings";
const GRANDE: i64 = 3;
const MOYEN: i64 = 0;

/// équipe | événements, domination, frappes | stats, analyste | meilleurs, xG, frappes | équipe ; largeurs (mini, maxi)
fn colonnes((e, em): (i64, i64), (c, cm): (i64, i64), (s, sm): (i64, i64)) -> Vec<Place> {
    let droite = e + c + s;
    vec![
        (DOMICILE, 0, 0, e, 8, em, 100),
        (EVENEMENTS, e, 0, c, 2, cm, 4),
        ("MatchMomentum", e, 2, c, 4, cm, 6),
        ("HomeTeamShotMapTileDescription", e, 6, c, 2, cm, 2),
        (STATS, e + c, 0, s, 6, sm, 100),
        (ANALYSTE, e + c, 6, s, 2, sm, 2),
        ("TopPerformers", droite, 0, c, 2, cm, 4),
        ("xGStory", droite, 2, c, 4, cm, 6),
        ("AwayTeamShotMapTileDescription", droite, 6, c, 2, cm, 2),
        (EXTERIEUR, droite + c, 0, e, 8, em, 100),
    ]
}

/// taille de fenêtre de FM : 3 grande, 2 moyenne, 1 petite ; MOYEN = grande fenêtre en affichage Moyen (25 colonnes pile)
fn places(taille: i64, humain: bool) -> Vec<Place> {
    let mut l = match taille {
        GRANDE => colonnes((5, 8), (4, 5), (3, 4)),
        MOYEN => colonnes((7, 7), (4, 4), (3, 3)),
        2 => vec![
            (DOMICILE, 0, 0, 4, 6, 8, 100),
            (STATS_FM, 4, 0, 4, 4, 4, 100),
            (ANALYSTE, 4, 4, 4, 2, 4, 2),
            ("MatchEvents", 8, 0, 4, 2, 4, 4),
            ("TopPerformers", 8, 2, 4, 2, 4, 2),
            ("xGStory", 8, 4, 4, 2, 4, 4),
            (EXTERIEUR, 12, 0, 4, 6, 8, 100),
        ],
        _ => vec![
            (DOMICILE, 0, 0, 4, 6, 8, 100),
            (STATS_FM, 4, 0, 4, 4, 4, 100),
            ("xGStory", 4, 4, 4, 2, 4, 4),
            (EXTERIEUR, 8, 0, 4, 6, 8, 100),
        ],
    };
    if !humain {
        if [GRANDE, MOYEN].contains(&taille) {
            l.retain(|p| p.0 != ANALYSTE);
        }
        for p in l.iter_mut() {
            if p.0 == ANALYSTE {
                p.0 = REMPLACANTE;
            } else if p.0 == STATS {
                p.4 = 8;
            }
        }
    }
    l
}

/// données que la grille passe à nos tuiles et aux tuiles ajoutées, condition et titre (vides, comme les autres)
pub(super) fn donnees(jeux: &mut [Value]) -> Result<()> {
    let quoi = || absent("grilles de la page");
    if jeux.len() != ENSEMBLES.len() {
        return Err(quoi());
    }
    let nom = |e: &Value| va(e, &["DescriptionAndMapping", "DescriptionName"]).and_then(Value::as_str).unwrap_or("").to_string();
    for j in jeux {
        let l = j.get_mut("m_gridCompositionSetBindings").ok_or_else(quoi)?;
        let lire = |k: &str| l.get(k).and_then(Value::as_list).map(<[Value]>::to_vec).ok_or_else(quoi);
        let (mut valeurs, mut vues, mut noms) = (lire("m_gridElementBindingData")?, lire("m_gridElementVisiblityFunctions")?, lire("m_displayNameBindingMethods")?);
        let chemin = |e: &Value| va(e, &["BindingPath", "m_path"]).and_then(Value::as_str).unwrap_or("").to_string();
        let vide = valeurs.iter().find(|e| nom(e) == "MatchEvents" && chemin(e).is_empty()).cloned().ok_or_else(quoi)?;
        let vue = vues.iter().find(|v| txt(v, "m_itemA") == "MatchEvents").cloned().ok_or_else(quoi)?;
        let titre = noms.iter().find(|n| va(n, &["m_itemA", "DescriptionName"]).and_then(Value::as_str) == Some("MatchEvents")).cloned().ok_or_else(quoi)?;
        let mut voulu: Vec<(&str, Vec<(String, String)>)> = Vec::new();
        for t in &TUILES {
            let mapping = |e: &Value| va(e, &["DescriptionAndMapping", "MappingName"]).and_then(Value::as_str).unwrap_or("").to_string();
            let mut d: Vec<_> = valeurs.iter().filter(|e| nom(e) == t.donnees).map(|e| (mapping(e), chemin(e))).collect();
            d.push(("isonmainscreen".into(), String::new()));
            voulu.push((t.id, d));
        }
        voulu.extend(EN_PLUS.map(|(id, d)| (id, d.iter().map(|x| (x.to_string(), String::new())).collect())));
        for (id, liste) in voulu {
            if valeurs.iter().any(|e| nom(e) == id) {
                continue;
            }
            if liste.len() < 2 {
                return Err(absent(format!("données de {id}")));
            }
            for (d, c) in liste {
                let cle = mapv(vec![("DescriptionName", Value::from(id)), ("MappingName", Value::from(d.as_str())), ("MappingReferenceID", Value::Int(0))]);
                let mut e = vide.clone();
                e.set("DescriptionAndMapping", cle.clone());
                e.set("BindingPath", mapv(vec![("m_path", Value::from(c.as_str()))]));
                valeurs.push(e);
                let mut n = titre.clone();
                n.set("m_itemA", cle);
                noms.push(n);
            }
            let mut v = vue.clone();
            v.set("m_itemA", Value::from(id));
            vues.push(v);
        }
        l.set("m_gridElementBindingData", Value::List(valeurs));
        l.set("m_gridElementVisiblityFunctions", Value::List(vues));
        l.set("m_displayNameBindingMethods", Value::List(noms));
    }
    Ok(())
}

const CONFIGS: &str = "<Configurations>k__BackingField";
const ID: &str = "<ID>k__BackingField";
const CHOIX: &str = "m_gridElementDescriptions";

fn reference(pid: i64) -> Value {
    mapv(vec![("m_FileID", Value::Int(0)), ("m_PathID", Value::Int(pid))])
}

/// objets de la grille, relus de l'original ; `lus` = ceux que l'on écrit
struct Grille<'a> {
    o: &'a Atelier,
    lus: HashMap<i64, Value>,
    par_id: HashMap<String, i64>,
}

impl Grille<'_> {
    fn pid(&self, nom: &str) -> Result<i64> {
        self.o.par_nom(nom).ok_or_else(|| absent(nom))
    }

    fn lu(&mut self, pid: i64) -> Result<&mut Value> {
        if let std::collections::hash_map::Entry::Vacant(e) = self.lus.entry(pid) {
            e.insert(self.o.lire(pid)?);
        }
        self.lus.get_mut(&pid).ok_or_else(|| absent("grille"))
    }

    /// une place de la grille : une seule description = ⌄ avec tous les choix
    fn composant(&self, modele: &Value, (id, x, y, l, h, lmax, hmax): Place) -> Result<Value> {
        let pid = *self.par_id.get(id).ok_or_else(|| absent(id))?;
        let tt = self.lus.get(&pid).cloned().map_or_else(|| self.o.lire(pid), Ok)?;
        let taille = |c: &Value, k: &str| va(c, &["Size", k]).and_then(Value::as_i64);
        let conf = tt.get(CONFIGS).and_then(Value::as_list).unwrap_or(&[]).iter().find(|c| (taille(c, "x"), taille(c, "y")) == (Some(l), Some(h)));
        let conf = conf.cloned().ok_or_else(|| absent(format!("{id} en {l} x {h}")))?;
        let mut c = modele.clone();
        c.set("m_elementID", Value::from(id));
        c.set("m_configDescriptions", Value::List(vec![reference(pid)]));
        c.set("m_gridElementConfigs", Value::List(vec![conf]));
        c.set("m_location", mapv(vec![("x", Value::Int(x)), ("y", Value::Int(y)), ("width", Value::Int(l)), ("height", Value::Int(h))]));
        c.set("m_minSize", xy(l, h));
        c.set("m_maxSize", xy(lmax, hmax));
        c.set("m_features", Value::Int(0));
        c.set("m_isOptional", Value::Int(0));
        Ok(c)
    }

    fn composants(&self, modele: &Value, taille: i64, humain: bool) -> Result<Value> {
        Ok(Value::List(places(taille, humain).into_iter().map(|p| self.composant(modele, p)).collect::<Result<_>>()?))
    }

    fn choix(&self, ens: &Value) -> Result<i64> {
        ens.get("m_availableGridElements").and_then(pid_de).ok_or_else(|| absent("liste des tuiles"))
    }

    fn description(&mut self, t: &Tuile, modele: &Value) -> Result<()> {
        let pid = self.pid(t.description)?;
        let conf = modele.get(CONFIGS).and_then(Value::as_list).and_then(|l| l.first()).ok_or_else(|| absent("configuration de tuile"))?;
        let configs = t.tailles.iter().map(|&(x, y)| {
            let mut c = conf.clone();
            c.set("Description", reference(pid));
            c.set("Size", xy(x, y));
            c.set("Type", Value::Int(0));
            poser(&mut c, &["AssetRef", "m_AssetGUID"], Value::from(t.guid));
            c
        });
        let configs = Value::List(configs.collect());
        let d = self.lu(pid)?;
        for (k, v) in modele.as_map().into_iter().flatten() {
            if !["m_GameObject", "m_Enabled", "m_Script", "m_Name"].contains(&k.as_str()) {
                d.set(k, v.clone());
            }
        }
        d.set("<Name>k__BackingField", Value::from(t.id));
        d.set(ID, Value::from(t.id));
        d.set("<DisplayName>k__BackingField", mapv(vec![("GameID", Value::Int(0))]));
        d.set("m_translationType", Value::Int(2)); // titre lu dans un chemin
        d.set("m_directTitlePath", mapv(vec![("m_path", Value::from(titre_variable(t.id).as_str()))]));
        d.set(CONFIGS, configs);
        self.par_id.insert(t.id.into(), pid);
        Ok(())
    }

    fn compositions(ens: &Value) -> Vec<(i64, Vec<Value>)> {
        let l = va(ens, &["m_gridBreakpointCompositionData", "m_values"]).and_then(Value::as_list).unwrap_or(&[]);
        l.iter().map(|v| (v.get("m_key").and_then(Value::as_i64).unwrap_or(0), v.get("m_value").and_then(Value::as_list).unwrap_or(&[]).to_vec())).collect()
    }

    fn construire(&mut self) -> Result<()> {
        let modele = self.o.lire(self.pid("MatchEventsTileDescription")?)?;
        for t in &TUILES {
            self.description(t, &modele)?;
        }
        // d'abord les tuiles de la liste de la page : FM a d'autres descriptions du même ID (Data Hub)
        let mut connues = Vec::new();
        for e in ENSEMBLES {
            let choix = self.choix(&self.o.lire(self.pid(e)?)?)?;
            connues.extend(self.lu(choix)?.get(CHOIX).and_then(Value::as_list).unwrap_or(&[]).iter().filter_map(pid_de));
        }
        for (id, _) in EN_PLUS {
            connues.push(self.pid(&format!("{id}TileDescription"))?);
        }
        for p in connues {
            let id = txt(&self.o.lire(p)?, ID);
            self.par_id.entry(id).or_insert(p);
        }
        for (i, e) in ENSEMBLES.into_iter().enumerate() {
            self.ensemble(e, JEUX_MOYEN[i], i == 1)?;
        }
        Ok(())
    }

    fn ensemble(&mut self, e: &str, (nom, compo): (&str, &str), humain: bool) -> Result<()> {
        let quoi = || absent(format!("{e} : compositions"));
        let mut ens = self.o.lire(self.pid(e)?)?;
        let choix = self.choix(&ens)?;
        for id in TUILES.iter().map(|t| t.id).chain(EN_PLUS.map(|x| x.0)) {
            let r = reference(*self.par_id.get(id).ok_or_else(|| absent(id))?);
            let liste = self.lu(choix)?.get_mut(CHOIX).and_then(Value::as_list_mut).ok_or_else(quoi)?;
            // FM n'écrit l'analyse que pour le joueur
            if (id != ANALYSTE || humain) && !liste.iter().any(|x| pid_de(x) == pid_de(&r)) {
                liste.push(r);
            }
        }
        let mut grande = None;
        for (taille, compos) in Self::compositions(&ens) {
            for c in compos {
                let pid = pid_de(&c).ok_or_else(quoi)?;
                let mut tt = self.o.lire(pid)?;
                let modele = tt.get("m_gridComponents").and_then(Value::as_list).and_then(|l| l.last()).cloned().ok_or_else(quoi)?;
                tt.set("m_layoutMode", Value::Int(0)); // comme la fiche joueur, dont l'étirement est connu
                tt.set("m_axisGrowModeHorizontal", Value::Int(0));
                for (k, v) in tt.get_mut("m_optionalSlices").and_then(Value::as_map_mut).ok_or_else(quoi)?.iter_mut() {
                    if k == "m_contentModeX" {
                        *v = Value::Int(0);
                    } else if k != "m_instantiationOrder" && v.as_list().is_some() {
                        *v = Value::List(vec![]);
                    }
                }
                tt.set("m_gridComponents", self.composants(&modele, taille, humain)?);
                tt.set("m_Name", Value::from(format!("{}-UIPicker{DISPOSITION}", txt(&tt, "m_Name")).as_str()));
                if taille == GRANDE {
                    grande = Some((c.clone(), tt.clone(), modele));
                }
                self.lus.insert(pid, tt);
            }
        }
        // affichage Moyen : le même ensemble, avec sa propre composition pour les grandes fenêtres
        let (mut c, mut tt, modele) = grande.ok_or_else(quoi)?;
        tt.set("m_gridComponents", self.composants(&modele, MOYEN, humain)?);
        tt.set("m_Name", Value::from(format!("{}-Moyen-UIPicker{DISPOSITION}", e.trim_end_matches("Set")).as_str()));
        let pid = self.pid(compo)?;
        c.set("m_PathID", Value::Int(pid));
        for v in va_mut(&mut ens, &["m_gridBreakpointCompositionData", "m_values"]).and_then(Value::as_list_mut).ok_or_else(quoi)? {
            if v.get("m_key").and_then(Value::as_i64) == Some(GRANDE) {
                v.set("m_value", Value::List(vec![c.clone()]));
            }
        }
        ens.set("m_Name", Value::from(nom));
        self.lus.insert(pid, tt);
        self.lus.insert(self.pid(nom)?, ens);
        Ok(())
    }
}

pub fn autres(a: &mut [Atelier], o: &[Option<Atelier>], retirer: bool, _classique: bool) -> Result<Vec<String>> {
    let (a, orig) = (&mut a[0], super::dynamique::origine(o, 0)?);
    let mut g = Grille { o: orig, lus: HashMap::new(), par_id: HashMap::new() };
    g.construire()?;
    let mut n = 0;
    for (pid, tt) in g.lus {
        n += usize::from(poser_si(a, pid, if retirer { orig.lire(pid)? } else { tt })?);
    }
    Ok(match (n, retirer) {
        (0, _) => vec![],
        (_, true) => vec!["Rapport de match : grille de FM remise".into()],
        _ => vec![format!("Rapport de match : grille posée ({n} éléments)")],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// aucune tuile ne se chevauche, les rangées sont pleines, dans toutes les tailles
    #[test]
    fn places_du_rapport() {
        for (taille, large, haut) in [(GRANDE, 21, 8), (MOYEN, 25, 8), (2, 16, 6), (1, 12, 6)] {
            for humain in [true, false] {
                let l = places(taille, humain);
                for (x, y) in (0..large).flat_map(|x| (0..haut).map(move |y| (x, y))) {
                    let n = l.iter().filter(|p| (p.1..p.1 + p.3).contains(&x) && (p.2..p.2 + p.4).contains(&y)).count();
                    assert_eq!(n, 1, "taille {taille}, case {x} {y}");
                }
                assert_eq!(l.iter().map(|p| p.3 * p.4).sum::<i64>(), large * haut);
                assert!(humain || l.iter().all(|p| p.0 != ANALYSTE));
            }
        }
    }
}
