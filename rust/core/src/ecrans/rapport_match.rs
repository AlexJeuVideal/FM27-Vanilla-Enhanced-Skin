//! Rapport d'un match joué refait (essai Python essai_rapport_match v8) : bandeau fixe (stade, équipes, buteurs, score, infos)
//! au-dessus de la GRILLE DE FM (⌄, échange et disposition gardée par FM). La grille (compositions, choix, nos tuiles) est posée
//! par `rapport_grille`. Une grille par taille d'affichage : Grand 21 colonnes (à 95 %), Moyen 25, Petit 30.
//! Nos 5 tuiles et 4 copies de lignes de FM = des modèles cités par rien ; les tuiles de FM sont incluses telles quelles (elles
//! servent aussi pendant le match).

use super::histoire::{souple, EQUIPE, GRIS, GRIS_LIGNE};
use super::match_commun::*;
use super::portail;
use super::prets::RAPPORT;
use super::rapport_grille::{self as rg, titre_variable};
use super::*;
use crate::pouces::chemin_arg;
use crate::uiargs::arg_string;

const VERSION: i64 = 10;
const PREFIXE: &str = "UIPickerRapportMatch";
const ECART: f64 = 12.0;
/// px, à gauche et à droite du bandeau
const MARGE: f64 = 16.0;
const BANDEAU: f64 = 150.0;
/// px, bandeau en Grand, Moyen, Petit (en Petit la grille de FM laisse 80 px libres)
const HAUTEURS: [f64; 3] = [202.0, 202.0, 242.0];
/// px, grille remontée vers le bandeau (FM la centre dans la hauteur) ; en plus en Grand : 8 rangées à 95 % sont moins hautes
const REMONTEE: f64 = 12.0;
const REMONTEE_GRAND: f64 = 16.0;
/// Grand : FM met 20 colonnes de 82 px pour 1680 ; à 95 % il y en a 21, donc 3 au centre
const ZOOM_GRILLE: f64 = 0.95;
/// stats, analyste, événements : plus gros en Grand, à côté des tuiles de FM (échelle 1)
const ZOOM_PETITES: [Option<f64>; 3] = [Some(0.90), ZOOM[1], ZOOM[2]];
/// px, libellé des stats plus près de sa barre en Grand (14 lignes)
const SERRE: f64 = -6.0;
const COTE_PHOTO: f64 = 34.0;
/// px avant AGRANDI, nom d'un joueur sur le terrain (FM : 67)
const NOM_MAXI: f64 = 84.0;
const AGRANDI: f64 = 1.5;
/// px, joueurs à côté des cartes (FM : 256 au moins) ; liste étroite : choix, maillot ou numéro, tête et « i »
const LISTE: f64 = 236.0;
const LISTE_ZOOM: f64 = 0.9;
const LISTE_PASSES: f64 = 100.0;
const LISTE_CHALEUR: f64 = 104.0;
/// px, largeur maxi du terrain des cartes en Grand, Moyen, Petit
const TERRAINS: [f64; 3] = [408.0, 438.0, 505.0];
/// cartes superposées pour la chaleur de l'équipe, leur couleur, opacité du moins au plus présent
const JOUEURS: usize = 16;
const CHAUD: [f64; 3] = [1.0, 0.27, 0.08];
const FORCES: [f64; 6] = [0.0, 0.04, 0.10, 0.17, 0.25, 0.34];
const LEGENDE: [f64; 5] = [0.10, 0.25, 0.45, 0.65, 0.85];
const ONGLETS_HAUT: f64 = 40.0;
/// %, hauteur / largeur d'un terrain debout
const FORMAT: f64 = 146.4;

const MODELE: &str = "PastMatchTeamReport";
const RENCONTRE: i64 = 1718188148;
const MATCH: i64 = 1835103331;
const CARTE_TIRS: i64 = 2036811586;
const CARTE_POSITIONS: i64 = 1700279375;
const CARTE_ZONES: i64 = 1278767938;
const SELECTION_JOUEUR: i64 = 930179183;
const CARTE_CHALEUR: i64 = 1749627449;
const ZONES_FM: (&str, &str) = ("TeamActionZonesMapTile_4x6_4x8", "dbb12ec17f5da9f4a92c7d570bb8e4c7");
const TIRS_FM: (&str, &str) = ("TeamShotMapTile_4x8", "e053474ade0b88c4f84dc60c4e25c2ce");
/// buts, penaltys, rouges de chaque côté (résultats d'une compétition)
const BUTEURS: &str = "CompetitionFixturesToolBlock_Row_Child";
const COMPO: &str = "TeamFormationAdaptiveBlock";
const PASSES: &str = "PassMapMatch_Block";
const CHALEUR: &str = "HeatMapsMatch_Block";
const POSITIONS: &str = "AveragePositionsMapBlock";
/// joueur sur le terrain, match joué (maillot, note, rôle, but, carton)
const TERRAIN: &str = "27f358854bccd54408d274f5c58c3091";
/// tuile de FM que seule la liste de cette page propose : « i » posé dedans
const MEILLEURS: &str = "TopPerformers_4x2";
const BALLON: &str = "possessionmode";
const MAILLOTS: &str = "maillotsaffiches";
const VUE: &str = "vuechaleur";
const NOM_LIBELLE: &str = "UIPickerRapportMatch-Libelle";
const NOM_TERRAIN: &str = "UIPickerRapportMatch-Terrain";
const CL_EQUIPE: &str = "uipicker-chaleur-equipe";
const CL_LISTE: &str = "uipicker-liste-etroite";
/// élément n d'une liste (s'il existe) : modèle qui s'en sert, sa fonction, celle que nous appelons
const ELEMENT: (&str, &str, &str) = ("TransferBlockMainFrame", "21ee6b430323a494099e32901c5497cb", "1f968d66d61c9a443ae9625b7a6ef5e3");
const FORT_MD: [&str; 4] = ["body-md-strong", "global-text-primary", "content-no-wrap", "content-ellipsis"];

/// copie d'un modèle que FM partage avec d'autres écrans (dont le match), avec « i » devant chaque nom
struct Ligne {
    quoi: &'static str,
    /// modèle libre et son guid
    modele: &'static str,
    guid: &'static str,
    de: &'static str,
}
const COPIES: [Ligne; 4] = [
    Ligne { quoi: "terrain", modele: "YouthPerformanceTeamRow", guid: "07826cd04f17c234b8f806c953aef259", de: "TacticsPastMatchPositionFilled" },
    Ligne { quoi: "evenement", modele: "GlobalSearchResultsNameCell", guid: "d8cc8e285676d7a47ac9a2e59d30411c", de: "MatchEventsRow" },
    Ligne { quoi: "buteur-domicile", modele: "ThreeColumnCreditsRow", guid: "033bdbd267434524b919b74d3a284dd4", de: "CompetitionFixturesToolBlock_Row_Child_HomeEventInfos_Row" },
    Ligne { quoi: "buteur-exterieur", modele: "SubtitleNamesCreditsRow", guid: "ff3bf1edcec41ea4497505ece701a58c", de: "CompetitionFixturesToolBlock_Row_Child_AwayEventInfos_Row" },
];

fn guid_copie(quoi: &str) -> &'static str {
    COPIES.iter().find(|c| c.quoi == quoi).map_or("", |c| c.guid)
}

fn modeles() -> Vec<&'static str> {
    [MODELE].into_iter().chain(rg::TUILES.iter().map(|x| x.modele)).chain(COPIES.iter().map(|c| c.modele)).chain([MEILLEURS]).collect()
}

/// chemin `ancien` -> `nouveau` dans les arguments d'une fonction de FM
fn autre_chemin(f: &mut Value, ancien: &str, nouveau: &str) -> Result<()> {
    let mut args = arguments_de(f)?;
    let mut n = 0;
    for a in args.iter_mut() {
        if arg_string(a).as_deref() == Some(ancien) {
            *a = valeur(a, &chemin_arg(nouveau))?;
            n += 1;
        }
    }
    if n == 0 {
        return Err(absent(format!("argument {ancien}")));
    }
    poser_arguments(f, &args);
    Ok(())
}

