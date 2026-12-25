//! Club > Staff > Vue d'ensemble, version moderne : rangée d'effectifs, postes à gauche, liste avec sélecteur (une vue gardée
//! par onglet) et affectations au centre, niveau dans la ligue à droite ; même page dans les 3 tailles d'affichage.
//! Par-dessus staff_fm24, qui fait la grille, les onglets et les équipes : sa « grande tuile » est réécrite (la racine garde
//! son nom, staff_fm24 la voit posée), la vue de sa liste a plus de colonnes, les tuiles de FM du bas sortent.

use super::dynamique::{origine, pid_de, poser_si, une_tuile, ECART};
use super::*;
use crate::kinito_vues::{ev_copier, ev_liste};
use crate::recruteurs_colonnes as rc;
use crate::staff::{self as sf, Langue, Src};

pub const VERSION: i64 = 10;
/// px gagnés en bas : Grand, Moyen, Petit (la grille de FM s'arrête à une rangée entière)
const BAS: [i32; 3] = [0, 54, 28];
/// %, colonnes de gauche et de droite
const COTE: f64 = 25.0;
const BANDE: f64 = 100.0;
const BARRE: f64 = 8.0;
/// px : le sélecteur sur la ligne du titre « Staff »
const ONGLETS_MONTER: i32 = 36;
/// px : menu des vues, à droite du titre « Staff » (gauche, haut, largeur)
const MENU: (i32, i32, i32) = (90, -40, 230);
/// rangées de la page (FM : tuiles du bas comprises) ; grandit ensuite
const BASE: [(&str, i64); 3] = [("Small", 7), ("Standard", 7), ("Large", 8)];

const PREFIXE: &str = "UIPickerStaffEnsemble";
const RESP: &str = "StaffResponsibilitiesTile_4x2";
const AFFECT: &str = "CoachAssignmentsTile_8x4";
const ANALYSE: &str = "AnalysisStaffBlock";
const ONGLETS: &str = "ClubBoardCompactBlock";
/// écran de StaffSearchTile_4x2, type 2 = staff
const ECRAN_RECRUTER: &str = "a6331fde9dbe9fa47a9da59a7fc09715";
/// la seule tuile gardée (grande tuile de staff_fm24)
const TUILE: &str = "ClubCoachingStaff";
const COLLECTION: &str = "NonPlayerStaffListViewCollection";
/// traduction FM « Overview »
const TITRE_VUE: i64 = 1255;
/// notre vue, après les 5 de FM
const RANG_VUE: (usize, &str) = (5, "const.Five");
const PRET: &str = "uipickerstaffvuesprete";
const CL_MENU: &str = "uipicker-staff-menu-vues";
const ECRANS: [(&str, &str, &str); 2] = [
    ("responsabilites", RESP, "5cb9ef71c6606fd488afd48f21597843"),
    ("affectations", AFFECT, "b134c6823f6d1784c97dfd072102c8dc"),
];
/// (colonne de FM, vue de FM d'où vient son réglage, largeur px ; 0 = automatique)
const COLONNES: [(&str, &str, f64); 7] = [
    ("portrait-name", "NonPlayerStaffListTableContract", 0.0),
    ("clubjob", "NonPlayerStaffListTableContract", 0.0),
    ("age", "NonPlayerStaffListTableContract", 50.0),
    ("coaching-qualifications", "NonPlayerStaffListTableContract _International", 170.0),
    ("context-contract-expiry-date-small", "NonPlayerStaffListTableContract", 100.0),
    ("context-contract-wage-no-border", "NonPlayerStaffListTableContract", 110.0),
    ("rating", "StaffSearchResultsRatingTable", 110.0),
];

/// px, colonne des libellés des affectations (127 chez FM : trois lignes, l'une sur l'autre)
const LIBELLES: f64 = 210.0;

struct Groupe {
    g: &'static str,
    nom: (&'static str, &'static str),
    ligue: (&'static str, &'static str),
    icone: &'static str,
    /// partage de la hauteur selon les lignes : postes (gauche), barres de la ligue (droite)
    postes: i32,
    barres: i32,
    /// nom du menu des vues ; trois tableaux existent en même temps : trois noms
    menu: &'static str,
}

const GROUPES: [Groupe; 3] = [
    Groupe {
        g: "Coaching",
        nom: ("Préparateurs", "Coaching"),
        ligue: ("Préparateurs dans la ligue", "Coaching in the league"),
        icone: "game-concepts-training-general_medium",
        postes: 12,
        barres: 6,
        menu: "ViewDropdown",
    },
    Groupe {
        g: "Recruitment",
        nom: ("Recrutement", "Recruitment"),
        ligue: ("Recrutement dans la ligue", "Recruitment in the league"),
        icone: "game-concepts-scouting-magnifying-glass_medium",
        postes: 10,
        barres: 3,
        menu: "ViewAltDropdown",
    },
    Groupe {
        g: "Medical",
        nom: ("Médical", "Medical"),
        ligue: ("Médical dans la ligue", "Medical in the league"),
        icone: "scaling-icons-condition-level-injured---white-size-medium-24px",
        postes: 10,
        barres: 2,
        menu: "UIPickerStaffViewDropdown",
    },
];

fn numero(g: &Groupe) -> i64 {
    sf::SOUS_GROUPES.iter().find(|x| x.0 == g.g).map_or(0, |x| x.1)
}

