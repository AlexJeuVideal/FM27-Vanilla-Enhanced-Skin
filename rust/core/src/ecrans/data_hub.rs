//! Centre des données (Data Hub), version moderne (essai Python v3, validé le 2026-12-22) : nuages de points avec la tête
//! de nos joueurs (cerclée de l'accent du thème) et le logo de notre équipe, les autres en petits points gris ; tuiles 4x4
//! avec les axes nommés ; mots des coins sur fond sombre ; polygones avec tête, nom et stats sur 2 lignes ; onglets
//! Équipe / Joueurs en tuiles plus grandes ; coups de pied arrêtés : rangée plus haute en Grand (grille).
//! Seul à toucher ces modèles : repart toujours de l'original. Pas de version classique : retiré = l'écran de FM.

use super::*;

const VERSION: i64 = 5;
/// px, cercle compris (44 : trop large, vu en jeu)
const TETE: f64 = 32.0;
const CERCLE: f64 = 2.0;
/// joueur de la fiche (bouton Data) : px, cercle compris ; turquoise, hors de l'accent du thème (notre club)
const TETE_FICHE: f64 = 44.0;
const CERCLE_FICHE: f64 = 3.0;
const COULEUR_FICHE: [f64; 4] = [0.13, 0.88, 0.78, 1.0];
/// donné par FM au graphique ; vide dans le centre des données
const JOUEUR_FICHE: &str = "pinTargetHandlerPlayer";
/// classe de FM : fond = l'accent du thème
pub(crate) const ACCENT: &str = "scattergraph_simple_geometry_highlighted";
const FOND_TETE: [f64; 4] = [0.05, 0.06, 0.08, 1.0];
/// px : nom d'une stat autour du polygone, 2 lignes (FM : 55, une ligne coupée)
const STAT: (f64, f64) = (84.0, 32.0);
/// px : autres joueurs
const POINT: f64 = 8.0;
const POINT_OPACITE: f64 = 0.6;
/// px, onglets Équipe / Joueurs (FM : selon le contenu, ~290)
const HAUTEUR_TUILE: f64 = 440.0;
/// (taille, colonnes, largeur d'une tuile) ; FM : 3 / 4 / automatique, 312. FixedElementSize = LARGEUR, pas hauteur
const ONGLETS: [(&str, Option<i64>, f64); 3] = [("12x8", Some(2), 468.0), ("16x8", Some(3), 412.0), ("20x8", None, 470.0)];
/// px, coups de pied arrêtés en Grand (FM : 312)
const CPA_LARGEUR: f64 = 390.0;
/// hauteur de leur rangée en Grand (FM : 4), sur 8
const CPA_CASES: i64 = 6;
/// px : tuile 4x4 des autres écrans (312 px de haut)
const GRAPHE_MIN: f64 = 100.0;
const FOND_MOT: [f64; 4] = [0.05, 0.06, 0.08, 0.72];

const PREFIXE: &str = "UIPickerDataHub";
pub(crate) const NOM_LEGENDE: &str = "UIPickerDataHubLegende";
/// notre classe (et celle de l'essai Python, à reconnaître pour la refaire ou la défaire)
pub(crate) const MARQUES: [&str; 2] = ["uipicker-data-hub-v", "uipicker-essai-data-hub-v"];
const MOTS: &str = "uipicker-data-hub-mots";
const POINT_GRAND: &str = "ScatterChartPlayerTeamGeometry";
const POINT_SIMPLE: &str = "ScatterChartPlayerTeamSimpleGeometry";
const GUID_POINT_GRAND: &str = "9b212ec041b6b004c8d0fb1916bb79e5";
const TYPE_EQUIPE: i64 = 1145176088;
/// StyleValueKeyword.Auto
const AUTO: i64 = 2;
pub const BUNDLES: &[&str] = &[crate::finances_tuile_unique::TUILES_BUNDLE];
const GRILLE: &str = "DataHubSetPieceAnalysisGridComposition-Large";