/// événement « possessionmode = valeur » de FM (longueurs en 4 octets, imbriquées), vers une autre variable
fn vers_variable(o: &[u8], nom: &str) -> Result<Vec<u8>> {
    let quoi = || absent("bouton avec / sans ballon : événement");
    let bloc = |n: &str| [&[1u8][..], &chemin_arg(n)].concat();
    let (ancien, neuf) = (bloc(BALLON), bloc(nom));
    let entier = |i: usize| o.get(i..i + 4).map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let vus: Vec<usize> = o.windows(ancien.len()).enumerate().filter(|(_, w)| *w == ancien).map(|(i, _)| i).collect();
    let &[i] = vus.as_slice() else { return Err(quoi()) };
    if i < 13 || entier(i - 4) != Some(ancien.len() as i32) || entier(5) != Some(o.len() as i32 - 9) {
        return Err(quoi());
    }
    let mut v = [&o[..i - 4], &(neuf.len() as i32).to_le_bytes(), &neuf, &o[i + ancien.len()..]].concat();
    let n = v.len() as i32 - 9;
    v[5..9].copy_from_slice(&n.to_le_bytes());
    Ok(v)
}

fn evenement_plein(sd: &Value) -> bool {
    va(sd, &["Events", "m_bytes"]).and_then(octets).is_some_and(|b| !b.is_empty())
}

/// joueur dont ce texte écrit le nom
fn chemin_nom(t: &Modele, r: i64) -> Option<String> {
    let chemin = t.liaison(r, "TextBinding").filter(|_| typ(t, r) == "SIText")?;
    let (joueur, fin) = chemin.rsplit_once('.')?;
    ["initialsurname", "shirtname"].contains(&fin.to_lowercase().as_str()).then(|| joueur.to_string())
}