fn marge_bas(g: &Groupe) -> f64 {
    if g.g == "Medical" { 0.0 } else { ECART }
}

/// type de donnée que FM donne à « dataanalystinfo » dans son bloc
fn type_analyse(x: &Value) -> Option<i64> {
    if x.as_map().is_some() && (txt(x, "from") == "dataanalystinfo" || txt(x, "name") == "dataanalystinfo") {
        if let Some(i) = va(x, &["type", "id"]).and_then(Value::as_i64) {
            return Some(i);
        }
    }
    match (x.as_map(), x.as_list()) {
        (Some(m), _) => m.iter().find_map(|(_, v)| type_analyse(v)),
        (_, Some(l)) => l.iter().find_map(type_analyse),
        _ => None,
    }
}

/// réglage + son drapeau
fn regler(t: &mut Modele, r: i64, cle: &str, v: Value) {
    sd_set(t, r, cle, v);
    sd_set(t, r, &format!("{cle}_UxmlAttributeFlags"), Value::Int(1));
}

struct Vue<'a> {
    p: P<'a>,
    s: &'a Src,
    lg: &'a Langue,
    menus: &'a rc::Sources,
}

impl Vue<'_> {
    /// données du groupe (staffsubgroup, subgrouptype), comme dans la grande tuile de staff_fm24
    fn groupe(&mut self, parent: i64, g: &Groupe, css: Css) -> Result<i64> {
        let r = sf::contexte(&mut self.p.o.t, &mut self.p.o.f, self.s, parent, g.g, numero(g))?;
        if let Some(x) = self.p.o.t.parent_de(r) {
            self.p.style(x, css)?;
        }
        Ok(r)
    }

    // ---------- rangée du haut
    fn case(&mut self, rang: i64, dedans: i64, icone: &str) -> Result<(i64, i64)> {
        let p = &mut self.p;
        let mut css = css! {
            "flex-direction" => "row", "align-items" => "center", "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0,
            "min-width" => 0, "padding-left" => 24, "padding-right" => 12, "overflow" => "hidden",
        };
        if p.o.t.enfants(rang).len() > 1 {
            css.extend(css! { "border-left-width" => 1, "border-color" => GRANDE_LISERE });
        }
        let c = p.boite(dedans, css, &[])?;
        p.boite(c, css! { "flex-shrink" => 0, "margin-right" => 18 }, &[icone])?;
        let b = p.boite(c, css! { "flex-direction" => "column", "flex-shrink" => 1, "min-width" => 0 }, &[])?;
        Ok((c, b))
    }

    fn bande(&mut self, parent: i64) -> Result<()> {
        let css = css! { "flex-direction" => "row", "height" => BANDE, "flex-shrink" => 0, "padding" => 0, "margin-bottom" => ECART };
        let rang = self.p.carte(parent, css, "")?;
        let petit = ["body-sm", "global-text-secondary"];
        let moyen = ["body-md", "global-text-secondary"];
        let court = ["body-sm", "global-text-secondary", "content-ellipsis", "content-no-wrap"];
        for g in &GROUPES {
            let r = self.groupe(rang, g, vec![])?;
            let (_, b) = self.case(rang, r, g.icone)?;
            let nom = self.p.tx(g.nom.0, g.nom.1);
            self.p.texte_fixe(&nom, b, &petit, vec![])?;
            let l = self.p.rangee(b, css! { "align-items" => "center" })?;
            self.p.texte_lie("staffsubgroup.Count", l, &CHIFFRE, vec![])?;
            self.p.texte_fixe("/", l, &moyen, css! { "margin-left" => 6, "margin-right" => 6 })?;
            self.p.texte_lie("staffsubgroup.MaxValue", l, &moyen, vec![])?;
        }
        // responsabilités : les deux nombres de la tuile de FM, case plus large (deux libellés)
        let part = |large: f64| css! { "flex-grow" => large, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0 };
        let rm = self.p.remap(rang, &[("teamcontainer", "club", 1380935244)], part(1.5))?;
        let rm = self.p.remap(rm, &[("teamsettings", "teamcontainer.TeamSettingsEditSession", 1868711787)], css! { "flex-grow" => 1 })?;
        let (c, b) = self.case(rang, rm, "game-concepts-relationship_large")?;
        self.p.texte_de(RESP, "Responsibilities", b, &petit, vec![])?;
        let l = self.p.rangee(b, css! { "align-items" => "center" })?;
        for (chemin, libelle) in
            [("ResponsibilitiesAssignedToStaffCount", "Delegated to Staff"), ("ResponsibilitiesAssignedToHumanCount", "Under control")]
        {
            self.p.texte_lie(&format!("teamsettings.{chemin}"), l, &[CHIFFRE[0], CHIFFRE[1], "content-no-wrap"], css! { "margin-right" => 6, "flex-shrink" => 0 })?;
            self.p.texte_de(RESP, libelle, l, &court, css! { "margin-right" => 14, "flex-shrink" => 1 })?;
        }
        let ev = self.p.ecran("responsabilites")?;
        self.p.cliquable(c, "responsabilites", ev)?;
        // analyse des données
        let ty = self.p.source(ANALYSE)?.t.toutes_refs().filter_map(|x| x.get("data")).find_map(type_analyse).unwrap_or(0);
        let rm = self.p.remap(rang, &[("dataanalystinfo", "team.DataAnalystLevelInfo", ty)], part(1.0))?;
        let (x, b) = self.case(rang, rm, "game-concepts-training-general_medium")?;
        let p = &mut self.p;
        if let Some(i) = p.o.t.enfants(x).first().copied() {
            p.o.t.retirer(i);
        }
        let im = p.copier(ANALYSE, "niveau d'analyse", x, vec![], |t, r| typ(t, r) == "SIImage")?;
        p.o.t.deplacer(im, x, Some(0))?;
        p.style(im, css! { "width" => 28, "height" => 28, "margin-right" => 18, "flex-shrink" => 0 })?;
        let nom = p.tx("Analyse des données", "Data analysis");
        p.texte_fixe(&nom, b, &petit, vec![])?;
        p.texte_de(ANALYSE, "Advanced Analysis", b, &["heading-md", "global-text-primary", "content-ellipsis", "content-no-wrap"], vec![])?;
        self.recruter(rang)
    }

    /// bouton de FM (bouton « Aujourd'hui » du calendrier), texte et icône à nous -> recherche de staff
    fn recruter(&mut self, rang: i64) -> Result<()> {
        let p = &mut self.p;
        let css = css! {
            "flex-direction" => "row", "align-items" => "center", "justify-content" => "center", "flex-shrink" => 0,
            "padding-left" => 22, "padding-right" => 22, "border-left-width" => 1, "border-color" => GRANDE_LISERE,
        };
        let c = p.boite(rang, css, &[])?;
        let b = p.o.t.cloner_externe(&self.s.et, self.s.bouton, c, None)?;
        vider(&mut p.o.t, b);
        p.o.t.retirer_styles(b);
        fixer_classes(&mut p.o.t, b, &["buttons-button-base-default", "button-size-medium"]);
        p.style(b, css! { "flex-direction" => "row", "align-items" => "center", "flex-grow" => 0, "flex-shrink" => 0 })?;
        let sd = p.o.t.sd_mut(b).ok_or_else(|| absent("bouton de FM"))?;
        sd.set("name", Value::from(format!("{PREFIXE}Recruter")));
        sd.set("name_UxmlAttributeFlags", Value::Int(1));
        // pas le raccourci clavier d'« Aujourd'hui »
        poser(sd, &["InputActionRef", "m_inputActionAsset", "m_AssetGUID"], Value::from(""));
        poser(sd, &["InputActionRef", "m_actionID"], Value::from(""));
        sd.set("BindTextFunction", sf::vide_fonction());
        for k in ["BindTextFunction", "StaticText", "text"] {
            sd.set(&format!("{k}_UxmlAttributeFlags"), Value::Int(0));
        }
        sd.set("StaticText", Value::from(""));
        sd.set("text", Value::from(""));
        let ev = sf::evenement_ecran(ECRAN_RECRUTER, &[("team", "team"), ("type", "const.Two"), ("isplayerrecruitment", "const.False")]);
        poser(sd, &["Events", "m_bytes"], liste_octets(&ev));
        sd.set("Events_UxmlAttributeFlags", Value::Int(1));
        let i = p.boite(b, css! { "flex-shrink" => 0, "margin-right" => 8 }, &["game-concepts-scouting-magnifying-glass_medium"])?;
        let texte = p.tx("Recruter du staff", "Recruit staff");
        let x = p.texte_fixe(&texte, b, &["label-md", "primary-text-colour", "content-no-wrap"], vec![])?;
        sans_clic(&mut p.o.t, i);
        sans_clic(&mut p.o.t, x);
        Ok(())
    }

    // ---------- gauche : postes
    fn postes(&mut self, parent: i64, g: &Groupe) -> Result<()> {
        let r = self.groupe(parent, g, css! { "flex-grow" => g.postes, "flex-basis" => 0, "margin-bottom" => marge_bas(g) })?;
        let s = self.s;
        let p = &mut self.p;
        let c = p.carte(r, css! { "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0, "padding" => 18 }, "")?;
        let x = p.greffer(&s.pt, s.postes, c, vec![])?;
        p.o.t.set_classes(x, vec![]);
        p.style(x, css! { "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0 })?;
        // cadre et marges de FM : la carte les donne déjà
        let cadre = *p.o.t.enfants(x).first().ok_or_else(|| absent("bloc des postes"))?;
        garder_classes(&mut p.o.t, cadre, |k| !k.starts_with("padding-") && !k.starts_with("border-"));
        p.style(cadre, css! { "min-height" => 0, "flex-shrink" => 1 })?;
        if let Some(e) = sf::arranger_postes(&mut p.o.t, &mut p.o.f, s, x, (0.0, 0.0), g.g == "Coaching", self.lg)? {
            return Err(Error(e));
        }
        p.sans_traits(cadre);
        let liste = p.cherche(Some(x), "liste des postes", |t, r| typ(t, r) == "StreamedTable")?;
        p.style(liste, css! { "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0 })
    }

    // ---------- centre : liste avec sélecteur, affectations
    fn liste(&mut self, parent: i64) -> Result<()> {
        let p = &mut self.p;
        let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-height" => 0, "padding" => 18, "margin-bottom" => ECART };
        let c = p.carte(parent, css, "")?;
        p.titre_carte(c, "Staff")?;
        let css = css! { "width" => pct(100.0), "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0 };
        let tg = p.copier(ONGLETS, "sélecteur", c, css, |t, r| typ(t, r) == "TabGroup")?;
        let (boutons, contenu) = (p.du_nom(Some(tg), "TabButtons")?, p.du_nom(Some(tg), "TabsContent")?);
        while p.o.t.enfants(boutons).len() < GROUPES.len() {
            let dernier = *p.o.t.enfants(boutons).last().ok_or_else(|| absent("sélecteur (onglets de FM)"))?;
            p.o.t.cloner(dernier, boutons, None)?;
        }
        p.style(boutons, css! { "align-self" => "flex-end", "margin-top" => -ONGLETS_MONTER })?;
        for (b, g) in p.o.t.enfants(boutons).into_iter().zip(&GROUPES) {
            let nom = p.tx(g.nom.0, g.nom.1);
            for rid in super::club::surcharges(&p.o.t, b) {
                if let Some(sd) = p.o.t.reference_mut(rid).and_then(|x| x.get_mut("data")).filter(|d| d.get("TextBinding").is_some()) {
                    sd.set("text", Value::from(nom.as_str()));
                    sd.set("text_UxmlAttributeFlags", Value::Int(1));
                    sd.set("DebugDisplay", Value::from(nom.as_str()));
                    poser(sd, &["TextBinding", "m_kind"], Value::Int(0));
                    poser(sd, &["TextBinding", "m_direct", "Path", "m_path"], Value::from(""));
                }
            }
        }
        vider(&mut p.o.t, contenu);
        p.style(contenu, css! { "width" => pct(100.0), "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0, "margin-top" => 8 })?;
        for g in &GROUPES {
            let css = css! { "width" => pct(100.0), "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0, "flex-direction" => "column" };
            let page = self.p.boite_en(contenu, css, &[], &format!("{PREFIXE}Liste{}", g.g), None)?;
            self.liste_vues(page, g)?;
        }
        Ok(())
    }

    /// tableau du groupe + son menu des vues ; variables propres à l'onglet (vue choisie gardée par viewKey)
    fn liste_vues(&mut self, page: i64, g: &Groupe) -> Result<()> {
        let s = self.s;
        let v = self.coquille(&s.ct.t, s.variables, page)?;
        let css = || css! { "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0, "align-self" => "stretch", "flex-direction" => "column" };
        self.p.style(v, css())?;
        let refs = mapv(vec![("m_type", mapv(vec![("id", Value::Int(0))])), ("m_initToNull", Value::Int(0)), ("m_name", Value::from("selectedView"))]);
        regler(&mut self.p.o.t, v, "ReferenceVariables", Value::List(vec![refs]));
        let vals = vec![sf::variable("viewKey", &format!("String|{PREFIXE}{}|", g.g)), sf::variable(PRET, "Bool|0|")];
        regler(&mut self.p.o.t, v, "ValueVariables", Value::List(vals));
        let v = self.p.remap(v, &[("defaultView", RANG_VUE.1, 0)], css())?;
        sf::mini_liste(&mut self.p.o.t, &mut self.p.o.f, s, v, g.g)?;

        let p = &mut self.p;
        let (src, r0) = p.trouver(sf::CONTRATS, "tableau du staff", |t, r| t.nom(r) == sf::LISTE_TABLEAU && typ(t, r) == "StreamedTable")?;
        let init = src.t.sd(r0).and_then(|d| d.get("InitFunction")).cloned().ok_or_else(|| absent("tableau du staff"))?;
        let tab = p.cherche(Some(v), "liste du staff", |t, r| typ(t, r) == "StreamedTable")?;
        regler(&mut p.o.t, tab, "InitFunction", init);
        regler(&mut p.o.t, tab, "ViewDropdownName", Value::from(g.menu));
        regler(&mut p.o.t, tab, "AllowColumnReordering", Value::Int(1));

        // le menu : dans l'arbre dès le départ (le tableau le trouve), relié quand PRET passe à vrai
        let k = self.menus;
        let env = p.o.t.cloner_externe(&k.tv, k.visible, v, None)?;
        rc::vider_nommer(&mut p.o.t, env, &format!("{PREFIXE}Menu{}", g.g));
        if let Some(sd) = p.o.t.sd_mut(env) {
            poser(sd, &["Binding", "m_kind"], Value::Int(1));
            poser(sd, &["Binding", "m_direct", "Path", "m_path"], Value::from(PRET));
        }
        regler(&mut p.o.t, env, "InvertDirectBinding", Value::Int(0));
        regler(&mut p.o.t, env, "AlwaysInstantiate", Value::Int(1));
        p.style(env, css! { "position" => "absolute", "top" => MENU.1, "left" => MENU.0, "width" => MENU.2 })?;
        let (ms, mr) = if g.menu == "ViewAltDropdown" { (&k.haut, k.menu_haut) } else { (&k.capitaines, k.menu_cap) };
        let m = p.greffer(ms, mr, env, vec![])?;
        p.o.t.recaler_parent(m);
        // même apparence pour les trois (la copie du menu « Alt » de FM est cachée : display: none)
        fixer_classes(&mut p.o.t, m, &["margin-left-global-gap-large"]);
        p.o.t.set_classes(env, vec![CL_MENU.into()]);
        let (choix, c0) = p.trouver(sf::CONTRATS, "menu des vues du staff", |t, r| t.nom(r) == "table-view-dropdown")?;
        let fonction = |t: &Modele, r: i64| -> Vec<(i64, Value)> {
            let l = t.elem(r).and_then(|e| e.get("m_SerializedDataOverride")).and_then(Value::as_list).unwrap_or(&[]);
            l.iter()
                .filter_map(|o| va(o, &["m_SerializedData", "rid"]).and_then(Value::as_i64))
                .filter_map(|i| Some((i, t.reference(i)?.get("data")?.get("BindChoicesFunction")?.clone())))
                .collect()
        };
        let (voulue, places) = (fonction(&choix.t, c0), fonction(&p.o.t, m));
        let (Some((_, f)), [(rid, _)]) = (voulue.into_iter().next(), places.as_slice()) else {
            return Err(absent("choix du menu des vues"));
        };
        if let Some(d) = p.o.t.reference_mut(*rid).and_then(|x| x.get_mut("data")) {
            d.set("BindChoicesFunction", f);
            d.set("BindChoicesFunction_UxmlAttributeFlags", Value::Int(1));
            if !g.menu.starts_with("View") {
                d.set("name", Value::from(g.menu));
                d.set("name_UxmlAttributeFlags", Value::Int(1));
            }
        }
        let dl = p.o.t.cloner_externe(&k.td, k.delai, v, None)?;
        rc::vider_nommer(&mut p.o.t, dl, &format!("{PREFIXE}Delai{}", g.g));
        p.style(dl, css! { "position" => "absolute", "width" => 0, "height" => 0 })?;
        regler(&mut p.o.t, dl, "m_duration", Value::Float(rc::DELAI));
        let ev = liste_octets(&ev_liste(&[ev_copier("const.True", PRET)]));
        regler(&mut p.o.t, dl, "TransitionEvents", mapv(vec![("m_bytes", ev)]));
        Ok(())
    }

    /// tableau résumé de FM (charge et note par domaine), étalé sur la largeur ; clic = l'écran des affectations
    fn affectations(&mut self, parent: i64) -> Result<()> {
        let p = &mut self.p;
        let c = p.carte(parent, css! { "flex-shrink" => 0, "padding" => 18 }, "")?;
        p.titre_fm(c, AFFECT, "Coach Assignments")?;
        let rm = p.copier(AFFECT, "affectations", c, vec![], |t, r| typ(t, r) == "BindingRemapper" && renvoie(t, r, Some("coachassignments"), None))?;
        vider(&mut p.o.t, rm);
        fixer_classes(&mut p.o.t, rm, &[]);
        p.style(rm, css! { "align-self" => "stretch" })?;
        let haut = p.nomme(AFFECT, "TopFrame", rm, css! { "align-self" => "stretch" })?;
        let libelles = p.o.t.enfants(haut).first().copied().ok_or_else(|| absent("libellés des affectations"))?;
        p.style(libelles, css! { "width" => LIBELLES, "min-width" => LIBELLES, "flex-shrink" => 0 })?;
        for k in p.o.t.enfants(haut).into_iter().skip(1) {
            let large = ["AttackingFrame", "DefendingFrame", "PossessionFrame"].contains(&p.o.t.nom(k).as_str());
            p.style(k, css! { "flex-grow" => if large { 2 } else { 1 } })?;
        }
        let ev = p.ecran("affectations")?;
        p.cliquable(c, "affectations", ev)
    }

    // ---------- droite : niveau dans la ligue
    fn ligue(&mut self, parent: i64, g: &Groupe) -> Result<()> {
        let s = self.s;
        let css = css! {
            "flex-grow" => g.barres, "flex-shrink" => 1, "flex-basis" => 0, "min-height" => 0, "padding" => 18,
            "margin-bottom" => marge_bas(g),
        };
        let c = self.p.carte(parent, css, &format!("{PREFIXE}Ligue{}", g.g))?;
        let titre = self.p.tx(g.ligue.0, g.ligue.1);
        self.p.titre_carte(c, &titre)?;
        let css = css! { "flex-direction" => "column", "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0, "justify-content" => "space-around" };
        let zone = self.p.boite(c, css, &[])?;
        let m = self.p.source(&format!("ClubStaff{}TeamComparisonBlock", g.g))?;
        let variables = premier(&m.t, None, |r| typ(&m.t, r) == "BindingVariables");
        let rm_ligue = premier(&m.t, None, |r| typ(&m.t, r) == "BindingRemapper" && renvoie(&m.t, r, Some("staffsubgroupcomparison"), None));
        let (Some(variables), Some(rm_ligue)) = (variables, rm_ligue) else { return Err(absent(format!("comparaison {}", g.g))) };
        let plages = sf::PLAGES.iter().find(|x| x.0 == g.g).map_or(&[][..], |x| x.1);
        for n in plages {
            let v = self.coquille(&m.t, variables, zone)?;
            sd_set(&mut self.p.o.t, v, "ValueVariables", Value::List(vec![sf::variable("type", &format!("Int|{n}|"))]));
            sd_set(&mut self.p.o.t, v, "ReferenceVariables", Value::List(vec![]));
            let rm = self.coquille(&m.t, rm_ligue, v)?;
            let ligne = self.p.greffer(&s.g, s.ligne, rm, vec![])?;
            sd_set(&mut self.p.o.t, ligne, "name", Value::from(""));
            self.p.style(ligne, css! { "align-self" => "stretch" })?;
            self.barre_ligue(ligne)?;
        }
        Ok(())
    }

    /// élément de données de FM (variables, renvoi) sans son contenu
    fn coquille(&mut self, m: &Modele, r: i64, parent: i64) -> Result<i64> {
        let t = &mut self.p.o.t;
        let n = t.cloner_externe(m, r, parent, None)?;
        vider(t, n);
        sd_set(t, n, "name", Value::from(""));
        fixer_classes(t, n, &[]);
        self.p.style(n, css! { "align-self" => "stretch" })?;
        Ok(n)
    }

    /// « attribut … rang » puis la barre ; les deux clubs de FM (meilleur, plus faible) restent au survol
    fn barre_ligue(&mut self, ligne: i64) -> Result<()> {
        let (s, lg) = (self.s, self.lg);
        let p = &mut self.p;
        let t = &mut p.o.t;
        for r in t.parcours(Some(ligne)) {
            if t.elem(r).is_some() && t.nom(r) == "NoData" && typ(t, r) == "VisualElement" {
                vider(t, r); // numéro sans donnée : rien
            }
        }
        let hd = premier(t, Some(ligne), |r| t.nom(r) == "HasData").ok_or_else(|| absent("ligne de comparaison"))?;
        for fin in ["staffsubgroupcomparison.Description", "staffsubgroupcomparison.DisplayValue"] {
            premier(t, Some(hd), |r| typ(t, r) == "SIText" && t.liaison(r, "TextBinding").is_some_and(|b| b.ends_with(fin)))
                .ok_or_else(|| absent("ligne de comparaison"))?;
        }
        let bulle = t.cloner_externe(&s.p, s.bulle, hd, None)?;
        t.retirer_styles(bulle);
        sd_set(t, bulle, "name", Value::from(""));
        vider(t, bulle);
        for r in t.enfants(hd) {
            if r == bulle {
                continue;
            }
            if t.template_alias(r).starts_with("layout-divider") {
                t.retirer(r);
            } else {
                t.deplacer(r, bulle, None)?;
            }
        }
        let clubs: Vec<i64> = t.parcours(Some(bulle)).into_iter().filter(|r| typ(t, *r) == "BindingRemapper").collect();
        for (rm, libelle) in clubs.into_iter().zip(&lg.titres_clubs) {
            let x = t.parent_de(rm).and_then(|q| t.enfants(q).into_iter().find(|k| typ(t, *k) == "SIText"));
            if let Some(sd) = x.and_then(|x| t.sd_mut(x)) {
                sd.set("text", Value::from(libelle.as_str()));
                sd.set("text_UxmlAttributeFlags", Value::Int(1));
                sd.set("DebugDisplay", Value::from(libelle.as_str()));
                poser(sd, &["TextBinding", "m_kind"], Value::Int(0));
                poser(sd, &["TextBinding", "m_visualFunction", "m_target", "m_guid"], Value::from(""));
                poser(sd, &["TextBinding", "m_visualFunction", "m_inputs", "m_variable", "m_argumentBytes"], Value::List(vec![]));
            }
        }
        fixer_classes(t, hd, &[]);
        p.style(hd, css! { "flex-direction" => "column", "align-self" => "stretch" })?;
        let l = p.rangee(hd, css! { "justify-content" => "space-between", "align-items" => "center", "margin-bottom" => 4 })?;
        let cl = ["body-md", "global-text-primary", "content-ellipsis", "content-no-wrap"];
        p.texte_lie("staffsubgroupcomparison.Description", l, &cl, css! { "flex-shrink" => 1, "min-width" => 0, "margin-right" => 10 })?;
        let cl = ["body-sm", "global-text-secondary", "content-no-wrap"];
        p.texte_lie("staffsubgroupcomparison.DisplayValue", l, &cl, css! { "flex-shrink" => 0 })?;
        let css = css! { "height" => BARRE, "align-self" => "stretch", "background-color" => sf::PISTE, "border-radius" => BARRE / 2.0 };
        let piste = p.boite(hd, css, &[])?;
        for (niveau, (part, couleur)) in sf::NIVEAUX.into_iter().enumerate() {
            let b = sf::comparaison(&s.vis, niveau as i32, 2, sf::NIVEAU)?;
            let v = sf::new_visible(&mut p.o.t, &s.vis, piste, None, "", b)?;
            regle_vide(&mut p.o.t, v);
            p.style(v, css! { "position" => "absolute", "left" => 0, "top" => 0, "width" => pct(part), "height" => pct(100.0) })?;
            sf::fond(&mut p.o.t, &mut p.o.f, s, v, couleur)?;
        }
        Ok(())
    }

    // ---------- assemblage
    fn page(&mut self, page: i64) -> Result<()> {
        self.bande(page)?;
        let css = css! { "flex-direction" => "row", "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-height" => 0 };
        let corps = self.p.boite(page, css, &[])?;
        let colonne = || css! { "flex-direction" => "column", "min-height" => 0, "min-width" => 0 };
        let cote = || fus(colonne(), css! { "width" => pct(COTE), "flex-shrink" => 0 });
        let gauche = self.p.boite(corps, cote(), &[])?;
        let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "margin-left" => ECART, "margin-right" => ECART };
        let centre = self.p.boite(corps, fus(colonne(), css), &[])?;
        let droite = self.p.boite(corps, cote(), &[])?;
        for g in &GROUPES {
            self.postes(gauche, g)?;
            self.ligue(droite, g)?;
        }
        self.liste(centre)?;
        self.affectations(centre)
    }

    fn construire(&mut self, nom: &str) -> Result<()> {
        let racine = self.p.du_nom(None, &self.lg.nom("Grande"))?;
        let p = &mut self.p;
        vider(&mut p.o.t, racine);
        fixer_classes(&mut p.o.t, racine, &["flex-grow-class", "align-self-stretch-class"]);
        let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0, "height" => pct(100.0), "flex-direction" => "column" };
        p.style(racine, css)?;
        regles_effets(&mut p.o, racine, "")?;
        regles_texte(&mut p.o, racine)?;
        // « Alt » : sa liste déroulante prend la largeur de son texte, les deux autres toute la place
        let id = crate::styles::propriete("min-width").ok_or_else(|| absent("min-width"))?.0;
        let plein = mapv(vec![("unit", Value::Int(2)), ("value", Value::Float(100.0))]);
        let i = p.o.f.ajouter_regle(&[(id, String::new(), vec![(3, plein)])])?;
        selecteur(&mut p.o, i, 110, &[&[(CL_MENU, 3)], &[("ViewAltDropdown", 6)]]);
        // racine du modèle de FM : voile noir à 39 % derrière toute la page -> la couleur du thème
        let mut r = racine;
        while let Some(q) = p.o.t.parent_de(r).filter(|q| p.o.t.elem(*q).is_some()) {
            r = q;
            let mut regle = regle_de(&p.o, r)?;
            let n = regle.len();
            regle.retain(|x| x.0 != FOND_ID);
            if regle.len() != n {
                poser_regle(&mut p.o, r, &regle)?;
            }
        }
        let (sw, page, cases) = self.p.page_zoom_debut(racine, nom)?;
        self.page(page)?;
        self.p.page_zoom_fin(page, cases)?;
        for (case, px) in self.p.o.t.enfants(sw).into_iter().zip(BAS) {
            if px != 0 {
                self.p.style(case, css! { "margin-bottom" => -px })?;
            }
        }
        Ok(())
    }
}

// ------------------------------------------------------------------------------------------------- liste, vues, grille
pub const BUNDLES: &[&str] = &["ui-tileslayouts_assets_all.bundle", "ui-tableviews_assets_all.bundle"];

fn config(v: &Value) -> &[Value] {
    va(v, &["m_tableView", "m_tableConfig"]).and_then(Value::as_list).unwrap_or(&[])
}

/// colonnes de la liste ; notre liste = une vue de plus dans la collection du staff
fn vues(a: &mut Atelier, orig: &Atelier, retirer: bool, classique: bool) -> Result<usize> {
    let (pv, pc) = (a.par_nom(sf::LISTE_VUE), a.par_nom(COLLECTION));
    let (Some(pv), Some(pc)) = (pv, pc) else { return Err(absent("vues du staff")) };
    let mut tt = a.lire(pc)?;
    let cle = "m_tableViewSettings";
    let mut l = tt.get(cle).and_then(Value::as_list).map(<[Value]>::to_vec).unwrap_or_default();
    let a_nous = |e: &Value| e.get("PropertyValue").and_then(pid_de) == Some(pv);
    let posee = l.iter().any(a_nous);
    l.retain(|e| !a_nous(e));
    let mut n = 0;
    if retirer {
        if !posee {
            return Ok(0);
        }
        n += usize::from(sf::vue(a, Some(orig), !classique)?.0);
    } else {
        if l.len() < RANG_VUE.0 {
            return Err(absent(format!("les 5 vues de {COLLECTION}")));
        }
        let mut e = l[0].clone();
        e.set("name", Value::from("UIPickerStaff"));
        e.set("DisplayValue", mapv(vec![("GameID", Value::Int(TITRE_VUE))]));
        e.set("PropertyValue", mapv(vec![("m_FileID", Value::Int(0)), ("m_PathID", Value::Int(pv))]));
        l.insert(RANG_VUE.0, e);
        let mut cfg = Vec::new();
        for (col, vue, largeur) in COLONNES {
            let v = orig.lire(orig.par_nom(vue).ok_or_else(|| absent(format!("vue {vue}")))?)?;
            let mut c = config(&v).iter().find(|c| txt(c, "m_columnID") == col).cloned().ok_or_else(|| absent(format!("colonne {col}")))?;
            poser(&mut c, &["m_columnMetadata", "m_widthOverride"], Value::Float(largeur));
            cfg.push(c);
        }
        crate::colonnes_reglables::minimums_petits(&mut cfg);
        let mut v = a.lire(pv)?;
        poser(&mut v, &["m_tableView", "m_tableConfig"], Value::List(cfg));
        n += usize::from(poser_si(a, pv, v)?);
    }
    tt.set(cle, Value::List(l));
    n += usize::from(poser_si(a, pc, tt)?);
    Ok(n)
}

fn grille(a: &mut Atelier, orig: &Atelier, retirer: bool, classique: bool) -> Result<usize> {
    let composition = |t: &str| format!("OverviewTabGridComposition-{t}");
    let actuels = sf::objets_tuiles(a);
    let pid = |n: &str| actuels.get(n).copied().ok_or_else(|| absent(n));
    if retirer {
        let tt = a.lire(pid(&composition(BASE[0].0))?)?;
        if tt.get("m_gridComponents").and_then(Value::as_list).is_none_or(|l| l.len() != 1) {
            return Ok(0); // pas la nôtre
        }
        return sf::tuiles(a, orig, !classique)?.map_err(Error);
    }
    let cible: HashMap<String, Value> = sf::tuiles_voulues(orig)?.map_err(Error)?.into_iter().collect();
    let mut n = 0;
    for (taille, base) in BASE {
        let nom = composition(taille);
        let mut voulu = cible.get(&nom).cloned().ok_or_else(|| absent(&nom))?;
        let tuile = voulu.get("m_gridComponents").and_then(Value::as_list).and_then(|l| l.iter().find(|c| txt(c, "m_elementID") == TUILE)).cloned();
        une_tuile(&mut voulu, tuile.ok_or_else(|| absent(format!("{nom} : tuile {TUILE}")))?, TUILE, None, base);
        let p = pid(&nom)?;
        let mut tt = a.lire(p)?;
        for k in ["m_gridComponents", "m_placementBindings", "m_optionalSlices"] {
            tt.set(k, voulu.get(k).cloned().unwrap_or(Value::None));
        }
        n += usize::from(poser_si(a, p, tt)?);
    }
    const ELEMENTS: &str = "m_gridElementDescriptions";
    let garde = pid(sf::DESCRIPTION_POSTES)?;
    let mut l = cible.get(sf::ENSEMBLE_VUE).and_then(|v| v.get(ELEMENTS)).and_then(Value::as_list).map(<[Value]>::to_vec).unwrap_or_default();
    l.retain(|x| pid_de(x) == Some(garde));
    if l.is_empty() {
        return Err(absent(format!("{} : tuile {TUILE}", sf::ENSEMBLE_VUE)));
    }
    let p = pid(sf::ENSEMBLE_VUE)?;
    let mut tt = a.lire(p)?;
    tt.set(ELEMENTS, Value::List(l));
    n += usize::from(poser_si(a, p, tt)?);
    Ok(n)
}

pub fn autres(a: &mut [Atelier], o: &[Option<Atelier>], retirer: bool, classique: bool) -> Result<Vec<String>> {
    let g = grille(&mut a[0], origine(o, 0)?, retirer, classique)?;
    let v = vues(&mut a[1], origine(o, 1)?, retirer, classique)?;
    let mut msgs = Vec::new();
    if g > 0 {
        msgs.push(format!("grille du Staff : {g} objet(s)"));
    }
    if v > 0 {
        msgs.push(format!("liste et vues du staff : {v} objet(s)"));
    }
    Ok(msgs)
}

// ------------------------------------------------------------------------------------------------- commandes
fn marque(t: &Modele) -> bool {
    a_prefixe(t, PREFIXE)
}

fn langue(c: &Contexte) -> Langue {
    Langue {
        suffixe: c.suffixe.clone(),
        francais: c.suffixe.is_empty(),
        titres_clubs: [(c.tx)("Meilleur de la ligue", "Best in league"), (c.tx)("Plus faible de la ligue", "Weakest in league")],
        titres_courts: GROUPES.each_ref().map(|g| (c.tx)(g.nom.0, g.nom.1)),
    }
}

/// la grande tuile comme staff_fm24 la laisse, reconstruite depuis l'original
fn de_base(c: &Contexte, s: &Src, lg: &Langue) -> Result<Ouvert> {
    let mut o = c.original(sf::GRANDE, &marque)?;
    let mut blocs = Vec::new();
    for g in &GROUPES {
        let mut b = c.l.ouvrir(&format!("ClubStaff{}TeamComparisonBlock", g.g), true)?.ok_or_else(|| absent(format!("comparaison {}", g.g)))?;
        sf::construire(&mut b, s, lg)?;
        blocs.push((g.g, b));
    }
    let comparaisons: HashMap<&str, &Ouvert> = blocs.iter().map(|(g, b)| (*g, b)).collect();
    let msgs = sf::construire_grande(&mut o, s, &comparaisons, lg)?;
    match msgs.into_iter().find(|x| x.contains("introuvable")) {
        Some(m) => Err(Error(m)),
        None => Ok(o),
    }
}

fn morceaux(c: &Contexte) -> Result<Src> {
    sf::sources(c.l)?.map_err(|m| absent(m.join(", ")))
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let nom = c.version(PREFIXE, VERSION);
    let lg = langue(c);
    let mut o = c.actuel(sf::GRANDE)?;
    if a_nom(&o.t, &nom) {
        return Ok((true, vec!["Staff, Vue d'ensemble moderne : déjà posée".into()], vec![]));
    }
    let s = morceaux(c)?;
    if marque(&o.t) {
        o = de_base(c, &s, &lg)?;
    } else if !a_nom(&o.t, &lg.nom("Grande")) {
        return Err(Error("Staff du skin pas posé : appliquer d'abord la fonction Staff, rien enregistré".into()));
    }
    let menus = rc::Sources::lire(c.l)?.map_err(|m| absent(m.join(", ")))?;
    let src = c.sources()?;
    let mut v = Vue { p: P { ecrans: &ECRANS, ..P::new(o, &src, c, PREFIXE) }, s: &s, lg: &lg, menus: &menus };
    v.construire(&nom)?;
    let ecrits = ecrire(v.p.o, Some(&src))?;
    Ok((true, vec!["Staff, Vue d'ensemble moderne : posée".into()], ecrits))
}

pub fn retirer(c: &Contexte, classique: bool) -> Result<Pose> {
    if !classique {
        return c.remettre(&[sf::GRANDE], &marque);
    }
    if !marque(&c.actuel(sf::GRANDE)?.t) {
        return Ok((true, vec![], vec![]));
    }
    let o = de_base(c, &morceaux(c)?, &langue(c))?;
    Ok((true, vec!["Staff, Vue d'ensemble classique remise".into()], ecrire(o, None)?))
}