const MODELES: [&str; 21] = [
    POINT_GRAND, POINT_SIMPLE, "ScatterGraphTile_4x4", "ScatterGraphTile_8x4", "ScatterQuadrantLegend", "SpiderGraph-large",
    "RadarSpiderGraphTile_4x4", "SpiderChartColourGradedLabel_14px_Short", "ScatterGraphBlock_12x8", "ScatterGraphBlock_8x8",
    "TeamAnalyticsBlock_12x8", "TeamAnalyticsBlock_16x8", "TeamAnalyticsBlock_20x8", "PlayerAnalyticsBlock_12x8",
    "PlayerAnalyticsBlock_16x8", "PlayerAnalyticsBlock_20x8", "TeamReportSetPiecesAnalyticsBlock_20x4",
    "TeamReportSetPiecesAnalyticsBlock_8x4", "TeamReportSetPiecesAnalyticsBlock_12x4",
    "TeamReportSetPiecesAnalyticsBlock_16x4", "TeamAnalyticsBlock_8x4",
];

/// élément qui porte notre classe : 1er enfant de la racine UXML
fn cadre(t: &Modele) -> Option<i64> {
    t.racine().and_then(|r| t.enfants(r).first().copied())
}

pub(crate) fn marque(t: &Modele) -> bool {
    cadre(t).is_some_and(|r| t.classes(r).iter().any(|c| MARQUES.iter().any(|m| c.starts_with(m))))
}

/// largeur, hauteur et leurs minimums
fn carre(cote: f64) -> Css {
    css! { "width" => cote, "height" => cote, "min-width" => cote, "min-height" => cote, "flex-shrink" => 0 }
}

fn rond(cote: f64) -> Css {
    fus(carre(cote), css! {
        "overflow" => "hidden", "align-items" => "center", "justify-content" => "center",
        "border-top-left-radius" => cote / 2.0, "border-top-right-radius" => cote / 2.0,
        "border-bottom-left-radius" => cote / 2.0, "border-bottom-right-radius" => cote / 2.0,
        "border-top-width" => 0, "border-right-width" => 0, "border-bottom-width" => 0, "border-left-width" => 0,
    })
}

/// premier chemin passé à la fonction de FM d'une liaison
fn premier_chemin(b: &Value) -> Option<String> {
    let args = b.get("m_visualFunction").and_then(|f| arguments_de(f).ok())?;
    args.iter().filter(|a| arg_type(a).is_ok_and(|(t, _)| t.contains("BindingPath"))).find_map(|a| crate::uiargs::arg_string(a))
}

/// BindableSwitchElement « <chemin>.UniqueId == highlightteam.UniqueId » (0 : les autres, 1 : nous)
fn aiguillage_equipe(t: &Modele, chemin: &str) -> Result<(i64, i64, i64)> {
    let voulu = format!("{chemin}.UniqueId");
    let ok = |r: i64| {
        typ(t, r) == "BindableSwitchElement"
            && t.enfants(r).len() == 2
            && t.sd(r).and_then(|d| d.get("Binding")).is_some_and(|b| {
                b.get("m_kind").and_then(Value::as_i64) == Some(2) && premier_chemin(b).as_deref() == Some(&voulu)
            })
    };
    let r = premier(t, None, ok).ok_or_else(|| absent(format!("aiguillage {chemin}")))?;
    let k = t.enfants(r);
    Ok((r, k[0], k[1]))
}