impl P<'_> {
    // ---------- briques
    /// tuile de FM incluse telle quelle, qui remplit sa place
    fn r_fm(&mut self, parent: i64, (modele, guid): (&str, &str), maps: &[(&str, &str, i64)]) -> Result<()> {
        let rm = self.cellule(parent, modele, guid, maps, fus(pleine(), css! { "overflow" => "hidden" }))?;
        let c = *self.o.t.enfants(rm).last().ok_or_else(|| absent(modele))?;
        self.style(c, pleine())
    }

    /// parent de l'élément nommé, copié
    fn r_dessus(&mut self, modele: &str, nom: &str, parent: i64, css: Css) -> Result<i64> {
        let (s, r) = self.trouver(modele, &format!("#{nom}"), |t, r| t.nom(r) == nom)?;
        let r = s.t.parent_de(r).ok_or_else(|| absent(format!("{modele} : #{nom}")))?;
        self.greffer(&s, r, parent, css)
    }

    /// « i » puis le nom, qui rétrécit
    fn r_nom(&mut self, parent: i64, chemin: &str, classes: &[&str], css: Css, modele: (&str, &str)) -> Result<()> {
        let base = css! { "flex-direction" => "row", "align-items" => "center", "flex-shrink" => 0, "max-width" => pct(100.0) };
        let lg = self.boite(parent, fus(base, css), &[])?;
        self.w_info(lg, chemin, None, modele)?;
        self.texte_lie(&format!("{chemin}.Name"), lg, classes, css! { "flex-shrink" => 1, "min-width" => 0 })?;
        Ok(())
    }

    fn r_dedans(&self, racine: i64, nom: &str) -> Result<i64> {
        self.hi_sous(racine, &format!("carte de FM : {nom}"), |t, r| t.nom(r) == nom)
    }

    fn r_type(&self, racine: i64, ty: &str) -> Result<i64> {
        self.hi_sous(racine, &format!("carte de FM : {ty}"), |t, r| typ(t, r) == ty)
    }

    fn r_index(&self, r: i64) -> Result<(i64, usize)> {
        let p = self.o.t.parent_de(r).ok_or_else(|| absent("carte de FM"))?;
        Ok((p, crate::hierarchie::index_de(&self.o.t, p, r)))
    }

    // ---------- le bandeau
    fn r_bandeau(&mut self, parent: i64) -> Result<()> {
        let tu = self.tuile(parent, fus(css! { "padding" => 0, "margin-bottom" => 0, "overflow" => "hidden" }, pleine()))?;
        self.w_fond(tu)?;
        let haut = self.w_ligne(tu, css! { "align-items" => "center", "padding-left" => 20, "padding-right" => 20 })?;
        let coach = |chemin: &'static str| {
            move |p: &mut Self, c: i64| p.r_nom(c, chemin, &GRIS_LIGNE, css! { "margin-top" => 4 }, INFO_STAFF)
        };
        self.w_equipe(haut, DOM, 2.0, coach("fixture.HomeTeamManager"))?;
        self.r_buteurs(haut, "HomeEventInfos", "buteur-domicile")?;
        let css = css! { "flex-shrink" => 0, "align-items" => "center", "min-width" => 190, "margin-left" => 18, "margin-right" => 18 };
        let c = self.colonne(haut, css)?;
        self.texte_lie("fixture.Result", c, &GROS_LIGNE, css! { "font-size" => 60, "text-align" => "middle-center" })?;
        self.nomme("MatchResult", "SIVisible_IsSecondLeg", c, vec![])?;
        self.r_buteurs(haut, "AwayEventInfos", "buteur-exterieur")?;
        self.w_equipe(haut, EXT, 2.0, coach("fixture.AwayTeamManager"))?;
        self.r_infos(tu)
    }

    /// liste de FM (icône, nom cliquable, minute) ; elle défile s'il y en a beaucoup
    fn r_buteurs(&mut self, parent: i64, donnee: &str, quoi: &str) -> Result<()> {
        let css = css! { "height" => BANDEAU - 20.0, "flex-direction" => "column", "justify-content" => "center" };
        let b = self.boite(parent, fus(souple(), css), &[])?;
        let css = css! { "align-self" => "stretch", "flex-shrink" => 1, "min-height" => 0 };
        let r = self.copier(BUTEURS, donnee, b, css, |t, r| {
            typ(t, r) == "StreamedObjectList" && t.liaison(r, "Binding").as_deref() == Some(&format!("row.{donnee}"))
        })?;
        if let Some(sd) = self.o.t.sd_mut(r) {
            poser(sd, &["Binding", "m_direct", "Path", "m_path"], Value::from(format!("fixture.{donnee}").as_str()));
            poser(sd, &["RowTemplate", "m_AssetGUID"], Value::from(guid_copie(quoi)));
        }
        garder_classes(&mut self.o.t, r, |c| !c.starts_with("padding-"));
        Ok(())
    }

    fn r_infos(&mut self, tu: i64) -> Result<()> {
        let cede = || css! { "flex-shrink" => 1, "min-width" => 0 };
        let lg = self.w_infos(tu)?;
        let texte = self.tx("Date", "Date");
        let v = self.w_case(lg, &texte)?;
        self.texte_de("MatchResult", "Saturday 5th January 2024", v, &FORT_LIGNE, cede())?;
        self.texte_lie("fixture.KickoffTime", v, &FORT, css! { "margin-left" => 6, "flex-shrink" => 0 })?;
        self.w_competition(lg)?;
        let texte = self.tx("Stade", "Stadium");
        let v = self.w_case(lg, &texte)?;
        self.texte_lie("fixture.Stadium.Name", v, &FORT_LIGNE, cede())?;
        let texte = self.tx("Affluence", "Attendance");
        let v = self.w_case(lg, &texte)?;
        self.texte_lie("fixture.Attendance", v, &FORT, css! { "margin-right" => 6, "flex-shrink" => 0 })?;
        self.texte_de("MatchResultHeader", "--,--- seats", v, &GRIS_LIGNE, cede())?;
        let texte = self.tx("Supporters visiteurs", "Away fans");
        let v = self.w_case(lg, &texte)?;
        self.texte_de("FixtureInfo", "AwayAttendance", v, &FORT_LIGNE, cede())?;
        let texte = self.tx("Météo", "Weather");
        let v = self.w_case(lg, &texte)?;
        self.nomme("MatchResult", "WeatherIcon", v, css! { "flex-shrink" => 0 })?;
        self.texte_de("MatchResult", "Weather", v, &FORT_LIGNE, cede())?;
        const HOMME: &str = "fixture.PlayerOfTheMatch";
        let css = css! { "flex-grow" => 1.3, "border-left-width" => 1, "border-color" => TUILE_LISERE };
        let case = self.boite(lg, fus(souple(), css), &[])?;
        let v = self.hi_si(case, HOMME, false, souple())?;
        let css = css! { "flex-direction" => "row", "align-items" => "center", "padding-left" => 16, "padding-right" => 16 };
        let rang = self.boite(v, fus(souple(), css), &[])?;
        self.w_photo(rang, HOMME, COTE_PHOTO, css! { "margin-right" => 10 })?;
        let c = self.colonne(rang, souple())?;
        let texte = self.tx("Homme du match", "Player of the match");
        self.texte_fixe(&texte, c, &GRIS_LIGNE, vec![])?;
        self.r_nom(c, HOMME, &FORT_LIGNE, vec![], INFO_JOUEUR)?;
        self.cellule(rang, NOTE.0, NOTE.1, &[("binding", "fixture.PlayerOfTheMatchRating", 0)], css! { "margin-left" => 8 })?;
        Ok(())
    }

    // ---------- une équipe : tactique et cartes
    /// sélecteur, « Stats avancées », et sous eux la tactique ou une carte, à la même place
    fn r_equipe(&mut self, parent: i64, cote: &str, domicile: &str) -> Result<()> {
        let equipe = format!("fixture.{cote}Team");
        let css = css! { "margin-bottom" => 0, "padding" => 10, "overflow" => "hidden" };
        let tu = self.tuile(parent, fus(pleine(), css))?;
        // variables et réglages du bloc de FM (avec / sans ballon, maillots de l'équipe) ; son contenu est remis en place dessous
        let ce = self.copier(COMPO, "ComponentElement", tu, souple(), |t, r| typ(t, r) == "ComponentElement")?;
        let zone = self.o.t.enfants(ce).into_iter().find(|&r| self.o.t.nom(r) == "reportteamremapper");
        let zone = zone.ok_or_else(|| absent(format!("{COMPO} : #reportteamremapper")))?;
        vider(&mut self.o.t, zone);
        self.style(zone, souple())?;
        let noms = [
            self.tx("Tactique", "Tactics"), self.tx("Passes", "Passes"), self.tx("Chaleur", "Heat"), self.tx("Positions", "Positions"),
            self.tx("Zones", "Zones"), self.tx("Tirs", "Shots"),
        ];
        let css = css! { "position" => "absolute", "top" => 0, "left" => 0, "height" => 32, "align-items" => "center" };
        let pages = self.q_onglets(zone, &noms, css, ONGLETS_HAUT)?;
        for &page in &pages[1..] {
            // bouton « Load Graphs » de FM, tant que les cartes d'un match revoyable ne sont pas chargées
            let v = self.hi_si(page, "fixture.IsViewablePastMatch", false, css! { "flex-shrink" => 0, "align-items" => "center" })?;
            self.r_dessus("ViewHighlightsButton", "loadMatchContainer", v, css! { "margin-right" => 0, "margin-bottom" => 8 })?;
        }
        self.r_tactique(pages[0])?;
        self.r_passes(pages[1])?;
        self.r_chaleur(pages[2], cote, domicile)?;
        self.r_positions(pages[3], cote)?;
        for &page in &pages[4..] {
            let rang = self.rangee(page, css! { "margin-bottom" => 4 })?;
            self.r_stats_avancees(rang)?;
        }
        self.r_fm(pages[4], ZONES_FM, &[("team", &equipe, EQUIPE), ("actionzonesmap", "fixture.ActionZonesVisualisation", CARTE_ZONES)])?;
        let (cle, tirs) = (format!("{equipe}.KeyPlayer"), format!("fixture.{cote}ShotMap"));
        let maps = [
            ("team", equipe.as_str(), EQUIPE), ("pinTargetHandlerPlayer", &cle, TYPE_PERSONNE), ("pinTargetHandlerTeam", &equipe, EQUIPE),
            ("shotmapreference", &tirs, CARTE_TIRS),
        ];
        self.r_fm(pages[5], TIRS_FM, &maps)
    }

    /// bouton « Stats avancées » au bout d'une ligne de boutons
    fn r_stats_avancees(&mut self, rang: i64) -> Result<()> {
        self.boite(rang, css! { "flex-grow" => 1, "flex-shrink" => 1 }, &[])?;
        let (s, r) = self.trouver(COMPO, "#statsViewButton", |t, r| t.nom(r) == "statsViewButton")?;
        let ev = s.t.sd(r).and_then(|d| d.get("Events")).cloned().ok_or_else(|| absent("Stats avancées"))?;
        let texte = self.tx("Stats avancées", "Advanced stats");
        self.r_bouton(rang, &texte, ev, css! { "margin-left" => 8 })
    }

    fn r_bouton(&mut self, parent: i64, texte: &str, ev: Value, css: Css) -> Result<()> {
        let b = self.nomme(COMPO, "statsViewButton", parent, css! { "flex-shrink" => 0 })?;
        sd_set(&mut self.o.t, b, "name", Value::from(""));
        sd_set(&mut self.o.t, b, "Events", ev);
        poser_classes(&mut self.o.t, b, &["buttons-button-base-default"]);
        vider(&mut self.o.t, b);
        self.texte_fixe(texte, b, &["label-md", "content-no-wrap", "sitext-hover-cursor"], vec![])?;
        self.style(b, css)
    }

    /// ce que fait le clic sur le titre de cette tuile de FM : ouvrir sa carte
    fn r_ouvrir(&self, tuile: &str) -> Result<Value> {
        let s = self.source(tuile)?;
        for r in s.t.parcours(None) {
            for o in s.t.elem(r).and_then(|e| e.get("m_SerializedDataOverride")).and_then(Value::as_list).unwrap_or(&[]) {
                let d = va(o, &["m_SerializedData", "rid"]).and_then(Value::as_i64).and_then(|n| s.t.reference(n)).and_then(|x| x.get("data"));
                if let Some(ev) = d.filter(|d| evenement_plein(d)).and_then(|d| d.get("Events")) {
                    return Ok(ev.clone());
                }
            }
        }
        Err(absent(format!("{tuile} : ouverture de la carte")))
    }

    /// ligne « Agrandir | … | Stats avancées », à la place du titre de la carte (déjà dit par l'onglet et le bandeau)
    fn r_agrandir(&mut self, racine: i64, tuile: &str, maillots: bool) -> Result<i64> {
        let tete = self.r_dedans(racine, "fixture-details-frame")?;
        vider(&mut self.o.t, tete);
        let css = css! {
            "flex-direction" => "row", "justify-content" => "flex-start", "align-items" => "center", "align-self" => "stretch",
            "flex-shrink" => 0, "min-height" => 32, "margin-bottom" => 4,
        };
        self.style(tete, css)?;
        let (texte, ev) = (self.tx("Agrandir", "Expand"), self.r_ouvrir(tuile)?);
        self.r_bouton(tete, &texte, ev, css! { "margin-right" => 12 })?;
        if maillots {
            let noms = [self.tx("Maillots", "Shirts"), self.tx("Carte seule", "Map only")];
            self.r_choix(tete, MAILLOTS, Some(&noms))?;
        }
        self.r_stats_avancees(tete)?;
        Ok(tete)
    }

    /// blocs de FM faits pour une grande carte : sans leurs marges ni leur logo, à la taille de la place
    fn r_aere(&mut self, racine: i64) -> Result<()> {
        for r in self.o.t.parcours(Some(racine)) {
            if self.o.t.sd(r).is_none() {
                continue;
            }
            let (nom, cl) = (self.o.t.nom(r), self.o.t.classes(r));
            if nom == "ui-concepts-fm-logo_large" {
                self.o.t.retirer(r);
            } else if ["block", "pass-map-block-inlay-background", "sibutton-background-colour"].iter().any(|c| cl.iter().any(|x| x == c))
                || nom.ends_with("main-frame")
                || nom.ends_with("visuals-frame")
            {
                garder_classes(&mut self.o.t, r, |c| {
                    !["padding", "margin", "tile-states", "block", "flex-"].iter().any(|d| c.starts_with(d)) && !c.contains("background")
                });
                self.style(r, pleine())?;
            } else if nom.ends_with("keys-frame") {
                self.style(r, css! { "flex-shrink" => 0, "flex-wrap" => "wrap", "margin-top" => 6 })?;
            }
        }
        Ok(())
    }

    /// le terrain d'abord ; à gauche les joueurs, sans leur nom (il ne tient pas) ; rend (rangée, terrain)
    fn r_liste_et_terrain(&mut self, racine: i64, largeur: f64) -> Result<(i64, i64)> {
        let (liste, terrain) = (self.r_dedans(racine, "player-selection")?, self.r_dedans(racine, "pitch-visual-frame")?);
        let rang = self.o.t.parent_de(liste).ok_or_else(|| absent("carte de FM"))?;
        poser_classes(&mut self.o.t, rang, &["row-direction-normal"]);
        self.style(rang, fus(pleine(), css! { "justify-content" => "center", "margin-top" => 8 }))?;
        let css = css! { "width" => largeur, "flex-shrink" => 0, "align-self" => "stretch", "margin-right" => 8, "overflow" => "hidden" };
        let cadre = self.boite_en(rang, css, &[CL_LISTE], "", Some(0))?;
        let (id, ty) = crate::styles::propriete("opacity").ok_or_else(|| absent("opacity"))?;
        let props = vec![(id, vec![(ty, Value::Float(0.0))])];
        portail::regle(&mut self.o, &[(&format!(".{CL_LISTE}"), false), (".cell-primary-text", false)], props, None, 1)?;
        // mise en page à la largeur de FM (ses colonnes ne rétrécissent pas), coupée après le « i »
        let b = self.boite(cadre, fus(souple(), css! { "width" => pct(100.0), "min-width" => LISTE }), &[])?;
        self.o.t.deplacer(liste, b, None)?;
        fixer_classes(&mut self.o.t, liste, &["column-direction-normal"]); // FM : 50 % au plus
        regle_vide(&mut self.o.t, liste);
        self.w_zoomer(liste, LISTE_ZOOM)?;
        let x = self.r_dedans(liste, "PlayerTable")?;
        self.style(x, souple())?;
        let x = self.r_type(liste, "StreamedTable")?;
        self.style(x, souple())?;
        sd_set(&mut self.o.t, terrain, "name", Value::from(NOM_TERRAIN));
        fixer_classes(&mut self.o.t, terrain, &["column-direction-normal"]);
        regle_vide(&mut self.o.t, terrain);
        let css = css! {
            "flex-grow" => 0, "flex-shrink" => 1, "flex-basis" => TERRAINS[2], "min-width" => 0, "min-height" => 0, "align-self" => "stretch",
        };
        self.style(terrain, css)?;
        Ok((rang, terrain))
    }

    /// la carte dans un cadre aux proportions d'un terrain, en haut de sa place ; rend ce cadre
    fn r_format(&mut self, racine: i64, nom: &str, ty: &str) -> Result<i64> {
        let carte = self.r_dedans(racine, nom)?;
        fixer_classes(&mut self.o.t, carte, &[]);
        self.sans_regle(carte, css! { "width" => pct(100.0), "flex-shrink" => 0, "margin-bottom" => 6 })?;
        let cale = self.boite(carte, css! { "width" => pct(100.0), "padding-bottom" => pct(FORMAT) }, &[])?;
        let x = self.r_type(carte, ty)?;
        self.o.t.deplacer(x, cale, None)?;
        garder_classes(&mut self.o.t, x, |c| !c.starts_with("margin"));
        self.style(x, plein())?;
        Ok(cale)
    }

    /// boutons « Combiné | Avec | Sans ballon » de FM ; avec `noms` : nos libellés, sur une autre variable
    fn r_choix(&mut self, parent: i64, variable: &str, noms: Option<&[String]>) -> Result<i64> {
        let rang = self.nomme(CHALEUR, "buttons-segmented-button-row-regular-default", parent, css! { "flex-shrink" => 0 })?;
        if let Some(noms) = noms {
            for k in self.o.t.enfants(rang).into_iter().skip(noms.len()) {
                self.o.t.retirer(k);
            }
        }
        for r in self.o.t.parcours(Some(rang)) {
            let Some(sd) = self.o.t.sd_mut(r) else { continue };
            if evenement_plein(sd) {
                let b = va(sd, &["Events", "m_bytes"]).and_then(octets).unwrap_or_default();
                poser(sd, &["Events", "m_bytes"], liste_octets(&vers_variable(&b, variable)?));
            }
            if let Some(f) = sd.get_mut("BindFunction") {
                if !va(f, &["m_inputs", "m_variable", "m_argumentBytes"]).and_then(octets).unwrap_or_default().is_empty() {
                    autre_chemin(f, BALLON, variable)?;
                }
            }
        }
        for (k, nom) in self.o.t.enfants(rang).into_iter().zip(noms.unwrap_or(&[])) {
            let x = self.r_type(k, "SIText")?;
            if let Some(sd) = self.o.t.sd_mut(x) {
                sd.set("text", Value::from(nom.as_str()));
                sd.set("text_UxmlAttributeFlags", Value::Int(1));
                sd.set("DebugDisplay", Value::from(nom.as_str()));
                poser(sd, &["TextBinding", "m_kind"], Value::Int(0));
                poser(sd, &["TextBinding", "m_direct", "Path", "m_path"], Value::from(""));
            }
        }
        Ok(rang)
    }

    fn r_terrain(&mut self, parent: i64) -> Result<i64> {
        let r = self.copier(COMPO, "terrain", parent, vec![], |t, r| {
            typ(t, r) == "FMTacticsPanel"
                && t.sd(r).and_then(|d| va(d, &["PositionTemplateAsset", "m_AssetGUID"])).and_then(Value::as_str) == Some(TERRAIN)
        })?;
        if let Some(sd) = self.o.t.sd_mut(r) {
            poser(sd, &["PositionTemplateAsset", "m_AssetGUID"], Value::from(guid_copie("terrain")));
        }
        Ok(r)
    }

    /// formation avec ballon | sans ballon, terrain agrandi
    fn r_tactique(&mut self, page: i64) -> Result<()> {
        let css = css! { "align-items" => "center", "flex-shrink" => 0, "min-height" => 32, "margin-bottom" => 4 };
        let tete = self.rangee(page, css)?;
        // menu de FM : une version par cas (match du joueur, son équipe ou non), chacune avec sa variable ; menu -> deux boutons
        let menus = self.nomme(COMPO, "adaptive-formation-dropdown-match-switch", tete, vec![])?;
        let (s, titre) = self.trouver(COMPO, "#FormationViewPastMatch", |t, r| t.nom(r) == "FormationViewPastMatch")?;
        let titre = s.t.sd(titre).and_then(|d| d.get("TextBinding")).cloned().ok_or_else(|| absent("titre de la formation"))?;
        let listes: Vec<i64> = self.o.t.parcours(Some(menus)).into_iter().filter(|&r| typ(&self.o.t, r) == "SIDropdown").collect();
        for d in listes {
            let (cas, i) = self.r_index(d)?;
            let variable = self.o.t.sd(d).and_then(|x| va(x, &["SelectionValueBinding", "m_path"])).and_then(Value::as_str).unwrap_or("").to_string();
            let vides = vec![String::new(); if self.o.t.nom(d).ends_with("no-oop") { 1 } else { 2 }];
            let rang = self.r_choix(cas, &variable, Some(&vides))?;
            self.o.t.deplacer(rang, cas, Some(i))?; // l'aiguillage choisit par position
            self.o.t.retirer(d);
            for (k, ballon) in self.o.t.enfants(rang).into_iter().zip(["const.True", "const.False"]) {
                let mut f = titre.clone(); // « Formation FCN (AvB) » de FM
                autre_chemin(f.get_mut("m_visualFunction").ok_or_else(|| absent("titre de la formation"))?, "inpossession", ballon)?;
                let x = self.r_type(k, "SIText")?;
                sd_set(&mut self.o.t, x, "TextBinding", f);
            }
        }
        let sw = self.r_dessus(COMPO, "PlayerTableNormal", page, pleine())?;
        let &[_, ancien] = self.o.t.enfants(sw).as_slice() else { return Err(absent(format!("{COMPO} : tableau ou terrain"))) };
        self.o.t.retirer(ancien);
        let b = self.boite(sw, fus(pleine(), css! { "overflow" => "hidden" }), &[])?;
        let x = self.r_terrain(b)?;
        self.w_zoomer(x, AGRANDI)?;
        self.r_stats_avancees(tete)
    }

    fn r_passes(&mut self, page: i64) -> Result<()> {
        let ce = self.copier(PASSES, "ComponentElement", page, souple(), |t, r| typ(t, r) == "ComponentElement")?;
        self.r_aere(ce)?;
        let (rang, _) = self.r_liste_et_terrain(ce, LISTE_PASSES)?;
        // tout choisir / tout enlever : au-dessus du terrain, dans la portée de la sélection
        let cadre = self.r_dedans(ce, "clear-all-selection-buttons-frame")?;
        let boutons = self.o.t.enfants(cadre).into_iter().find(|&k| self.o.t.nom(k) != "layout-divider-solid-horizontal-2");
        let boutons = boutons.ok_or_else(|| absent(format!("{PASSES} : tout choisir")))?;
        let (parent, _) = self.r_index(rang)?;
        self.o.t.deplacer(boutons, parent, Some(0))?;
        self.style(boutons, css! { "flex-shrink" => 0 })?;
        self.o.t.retirer(cadre);
        self.r_format(ce, "pass-maps", "FMPassMapPanel")?;
        self.r_agrandir(ce, "TeamPassMap_4x4", false)?;
        Ok(())
    }

    /// toute l'équipe (cartes des joueurs superposées) ou le joueur choisi ; maillots par-dessus (retirables)
    fn r_chaleur(&mut self, page: i64, cote: &str, domicile: &str) -> Result<()> {
        let v = self.w_variables(page, &[(MAILLOTS, "Int|0|"), (VUE, "Int|0|")], vec![])?;
        let choisi = format!("fixture.HeatMap{cote}TeamDefaultPlayer");
        let maps = [("isHomeTeam", domicile, 0), ("pastfixture", "fixture", RENCONTRE), ("selectedperson", &choisi, SELECTION_JOUEUR)];
        let rm = self.remap(v, &maps, souple())?;
        let ce = self.copier(CHALEUR, "ComponentElement", rm, souple(), |t, r| typ(t, r) == "ComponentElement")?;
        self.r_aere(ce)?;
        let (rang, terrain) = self.r_liste_et_terrain(ce, LISTE_CHALEUR)?;
        self.r_agrandir(ce, "HeatMapsMatch_4x4", true)?;
        let x = self.r_dedans(ce, "teams-and-dates-frame")?; // déjà dans le bandeau
        self.o.t.retirer(x);
        let choix = self.r_dedans(ce, "heat-map-possession-tabs")?;
        let css = css! { "flex-direction" => "row", "flex-wrap" => "wrap", "justify-content" => "space-between", "flex-shrink" => 0 };
        self.style(choix, css)?;
        let noms = [self.tx("Équipe", "Team"), self.tx("Joueur", "Player")];
        self.r_choix(choix, VUE, Some(&noms))?;
        let cale = self.r_format(ce, "heat-maps", "FMHeatMap")?;
        let (_, cases) = self.w_aiguillage(cale, MAILLOTS, 2, plein())?;
        let x = self.r_terrain(cases[0])?;
        self.style(x, plein())?;

        let (parent, i) = self.r_index(rang)?;
        let (sw, cases) = self.w_aiguillage(parent, VUE, 2, souple())?;
        self.o.t.deplacer(sw, parent, Some(i))?;
        for &case in &cases {
            self.style(case, souple())?;
        }
        self.r_nom(cases[1], "person.Player", &FORT_MD, css! { "margin-top" => 4 }, INFO_JOUEUR)?;
        self.o.t.deplacer(rang, cases[1], None)?;
        let lg = self.w_ligne(cases[0], css! { "justify-content" => "center", "margin-top" => 8 })?;
        let copie = self.o.t.cloner(terrain, lg, None)?;
        self.r_chaleur_equipe(ce, copie, cote)?;
        // légende : celle de FM pour un joueur, la nôtre (une seule teinte, qui s'accumule) pour l'équipe
        let cles = self.r_dedans(ce, "heat-maps-visuals-keys-frame")?;
        let (parent, _) = self.r_index(cles)?;
        let (_, cases) = self.w_aiguillage(parent, VUE, 2, css! { "flex-grow" => 0, "flex-shrink" => 0 })?;
        self.o.t.deplacer(cles, cases[1], None)?;
        let lg = self.rangee(cases[0], css! { "align-items" => "center", "justify-content" => "center", "margin-top" => 6 })?;
        let texte = self.tx("Zone peu occupée", "Rarely occupied");
        self.texte_fixe(&texte, lg, &GRIS, css! { "margin-right" => 6 })?;
        for force in LEGENDE {
            let css = css! { "width" => 14, "height" => 14, "margin-right" => 2, "background-color" => voile(CHAUD, force) };
            self.boite(lg, css, &[])?;
        }
        let texte = self.tx("Zone très occupée", "Often occupied");
        self.texte_fixe(&texte, lg, &GRIS, css! { "margin-left" => 4 })?;
        Ok(())
    }

    /// FM n'a pas de carte d'équipe : une carte par joueur de sa liste, transparente, l'une sur l'autre
    fn r_chaleur_equipe(&mut self, ce: i64, terrain: i64, cote: &str) -> Result<()> {
        let quoi = || absent("fonction « élément d'une liste »");
        let composants = self.o.t.sd(ce).and_then(|d| d.get("m_components")).and_then(Value::as_list).unwrap_or(&[]);
        let setter = composants.iter().filter_map(|c| c.get("rid")?.as_i64());
        let setter = setter.into_iter().find(|&n| self.o.t.reference(n).is_some_and(|x| va(x, &["data", "BindFunction"]).is_some())).ok_or_else(quoi)?;
        let modele = self.o.t.reference(setter).and_then(|x| va(x, &["data", "ReferenceVariables"])).and_then(Value::as_list);
        let modele = modele.unwrap_or(&[]).iter().find(|v| txt(v, "m_name") == "person").cloned().ok_or_else(quoi)?;
        let s = self.source(ELEMENT.0)?;
        let guid = |f: &Value| va(f, &["m_target", "m_guid"]).and_then(Value::as_str).unwrap_or("").to_string();
        let fonction = s.t.toutes_refs().filter_map(|x| va(x, &["data", "BindFunction"]).and_then(Value::as_list)).flatten().find(|f| guid(f) == ELEMENT.1);
        let mut fonction = fonction.cloned().ok_or_else(quoi)?;
        poser(&mut fonction, &["m_target", "m_guid"], Value::from(ELEMENT.2));
        let x = self.r_type(terrain, "FMHeatMap")?;
        let (cale, _) = self.r_index(x)?;
        for i in 0..JOUEURS {
            let nom = format!("joueurchaleur{i}");
            let mut variable = modele.clone();
            variable.set("m_name", Value::from(nom.as_str()));
            variable.set("m_initToNull", Value::Int(1));
            let mut f = fonction.clone();
            let mut args = arguments_de(&f)?;
            let liste = format!("fixture.HeatMap{cote}TeamPlayerList");
            let mut chemins = [liste.as_str(), nom.as_str()].into_iter();
            let mut rangs = 0;
            for a in args.iter_mut() {
                let ty = arg_type(a)?.0;
                if ty.ends_with("[SI.Bindable.BindingPath]") {
                    *a = valeur(a, &chemin_arg(chemins.next().ok_or_else(quoi)?))?;
                } else if ty.ends_with("Int32VisualArg") {
                    *a = valeur(a, &(i as i32).to_le_bytes())?;
                    rangs += 1;
                }
            }
            if chemins.next().is_some() || rangs != 1 {
                return Err(quoi());
            }
            poser_arguments(&mut f, &args);
            let d = self.o.t.reference_mut(setter).and_then(|x| x.get_mut("data")).ok_or_else(quoi)?;
            for (cle, v) in [("ReferenceVariables", variable), ("BindFunction", f)] {
                d.get_mut(cle).and_then(Value::as_list_mut).ok_or_else(quoi)?.push(v);
            }
            let v = self.hi_si(cale, &nom, false, plein())?;
            self.o.t.deplacer(v, cale, Some(i))?; // sous les maillots
            let carte = format!("fixture.{cote}HeatMap");
            let rm = self.remap(v, &[("person", &nom, SELECTION_JOUEUR), ("heatmap", &carte, CARTE_CHALEUR)], plein())?;
            let c = self.o.t.cloner(x, rm, None)?;
            poser_classes(&mut self.o.t, c, &[CL_EQUIPE]);
        }
        self.o.t.retirer(x);
        let props: Regle = FORCES.iter().enumerate().map(|(k, &a)| (-1, format!("--colour-{}", k + 1), vec![(4, crate::hierarchie::rgba(voile(CHAUD, a)))])).collect();
        let i = self.o.f.ajouter_regle(&props)?;
        selecteur(&mut self.o, i, 11, &[&[(CL_EQUIPE, 3)]]);
        Ok(())
    }

    /// positions moyennes : un grand terrain, combiné / avec / sans ballon (la carte de FM en montre trois petits)
    fn r_positions(&mut self, page: i64, cote: &str) -> Result<()> {
        let carte = format!("fixture.{cote}AveragePositionMap");
        let maps = [("averagepositionsmap", carte.as_str(), CARTE_POSITIONS)];
        let rm = self.remap(page, &maps, souple())?;
        let v = self.w_variables(rm, &[(BALLON, "Int|0|")], vec![])?;
        let c = self.nomme(POSITIONS, "average-position-visuals-frame", v, vec![])?;
        self.r_aere(c)?;
        let tete = self.r_agrandir(c, "AveragePositionsMapTile_4x4", false)?;
        let x = self.r_choix(c, BALLON, None)?;
        let i = crate::hierarchie::index_de(&self.o.t, c, tete);
        self.o.t.deplacer(x, c, Some(i + 1))?;
        let mut cartes = Vec::new();
        for n in ["combined-map", "inpossession-map", "outofpossession-map"] {
            cartes.push(self.r_dedans(c, n)?);
        }
        let (rang, _) = self.r_index(cartes[0])?;
        let (_, cases) = self.w_aiguillage(rang, BALLON, 3, souple())?;
        for (carte, case) in cartes.into_iter().zip(cases) {
            self.o.t.deplacer(carte, case, None)?;
            let titre = self.o.t.enfants(carte).into_iter().find(|&k| typ(&self.o.t, k) == "SIText");
            self.o.t.retirer(titre.ok_or_else(|| absent(format!("{POSITIONS} : titre")))?); // déjà dit par les boutons
            fixer_classes(&mut self.o.t, carte, &["flex-grow-class"]); // FM : 33 % de large
            regle_vide(&mut self.o.t, carte);
        }
        // résumé de l'analyste, dans la carte de FM à gauche des terrains
        let bas = self.boite(page, css! { "max-height" => 64, "flex-shrink" => 0, "margin-top" => 6, "overflow" => "hidden" }, &[])?;
        let rm = self.remap(bas, &maps, vec![])?;
        let s = self.r_dessus(POSITIONS, "tracked-summary", rm, css! { "width" => pct(100.0), "max-width" => pct(100.0) })?;
        let x = self.r_dedans(s, "tracked-summary")?;
        poser_classes(&mut self.o.t, x, &["column-direction-normal"]);
        Ok(())
    }

    // ---------- les petites tuiles
    /// tuile à nous avec un titre comme FM ; rend (tuile, place du titre)
    fn r_petite(&mut self, parent: i64, titre: &str) -> Result<(i64, i64)> {
        let css = css! { "margin-bottom" => 0, "padding" => 10, "overflow" => "hidden" };
        let tu = self.tuile(parent, fus(pleine(), css))?;
        let zone = self.boite(tu, css! { "flex-shrink" => 0, "align-self" => "flex-start", "margin-bottom" => 6 }, &[])?;
        self.texte_fixe(titre, zone, &STYLE_TITRE, vec![])?;
        Ok((tu, zone))
    }

    /// clic sur `zone` (déjà remplie : le bouton passe devant) = la carte que cette tuile de FM ouvre
    fn r_cliquable(&mut self, zone: i64, carte: &str) -> Result<()> {
        ajouter_classes(&mut self.o.t, zone, &[&classe("carte")]);
        calque(&mut self.o, self.src, zone, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
        let ev = self.r_ouvrir(carte)?;
        bouton_plein(&mut self.o, self.src, zone, &format!("{PREFIXE}-Titre"), ev)?;
        Ok(())
    }

    /// phrase de l'analyste : FM ne l'écrit que pour l'équipe du joueur ; message quand il n'y en a pas
    fn r_analyste(&mut self, parent: i64) -> Result<()> {
        const AVIS: &str = "fixture.AnalysisData.PerformanceSummary";
        const RESEAU: &str = "TrainingOverviewTile_2x1";
        let titre = self.tx("AVIS DE L'ANALYSTE", "ANALYST'S VIEW");
        let (tu, zone) = self.r_petite(parent, &titre)?;
        self.r_cliquable(zone, "MatchStats_4x8")?;
        let z = self.defile(tu, None)?;
        let libre = || css! { "white-space" => "normal" };
        let v = self.hi_si(z, "isHumanMatch", true, vec![])?;
        let texte = self.tx("Seulement pour les matchs de ton équipe.", "Only for your team's matches.");
        self.texte_fixe(&texte, v, &GRIS, libre())?;
        let v = self.hi_si(z, "isHumanMatch", false, vec![])?;
        let rm = self.remap(v, &[("team", "fixture.HumanTeam", EQUIPE), ("TeamRequestingReport", "fixture.HumanTeam", EQUIPE)], vec![])?;
        // aiguillage de FM « deux textes égaux » : case 0 différents (il y a un avis), case 1 égaux (texte vide)
        let sw = self.nomme(RESEAU, "HasReport", rm, vec![])?;
        vider(&mut self.o.t, sw);
        sd_set(&mut self.o.t, sw, "name", Value::from(""));
        fixer_classes(&mut self.o.t, sw, &[]);
        regle_vide(&mut self.o.t, sw);
        let f = self.o.t.sd_mut(sw).and_then(|d| va_mut(d, &["Binding", "m_visualFunction"])).ok_or_else(|| absent(RESEAU))?;
        autre_chemin(f, "Person.InjuryPreventingTraining", AVIS)?;
        let b = self.boite(sw, vec![], &[])?;
        self.texte_octets("CustomPortalPostMatchFindingsBlock", AVIS, b, &["body-md", "global-text-primary"], libre())?;
        let b = self.boite(sw, vec![], &[])?;
        let texte = self.tx("Pas d'avis pour ce match.", "No view for this match.");
        self.texte_fixe(&texte, b, &GRIS, libre())?;
        Ok(())
    }

    /// les 14 stats de la tuile 4 x 8 de FM, qui tiennent en 2 colonnes
    fn r_stats(&mut self, parent: i64) -> Result<()> {
        const FM: &str = "MatchStats_4x8";
        let titre = self.tx("STATS DU MATCH", "MATCH STATS");
        let (tu, _) = self.r_petite(parent, &titre)?;
        let bloc = self.copier(FM, "données des stats", tu, vec![], |t, r| typ(t, r) == "BindingSetter")?;
        let cadre = self.hi_sous(bloc, "MatchStats_4x8 : cadre", |t, r| t.template_alias(r) == "tile-square-4x4")?;
        let lignes = self.r_dedans(cadre, "Data-Frame")?;
        let (haut, _) = self.r_index(cadre)?;
        self.o.t.deplacer(lignes, haut, None)?;
        self.o.t.retirer(cadre);
        let mut r = lignes;
        while r != tu {
            fixer_classes(&mut self.o.t, r, &[]);
            self.sans_regle(r, pleine())?;
            r = self.r_index(r)?.0;
        }
        for lg in self.o.t.enfants(lignes) {
            let &[libelle, barre] = self.o.t.enfants(lg).as_slice() else { return Err(absent(format!("{FM} : ligne"))) };
            let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0, "justify-content" => "center", "margin-bottom" => 2 };
            self.style(lg, css)?;
            poser_classes(&mut self.o.t, libelle, &GRIS_LIGNE);
            self.style(libelle, css! { "max-width" => pct(100.0) })?;
            self.hi_nommer(libelle, NOM_LIBELLE);
            fixer_classes(&mut self.o.t, barre, &["row-direction-always-normal"]); // FM : 288 px fixes
            self.sans_regle(barre, css! { "align-self" => "stretch", "align-items" => "center" })?;
            for nom in ["Left-frame", "Right-frame"] {
                let f = self.r_dedans(barre, nom)?;
                self.style(f, css! { "width" => 46, "flex-shrink" => 0, "padding" => 0 })?;
                for x in self.o.t.parcours(Some(f)) {
                    if typ(&self.o.t, x) == "SIText" {
                        self.style(x, css! { "text-align" => "middle-center" })?;
                    }
                }
            }
        }
        self.r_cliquable(tu, FM)
    }

    /// buts et cartons du match, en liste qui défile (le score est dans le bandeau)
    fn r_evenements(&mut self, parent: i64) -> Result<()> {
        const FM: &str = "MatchEventsTile_4x6";
        let titre = self.tx("ÉVÉNEMENTS DU MATCH", "MATCH EVENTS");
        let (tu, zone) = self.r_petite(parent, &titre)?;
        self.r_cliquable(zone, FM)?;
        let v = self.w_variables(tu, &[("ShowAllEventTypes", "Bool|1|")], vec![])?;
        let sw = self.copier(FM, "liste des événements", v, pleine(), |t, r| {
            typ(t, r) == "BindableSwitchElement" && t.nom(r) == "BindableSwitchElement"
        })?;
        let liste = self.r_type(sw, "StreamedObjectList")?;
        for x in [self.r_index(liste)?.0, liste] {
            self.style(x, souple())?; // hauteur bornée par la tuile, sinon rien ne défile
        }
        if let Some(sd) = self.o.t.sd_mut(liste) {
            poser(sd, &["RowTemplate", "m_AssetGUID"], Value::from(guid_copie("evenement")));
            sd.set("SetIgnorePickingMode", Value::Int(0)); // sinon la molette ne la fait pas défiler
        }
        Ok(())
    }

    // ---------- assemblage
    /// `remplir(place)` dessiné une fois par taille d'affichage ; `zoom` et hauteurs : Grand, Moyen, Petit
    fn r_tailles(
        &mut self, parent: i64, hauteurs: Option<[f64; 3]>, css: Css, zoom: [Option<f64>; 3], remplir: impl FnOnce(&mut Self, i64) -> Result<()>,
    ) -> Result<i64> {
        let (sw, cases) = self.w_aiguillage(parent, MODE_AFFICHAGE, 3, css)?;
        let page = self.colonne(cases[2], souple())?;
        remplir(self, page)?;
        self.un_seul_mode(page)?;
        for (i, (z, &case)) in zoom.into_iter().zip(&cases).enumerate() {
            if let Some(h) = hauteurs {
                self.style(case, css! { "height" => h[i] * z.unwrap_or(1.0) })?;
            }
            if let Some(z) = z {
                let c = self.o.t.cloner(page, case, None)?;
                self.w_zoomer(c, z)?;
            }
        }
        self.w_zoomer(page, 1.0)?;
        Ok(sw)
    }

    fn r_page(&mut self, nom: &str) -> Result<()> {
        // ensembles de l'affichage Moyen : dans le bundle de la grille
        let tuiles = self.c.autres.first().and_then(Option::as_ref).ok_or_else(|| absent("grille des tuiles"))?;
        let mut moyens = Vec::new();
        for (ensemble, _) in rg::JEUX_MOYEN {
            moyens.push(tuiles.par_nom(ensemble).ok_or_else(|| absent(ensemble))?);
        }
        let grille = self.w_cadre("FigmaBaseReportTemplate", "FigmaBaseToolMultiGridTemplate", "MultiGridLayoutElement")?;
        let place = self.r_index(grille)?.0;
        let racine = self.hi_racine()?;
        regles_effets(&mut self.o, racine, "")?;
        let page = self.colonne(place, pleine())?;
        let css = css! {
            "flex-shrink" => 0, "align-self" => "stretch", "margin-left" => MARGE, "margin-right" => MARGE, "margin-top" => ECART,
            "margin-bottom" => ECART,
        };
        let haut = self.boite(page, css, &[])?;
        let maps = [("isonmainscreen", "const.True", 0), ("match", "const.NullRef", MATCH), ("fixture", "fixture", RENCONTRE)];
        let rm = self.remap(haut, &maps, vec![])?;
        let sw = self.r_tailles(rm, Some(HAUTEURS), vec![], ZOOM, Self::r_bandeau)?;
        sd_set(&mut self.o.t, sw, "name", Value::from(nom));
        // titres de nos tuiles dans le ⌄ : lus par FM dans ces variables
        let titres: Vec<(String, String)> =
            rg::titres(&|fr, en| self.tx(fr, en)).into_iter().map(|(id, x)| (titre_variable(id), format!("String|{x}|"))).collect();
        let titres: Vec<(&str, &str)> = titres.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let v = self.w_variables(page, &titres, css! { "top" => -REMONTEE })?;
        let jeux = |t: &mut Modele, r: i64| t.sd_mut(r).and_then(|d| d.get_mut("GridCompositionSets")).and_then(Value::as_list_mut).map(std::mem::take);
        let remettre = |t: &mut Modele, r: i64, l: Vec<Value>| sd_set(t, r, "GridCompositionSets", Value::List(l));
        let mut liste = jeux(&mut self.o.t, grille).ok_or_else(|| absent("grilles de la page"))?;
        rg::donnees(&mut liste)?;
        remettre(&mut self.o.t, grille, liste.clone());
        // une grille par taille d'affichage : FM ne construit que celle de la case affichée
        let (_, cases) = self.w_aiguillage(v, MODE_AFFICHAGE, 3, pleine())?;
        self.o.t.deplacer(grille, cases[2], None)?;
        let c = self.o.t.cloner(grille, cases[1], None)?;
        for (j, pid) in liste.iter_mut().zip(moyens) {
            poser(j, &["m_gridCompositionSetBindings", "m_gridCompositionSet", "m_PathID"], Value::Int(pid));
        }
        remettre(&mut self.o.t, c, liste);
        self.style(cases[0], css! { "top" => -REMONTEE_GRAND })?;
        let cadre = self.colonne(cases[0], souple())?;
        self.o.t.cloner(grille, cadre, None)?;
        self.w_zoomer(cadre, ZOOM_GRILLE)
    }

    /// un modèle libre, vidé, devient notre tuile : paramètres de la tuile de formation de FM
    fn r_tuile(&mut self, id: &str, nom: &str) -> Result<()> {
        let racine = self.o.t.racine().ok_or_else(|| absent(id))?;
        vider(&mut self.o.t, racine);
        let r = self.copier(COMPO, "paramètres", racine, vec![], |t, r| typ(t, r) == "BindingExpect")?;
        vider(&mut self.o.t, r);
        fixer_classes(&mut self.o.t, r, &["height-100-percent"]);
        regle_vide(&mut self.o.t, r);
        self.hi_nommer(r, nom);
        let parametres = self.o.t.sd_mut(r).and_then(|d| d.get_mut("Parameters")).and_then(Value::as_list_mut).ok_or_else(|| absent("paramètres"))?;
        let mut p = parametres.iter().find(|p| txt(p, "name") == "isHumanMatch").cloned().ok_or_else(|| absent("isHumanMatch"))?;
        p.set("name", Value::from("isonmainscreen"));
        parametres.push(p);
        regles_effets(&mut self.o, r, "")?;
        let grande = [rg::DOMICILE, rg::EXTERIEUR].contains(&id);
        let sw = self.r_tailles(r, None, pleine(), if grande { ZOOM } else { ZOOM_PETITES }, |p, b| match id {
            rg::DOMICILE => p.r_equipe(b, "Home", "const.True"),
            rg::EXTERIEUR => p.r_equipe(b, "Away", "const.False"),
            rg::ANALYSTE => p.r_analyste(b),
            rg::STATS => p.r_stats(b),
            _ => p.r_evenements(b),
        })?;
        for (i, case) in self.o.t.enfants(sw).into_iter().enumerate() {
            for x in self.o.t.parcours(Some(case)) {
                let n = self.o.t.nom(x);
                if n == NOM_TERRAIN {
                    self.style(x, css! { "flex-basis" => TERRAINS[i] })?;
                } else if n == NOM_LIBELLE && i == 0 {
                    self.style(x, css! { "margin-bottom" => SERRE })?;
                    let ligne = self.r_index(x)?.0;
                    self.style(ligne, css! { "margin-bottom" => 0 })?;
                }
            }
        }
        Ok(())
    }

    /// un modèle libre devient la copie d'une ligne de FM, avec le « i » devant chaque nom
    fn r_copie(&mut self, c: &Ligne, nom: &str) -> Result<()> {
        let quoi = || absent(format!("{} : nom du joueur", c.de));
        let racine = self.o.t.racine().ok_or_else(quoi)?;
        vider(&mut self.o.t, racine);
        let s = self.source(c.de)?;
        let &[tete] = s.t.racine().map(|r| s.t.enfants(r)).unwrap_or_default().as_slice() else { return Err(quoi()) };
        let r = self.greffer(&s, tete, racine, vec![])?;
        self.hi_nommer(r, nom);
        if c.quoi == "evenement" {
            // FM y remplace l'équipe qui regarde le joueur par celle du match en direct, vide ici : infobulle sans attributs
            let equipe = self.du_nom(Some(r), "ReportTeamSetter")?;
            let (parent, i) = self.r_index(equipe)?;
            for (n, x) in self.o.t.enfants(equipe).into_iter().enumerate() {
                self.o.t.deplacer(x, parent, Some(i + n))?;
            }
            self.o.t.retirer(equipe);
        }
        let buteur = c.quoi.starts_with("buteur");
        if buteur {
            // nom cliquable, comme dans les listes de résultats
            let (s, rm) = self.trouver(crate::buteurs_survol::SOURCE, "bouton de nom", |t, r| {
                typ(t, r) == "BindingRemapper" && t.enfants(r).iter().any(|&k| t.template_alias(k) == "PlayerNameButton")
            })?;
            if let (_, Some(e)) = crate::buteurs_survol::poser(&mut self.o, &s, rm)? {
                return Err(Error(e));
            }
        }
        let noms: Vec<(i64, String)> = self.o.t.parcours(Some(r)).into_iter().filter_map(|x| Some((x, chemin_nom(&self.o.t, x)?))).collect();
        if noms.is_empty() {
            return Err(quoi());
        }
        for (mut x, joueur) in noms {
            if buteur {
                x = self.r_index(x)?.0; // l'enveloppe du nom cliquable
                let p = self.r_index(x)?.0;
                self.style(p, css! { "flex-direction" => "row", "align-items" => "center", "flex-shrink" => 1, "min-width" => 0 })?;
            }
            let (rang, i) = self.r_index(x)?;
            let inverse = self.o.t.classes(rang).iter().any(|c| c == "row-direction-inverted"); // toujours à gauche du nom
            self.w_info(rang, &joueur, Some(i + usize::from(inverse)), INFO_JOUEUR)?;
            if c.quoi == "terrain" {
                let css = css! { "align-items" => "center", "justify-content" => "center", "flex-shrink" => 0, "overflow" => "visible" };
                self.style(rang, css)?;
                garder_classes(&mut self.o.t, x, |c| c != "flex-grow-class");
                ajouter_classes(&mut self.o.t, x, &["content-no-wrap"]);
                let css = css! { "flex-grow" => 0, "flex-shrink" => 0, "max-width" => NOM_MAXI, "padding-left" => 1, "padding-right" => 1 };
                self.style(x, css)?;
            }
        }
        Ok(())
    }

    /// « i » devant les noms de la tuile « Meilleurs joueurs » (le nom y est un bouton)
    fn r_meilleurs(&mut self, nom: &str) -> Result<()> {
        let quoi = || absent(format!("{MEILLEURS} : 4 noms"));
        let boutons: Vec<i64> = self.o.t.parcours(None).into_iter().filter(|&r| self.o.t.nom(r) == "NameButton").collect();
        if boutons.len() != 4 {
            return Err(quoi());
        }
        for b in boutons {
            let args = self.o.t.sd(b).and_then(|d| d.get("BindTextFunction")).map(arguments_de).transpose()?.unwrap_or_default();
            let chemins: Vec<String> = args.iter().filter_map(|a| arg_string(a)).filter(|c| c.contains(".TopPerformers.")).collect();
            let [chemin] = chemins.as_slice() else { return Err(quoi()) };
            let (parent, i) = self.r_index(b)?;
            let css = css! { "flex-direction" => "row", "align-items" => "center", "align-self" => "flex-start", "flex-shrink" => 0 };
            let lg = self.boite_en(parent, css, &[], nom, Some(i))?;
            sd_set(&mut self.o.t, lg, "name_UxmlAttributeFlags", Value::Int(1));
            self.w_info(lg, chemin.rsplit_once('.').map_or(chemin.as_str(), |x| x.0), None, INFO_JOUEUR)?;
            self.o.t.deplacer(b, lg, None)?;
        }
        Ok(())
    }
}