impl P<'_> {
    /// rond à la couleur d'accent (classe FM) > rond sombre plus petit ; (dehors, dedans)
    fn dh_cercle(&mut self, parent: i64, index: Option<usize>, cote: f64, bord: f64, nom: &str) -> Result<(i64, i64)> {
        let dehors = self.boite_en(parent, rond(cote), &["flex-no-shrink-class", ACCENT], nom, index)?;
        let fond = fus(rond(cote - 2.0 * bord), css! { "background-color" => FOND_TETE });
        let dedans = self.boite_en(dehors, fond, &[], &format!("{nom}Fond"), None)?;
        Ok((dehors, dedans))
    }

    /// cercle d'accent > bouton de FM (fiche du joueur) > photo de FM ; joueur = chemin de la personne
    fn dh_tete(&mut self, parent: i64, index: Option<usize>, joueur: &str) -> Result<()> {
        self.dh_tete_de(parent, index, joueur, TETE, CERCLE, "Tete").map(|_| ())
    }

    /// le cercle du dehors
    fn dh_tete_de(&mut self, parent: i64, index: Option<usize>, joueur: &str, tete: f64, bord: f64, nom: &str) -> Result<i64> {
        let (dehors, dedans) = self.dh_cercle(parent, index, tete, bord, &format!("{PREFIXE}{nom}"))?;
        let (g, cellule) = self.trouver(POINT_GRAND, "PlayerPortraitCell", |t, r| t.template_alias(r) == "PlayerPortraitCell")?;
        let rm = g.t.parent_de(cellule).ok_or_else(|| absent("PlayerPortraitCell"))?;
        let maps = mappings(&g.t, rm);
        let du = |nom: &str| maps.iter().find(|m| txt(m, "from") == nom).cloned().ok_or_else(|| absent(format!("renvoi {nom}")));
        let (mut pers, mut equipe) = (du("binding")?, du("reportcontextteam")?);
        poser(&mut pers, &["to", "m_path"], Value::from(joueur));
        let mut personne = pers.clone();
        personne.set("from", Value::from("person"));
        equipe.set("from", Value::from("team"));
        equipe.set("to", mapv(vec![("m_path", Value::from(format!("{joueur}.team")))]));
        equipe.set("type", mapv(vec![("id", Value::Int(TYPE_EQUIPE))]));
        let rm = self.greffer(&g, rm, dedans, vec![])?;
        vider(&mut self.o.t, rm);
        sd_set(&mut self.o.t, rm, "Mappings", Value::List(vec![pers, personne, equipe]));

        let cote = tete - 2.0 * bord;
        let taille = || css! { "width" => cote, "height" => cote, "flex-shrink" => 0 };
        // 2 modèles de FM s'appellent PlayerPortraitCell : celui du nuage a le bouton (clic = fiche du joueur)
        let s = self.c.l.ouvrir_si("PlayerPortraitCell", &|t| a_nom(t, "CellButton"))?.ok_or_else(|| absent("#CellButton"))?;
        let b = premier(&s.t, None, |r| s.t.nom(r) == "CellButton").ok_or_else(|| absent("#CellButton"))?;
        let bt = self.greffer(&s, b, rm, vec![])?;
        vider(&mut self.o.t, bt);
        sd_set(&mut self.o.t, bt, "name", Value::from(format!("{PREFIXE}Bouton")));
        poser_classes(&mut self.o.t, bt, &[]);
        let nu = css! {
            "min-width" => 0, "min-height" => 0, "padding-top" => 0, "padding-right" => 0, "padding-bottom" => 0,
            "padding-left" => 0, "border-top-width" => 0, "border-right-width" => 0, "border-bottom-width" => 0,
            "border-left-width" => 0,
        };
        self.style(bt, fus(fus(taille(), nu), marges(0.0)))?;
        let (i, ph) = self.trouver("ScatterChartPlayerTeamGeometryTooltip", "PersonPicture", |t, r| t.template_alias(r) == "PersonPicture")?;
        let photo = self.greffer(&i, ph, bt, vec![])?;
        regle_vide(&mut self.o.t, photo);
        self.style(photo, taille())?;
        Ok(dehors)
    }

    /// nuage de la fiche (bouton Data) : la tête du joueur affiché par-dessus son point ; rien ailleurs
    fn dh_joueur_fiche(&mut self) -> Result<()> {
        let zone = self.du_nom(None, "player-binding")?;
        let racine = self.cherche(None, "paramètres du point", |t, r| {
            t.sd(r).and_then(|d| d.get("Parameters")).and_then(Value::as_list).is_some_and(|l| l.iter().any(|p| txt(p, "name") == "ourteam"))
        });
        let ajout = |l: &mut Vec<Value>| -> Result<()> {
            let mut p = l.iter().find(|p| txt(p, "name") == "ourteam").cloned().ok_or_else(|| absent("paramètre ourteam"))?;
            p.set("name", Value::from(JOUEUR_FICHE));
            p.set("type", mapv(vec![("id", Value::Int(TYPE_PERSONNE))]));
            l.push(p);
            Ok(())
        };
        match racine {
            Ok(r) => ajout(self.o.t.sd_mut(r).and_then(|d| d.get_mut("Parameters")).and_then(Value::as_list_mut).ok_or_else(|| absent("paramètres"))?)?,
            // en composant de la racine (BindingRoot)
            Err(_) => {
                let comps: Vec<i64> = self.o.t.parcours(None).into_iter()
                    .flat_map(|r| self.o.t.sd(r).and_then(|d| d.get("m_components")).and_then(Value::as_list).map(<[Value]>::to_vec).unwrap_or_default())
                    .filter_map(|c| c.get("rid").and_then(Value::as_i64)).collect();
                let c = comps.into_iter().find(|&c| self.o.t.type_ref(c).is_some_and(|x| x.starts_with("BindingRootComponent")))
                    .ok_or_else(|| absent("BindingRoot du point"))?;
                ajout(self.o.t.reference_mut(c).and_then(|x| x.get_mut("data")).and_then(|d| d.get_mut("Parameters"))
                    .and_then(Value::as_list_mut).ok_or_else(|| absent("paramètres"))?)?;
            }
        }
        let v = visible_identique(&mut self.o, self.src, zone, "data.Player.UniqueId", &format!("{JOUEUR_FICHE}.UniqueId"), &format!("{PREFIXE}Fiche"))?;
        // absolu et centré : la taille du point ne change pas
        let moitie = -TETE_FICHE / 2.0;
        self.style(v, css! {
            "position" => "absolute", "left" => pct(50.0), "top" => pct(50.0), "width" => TETE_FICHE, "height" => TETE_FICHE,
            "margin-left" => moitie, "margin-top" => moitie,
        })?;
        let dehors = self.dh_tete_de(v, None, "data.Player", TETE_FICHE, CERCLE_FICHE, "FicheTete")?;
        garder_classes(&mut self.o.t, dehors, |c| c != ACCENT);
        self.style(dehors, css! { "background-color" => COULEUR_FICHE })
    }

    fn dh_point_grand(&mut self) -> Result<()> {
        let (sw, autre, nous) = aiguillage_equipe(&self.o.t, "person.team")?;
        self.style(autre, css! { "width" => POINT, "height" => POINT, "opacity" => POINT_OPACITE })?;
        self.o.t.retirer(nous);
        self.dh_tete(sw, Some(1), "data.Player")?;
        // équipes : même aiguillage que le petit point de FM ; logo nu pour les autres, cerclé pour nous
        let s = self.source(POINT_SIMPLE)?;
        let logo = self.cherche(None, "TeamIcon24px", |t, r| t.template_alias(r) == "TeamIcon24px")?;
        let boite = self.o.t.parent_de(logo).ok_or_else(|| absent("TeamIcon24px"))?;
        let sw = self.o.t.cloner_externe(&s.t, aiguillage_equipe(&s.t, "team")?.0, boite, Some(0))?;
        self.o.t.retirer_styles(sw);
        vider(&mut self.o.t, sw);
        let centre = || css! { "align-items" => "center", "justify-content" => "center" };
        let c = self.boite_en(sw, centre(), &[], &format!("{PREFIXE}Equipe0"), None)?;
        self.o.t.cloner(logo, c, None)?;
        let c = self.boite_en(sw, centre(), &[], &format!("{PREFIXE}Equipe1"), None)?;
        let dedans = self.dh_cercle(c, None, 34.0, CERCLE, &format!("{PREFIXE}Logo"))?.1;
        self.o.t.deplacer(logo, dedans, None)?;
        self.dh_joueur_fiche()
    }

    fn dh_point_simple(&mut self) -> Result<()> {
        for chemin in ["person.team", "team"] {
            let (_, autre, nous) = aiguillage_equipe(&self.o.t, chemin)?;
            self.style(autre, css! { "opacity" => POINT_OPACITE })?;
            regle_vide(&mut self.o.t, nous); // garde la classe d'accent de FM
            self.style(nous, fus(rond(14.0), css! { "position" => "absolute", "left" => -2, "top" => -2 }))?; // boîte : 10 px
        }
        Ok(())
    }

    /// point du grand graphique et mots des coins ; xName / yName lus par son infobulle : renvois du graphique ouvert
    fn dh_grand_point(&mut self) -> Result<()> {
        let g = self.cherche(None, "FMScatterChart", |t, r| typ(t, r) == "FMScatterChart")?;
        if let Some(d) = self.o.t.sd_mut(g) {
            poser(d, &["DataPointTemplate", "m_AssetGUID"], Value::from(GUID_POINT_GRAND));
            d.set("ShowQuadrantLabels", Value::Int(1));
            d.set("ShowQuadrantLabels_UxmlAttributeFlags", Value::Int(1));
        }
        let (s, sg) = self.trouver("ScatterGraphBlock_12x8", "FMScatterChart", |t, r| typ(t, r) == "FMScatterChart")?;
        let maps = s.t.parent_de(sg).map(|p| mappings(&s.t, p)).filter(|m| !m.is_empty()).ok_or_else(|| absent("noms des axes"))?;
        let m = self.cherche(None, "BindingRemapper", |t, r| typ(t, r) == "BindingRemapper")?;
        let p = self.o.t.parent_de(g).ok_or_else(|| absent("FMScatterChart"))?;
        let i = crate::hierarchie::index_de(&self.o.t, p, g);
        let rm = self.o.t.cloner_simple(m, p, Some(i))?;
        sd_set(&mut self.o.t, rm, "Mappings", Value::List(maps));
        sd_set(&mut self.o.t, rm, "name", Value::from(format!("{PREFIXE}Axes")));
        fixer_classes(&mut self.o.t, rm, &["flex-grow-class"]);
        self.o.t.deplacer(g, rm, None)
    }

    fn dh_tuile_4x4(&mut self) -> Result<()> {
        self.dh_grand_point()?;
        let boite = self.du_nom(None, "scatter_chart")?;
        let texte = self.cherche(None, "résumé", |t, r| {
            t.nom(r) == "text" && t.liaison(r, "TextBinding").as_deref() == Some("graph.PerformanceSummary")
        })?;
        let parent = self.o.t.parent_de(boite).ok_or_else(|| absent("#scatter_chart"))?;
        self.style(boite, css! {
            "height-mot-cle" => AUTO, "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-height" => GRAPHE_MIN,
            "margin-bottom" => 0,
        })?;
        garder_classes(&mut self.o.t, boite, |c| c != "flex-no-shrink-class");
        for (axe, avant, css) in [
            ("Y", 0, css! { "margin-bottom" => 2 }),
            ("X", 1, css! { "margin-top" => 2, "margin-bottom" => 6, "align-self" => "flex-end" }),
        ] {
            let i = crate::hierarchie::index_de(&self.o.t, parent, boite) + avant;
            let chemin = format!("graph.{axe}axisData.StatNameLabel");
            let r = crate::staff::text_direct(&mut self.o.t, texte, parent, &chemin, Some(i))?;
            sd_set(&mut self.o.t, r, "name", Value::from(format!("{PREFIXE}{axe}")));
            fixer_classes(&mut self.o.t, r, &["body-sm", "global-text-primary", "sitext-hover-cursor"]);
            self.style(r, fus(css! { "flex-shrink" => 0 }, css))?;
        }
        self.style(texte, css! { "max-height" => 36, "flex-shrink" => 0, "margin-bottom" => 0 })
    }

    fn dh_mots_coins(&mut self) -> Result<()> {
        let c = cadre(&self.o.t).ok_or_else(|| absent("cadre"))?;
        ajouter_classes(&mut self.o.t, c, &[MOTS]);
        for nom in ["FirstLabel", "SecondLabel"] {
            let r = self.du_nom(None, nom)?;
            self.style(r, css! { "background-color" => FOND_MOT })?;
        }
        Ok(())
    }

    /// tête et nom en haut à droite, hors de la rangée (absolu), seulement si le radar est celui d'un joueur
    fn dh_radar_4x4(&mut self) -> Result<()> {
        const JOUEUR: &str = "polygonobservation.Player";
        let contenu = self.du_nom(None, "radar-content")?;
        let texte = self.cherche(None, "texte", |t, r| typ(t, r) == "SIText" && t.sd(r).is_some_and(|d| d.get("TextBinding").is_some()))?;
        let v = visible_direct(&mut self.o, self.src, contenu, JOUEUR, false, &format!("{PREFIXE}Joueur"))?;
        self.style(v, css! { "position" => "absolute", "right" => 0, "top" => 0, "align-items" => "flex-end" })?;
        self.dh_tete(v, None, JOUEUR)?;
        let n = crate::staff::text_direct(&mut self.o.t, texte, v, &format!("{JOUEUR}.Name"), None)?;
        sd_set(&mut self.o.t, n, "name", Value::from(format!("{PREFIXE}Nom")));
        fixer_classes(&mut self.o.t, n, &["body-sm", "global-text-primary"]);
        self.style(n, css! { "margin-top" => 2 })
    }

    /// nom de la stat : 2 lignes au lieu d'une ligne coupée à 55 px (nom complet au survol, comme FM)
    fn dh_etiquette(&mut self) -> Result<()> {
        let r = self.du_nom(None, "Label")?;
        garder_classes(&mut self.o.t, r, |c| !["spider-chart-comparison-label--truncate", "heading-small-14px"].contains(&c));
        ajouter_classes(&mut self.o.t, r, &["body-sm"]);
        self.style(r, css! { "max-width" => STAT.0, "max-height" => STAT.1, "white-space" => "normal" })
    }

    /// règle « .notre-classe .cible » dans la feuille du modèle
    fn dh_regle(&mut self, classe: &str, cible: &str, prop: (i64, i64, Value)) -> Result<()> {
        let c = cadre(&self.o.t).ok_or_else(|| absent("cadre"))?;
        brancher_feuille(&mut self.o, c);
        let i = self.o.f.ajouter_regle(&[(prop.0, String::new(), vec![(prop.1, prop.2)])])?;
        selecteur(&mut self.o, i, 20, &[&[(classe, 3)], &[(cible, 3)]]);
        Ok(())
    }

    fn dh_onglet(&mut self, classe: &str, colonnes: Option<i64>, largeur: f64) -> Result<()> {
        let g = self.cherche(None, "GridSelector", |t, r| typ(t, r) == "GridSelector")?;
        if let Some(n) = colonnes {
            sd_set(&mut self.o.t, g, "Columns", Value::Int(n));
        }
        sd_set(&mut self.o.t, g, "FixedElementSize", Value::Float(largeur));
        let px = mapv(vec![("unit", Value::Int(1)), ("value", Value::Float(HAUTEUR_TUILE))]);
        let id = crate::styles::propriete("height").map(|p| p.0).ok_or_else(|| absent("height"))?;
        self.dh_regle(classe, "tile-content", (id, 3, px))
    }

    fn dh_legende(&mut self) -> Result<()> {
        let titre = self.cherche(None, "#Header > #Title", |t, r| {
            t.nom(r) == "Title" && t.parent_de(r).and_then(|p| t.parent_de(p)).is_some_and(|p| t.nom(p) == "Header")
        })?;
        let resume = self.cherche(None, "résumé", |t, r| {
            t.liaison(r, "TextBinding").as_deref() == Some("graph.PerformanceSummaryExtended")
        })?;
        let texte = self.tx(
            "Cerclé : ton club. En gris ou sans cercle : les autres.",
            "Circled: your club. Grey or without a circle: the others.",
        );
        let parent = self.o.t.parent_de(titre).ok_or_else(|| absent("#Title"))?;
        let r = crate::staff::text_static(&mut self.o.t, resume, parent, &texte, None)?;
        sd_set(&mut self.o.t, r, "name", Value::from(NOM_LEGENDE));
        fixer_classes(&mut self.o.t, r, &["body-sm", "global-text-secondary"]);
        Ok(())
    }

    fn dh_modele(&mut self, modele: &str, classe: &str) -> Result<()> {
        match modele {
            POINT_GRAND => self.dh_point_grand(),
            POINT_SIMPLE => self.dh_point_simple(),
            "ScatterGraphTile_4x4" => self.dh_tuile_4x4(),
            "ScatterGraphTile_8x4" => self.dh_grand_point(),
            "ScatterQuadrantLegend" => self.dh_mots_coins(),
            "SpiderGraph-large" => {
                let r = self.du_nom(None, "states-templates-4x4-empty-0")?;
                self.style(r, css! { "height-mot-cle" => AUTO, "min-height" => 200, "flex-shrink" => 1 })
            }
            "RadarSpiderGraphTile_4x4" => self.dh_radar_4x4(),
            "SpiderChartColourGradedLabel_14px_Short" => self.dh_etiquette(),
            "ScatterGraphBlock_12x8" | "ScatterGraphBlock_8x8" => self.dh_legende(),
            "TeamReportSetPiecesAnalyticsBlock_20x4" => {
                let r = self.cherche(None, "StreamedObjectList", |t, r| typ(t, r) == "StreamedObjectList")?;
                sd_set(&mut self.o.t, r, "FixedElementSize", Value::Float(CPA_LARGEUR));
                Ok(())
            }
            m => match ONGLETS.iter().find(|x| m.ends_with(x.0)) {
                Some(&(_, colonnes, largeur)) => self.dh_onglet(classe, colonnes, largeur),
                // petites tuiles (312 px de haut) : mots des coins cachés
                None => self.dh_regle(classe, MOTS, (OPACITE, 2, Value::Int(0))),
            },
        }
    }
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let classe = c.version(MARQUES[0].trim_end_matches("-v"), VERSION);
    let (mut msgs, mut ecrits, mut deja) = (Vec::new(), Vec::new(), 0);
    let src = c.sources()?;
    for m in MODELES {
        // un modèle changé par une mise à jour du jeu reste comme FM, les autres sont posés
        let Some(o) = c.l.ouvrir(m, false)? else {
            msgs.push(format!("{m} : introuvable, ignoré"));
            continue;
        };
        if cadre(&o.t).is_some_and(|r| o.t.classes(r).contains(&classe)) {
            deja += 1;
            continue;
        }
        let mut p = P::new(c.original(m, &marque)?, &src, c, PREFIXE);
        if let Err(e) = p.dh_modele(m, &classe) {
            msgs.push(format!("{m} : {e} (mise à jour du jeu ?), laissé comme FM"));
            if marque(&o.t) {
                ecrits.extend(ecrire(c.original(m, &marque)?, None)?);
            }
            continue;
        }
        let r = cadre(&p.o.t).ok_or_else(|| absent(m))?;
        ajouter_classes(&mut p.o.t, r, &[&classe]);
        ecrits.extend(ecrire(p.o, None)?);
    }
    msgs.push(if deja == MODELES.len() { "Centre des données moderne : déjà posé" } else { "Centre des données moderne : posé" }.into());
    Ok((true, msgs, ecrits))
}

pub fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    c.remettre(&MODELES, &marque)
}

/// coups de pied arrêtés en Grand : la rangée de tuiles prend 2 cases au texte du dessous
pub fn grille(a: &mut [Atelier], _o: &[Option<Atelier>], retirer: bool, _classique: bool) -> Result<Vec<String>> {
    let a = &mut a[0];
    let autre = || Ok(vec![format!("{GRILLE} : autre forme (mise à jour du jeu ?), laissée")]);
    let Some(pid) = a.par_nom(GRILLE) else { return autre() };
    let mut tt = a.lire(pid)?;
    let Some(l) = tt.get_mut("m_gridComponents").and_then(Value::as_list_mut) else { return autre() };
    let place = |id: &str| l.iter().position(|c| txt(c, "m_elementID") == id);
    let (Some(haut), Some(bas)) = (place("TeamReportSetPiecesAnalyticsBlock"), place("SetPieceDataInsights")) else { return autre() };
    let h = super::dynamique::loc(&l[haut], "height");
    if h + super::dynamique::loc(&l[bas], "height") != 8 {
        return autre();
    }
    let voulu = if retirer { 4 } else { CPA_CASES };
    if h == voulu {
        return Ok(vec![]);
    }
    for k in [["m_location", "height"], ["m_minSize", "y"], ["m_maxSize", "y"]] {
        poser(&mut l[haut], &k, Value::Int(voulu));
    }
    poser(&mut l[bas], &["m_location", "y"], Value::Int(voulu));
    poser(&mut l[bas], &["m_location", "height"], Value::Int(8 - voulu));
    poser(&mut l[bas], &["m_minSize", "y"], Value::Int(8 - voulu));
    a.poser(pid, tt);
    Ok(vec![format!("grille des coups de pied arrêtés : {}", if retirer { "remise comme FM" } else { "faite" })])
}