fn marque(t: &Modele) -> bool {
    a_prefixe(t, PREFIXE)
}

/// nom de notre marque dans un modèle
fn nom_pose(m: &str, version: &str) -> String {
    let tuile = rg::TUILES.iter().find(|x| x.modele == m).map(|x| x.id);
    match tuile.or_else(|| COPIES.iter().find(|x| x.modele == m).map(|x| x.quoi)) {
        Some(quoi) => format!("{version}-{quoi}"),
        None if m == MEILLEURS => format!("{version}-meilleurs"),
        None => version.to_string(),
    }
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let version = c.version(PREFIXE, VERSION);
    let mut pose = true;
    for m in modeles() {
        pose &= a_nom(&c.actuel(m)?.t, &nom_pose(m, &version));
    }
    if pose {
        return Ok((true, vec!["Rapport de match moderne : déjà posé".into()], vec![]));
    }
    let src = c.sources()?;
    let mut ecrits = Vec::new();
    for m in modeles() {
        let mut p = P::new(c.original(m, &marque)?, &src, c, PREFIXE);
        p.remap_de = Some(RAPPORT);
        let nom = nom_pose(m, &version);
        if let Some(x) = rg::TUILES.iter().find(|x| x.modele == m) {
            p.r_tuile(x.id, &nom)?;
        } else if let Some(x) = COPIES.iter().find(|x| x.modele == m) {
            p.r_copie(x, &nom)?;
        } else if m == MEILLEURS {
            p.r_meilleurs(&nom)?;
        } else {
            p.r_page(&nom)?;
        }
        ecrits.extend(ecrire(p.o, Some(&src))?);
    }
    Ok((true, vec!["Rapport de match moderne : posé".into()], ecrits))
}

pub fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    c.remettre(&modeles(), &marque)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// les deux longueurs imbriquées suivent le nouveau nom ; un événement inattendu est refusé
    #[test]
    fn bouton_vers_une_autre_variable() {
        let ev = |nom: &str| {
            let bloc = [&[1u8, 1, nom.len() as u8], nom.as_bytes()].concat();
            let corps = [&[217u8, 15, 225, 87, 1][..], &(bloc.len() as i32).to_le_bytes(), &bloc, &[0, 0]].concat();
            [&[1u8, 1, 1, 1, 1][..], &(corps.len() as i32).to_le_bytes(), &corps].concat()
        };
        assert_eq!(vers_variable(&ev(BALLON), VUE).unwrap(), ev(VUE));
        assert!(vers_variable(&ev(MAILLOTS), VUE).is_err());
    }
}
