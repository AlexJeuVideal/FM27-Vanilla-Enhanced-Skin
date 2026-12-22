//! Portail > Mon profil (page de l'entraîneur du joueur), version moderne (essai Python v6).
//! Haut gauche : attributs, réputation sous les mentaux, dessous infos | tendances ; haut droite : contrat puis club actuel en
//! gros chiffres ; en bas : historique des clubs | trophées (une carte par compétition gagnée PAR LUI, au club actuel).
//! Page = écran MyCareerMyProfileCard : ses 4 blocs ne sont cités par aucun autre écran (fiches du staff inchangées).
//! Trois modèles que FM ne cite nulle part servent d'éléments de liste : entraîneur du club, titre gagné, compétition.
//! Pas de version classique du skin : retiré = l'écran de FM.

use super::*;
use crate::hierarchie::OP_SUP;
use crate::salle_trophees as st;

const VERSION: i64 = 7;
/// affichage Large de FM (tout x 1,5) : contenu réduit, sinon plus de place que pour 4 lignes
const ZOOM_LARGE: f64 = 0.75;
/// px : marge intérieure d'une tuile, écart entre deux tuiles
const MARGE: f64 = 10.0;
const ECART: f64 = 8.0;
/// px : 9 lignes de FM (28) + titre + marges ; infos et tendances prennent le reste
const HAUT_ATTRIBUTS: f64 = 316.0;
/// px : une carte de trophée
struct Carte {
    carte: f64,
    image: f64,
    nom: f64,
    police: Option<f64>,
}
const GRAND: Carte = Carte { carte: 168.0, image: 88.0, nom: 32.0, police: None };
const MOYEN: Carte = Carte { carte: 97.0, image: 64.0, nom: 30.0, police: Some(11.0) }; // une rangée de 8
const PETIT: Carte = Carte { carte: 100.0, image: 44.0, nom: 16.0, police: None };
/// hauteur du chiffre et d'une date
const NOMBRE: f64 = 24.0;
/// plus grand nombre de titres affichable pour une compétition
const NOMBRE_MAX: usize = 50;
type Couleur = [f64; 4];
const VERT: Option<Couleur> = Some([0.20, 0.80, 0.47, 1.0]);
const GRIS_NUL: Option<Couleur> = Some([0.62, 0.66, 0.74, 1.0]);
const ROUGE: Option<Couleur> = Some([0.95, 0.33, 0.33, 1.0]);

const ATTRIBUTS: &str = "MyProfileAttributesBlock";
const INFOS: &str = "MyProfileCoachingInfoBlock";
const PERSO: &str = "MyProfilePersonalInfoBlock";
const TENDANCES: &str = "MyProfileTendenciesBlock";
/// (modèle, guid, nom de son paramètre, type) ; « row » : nom attendu par salle_trophees::image
pub(super) type Element = (&'static str, &'static str, &'static str, i64);
const PASSE: Element = ("StaffDetailsTile", "e994e7cbe1f9e0940854323b4b1f1062", "passe", 1734620786);
const TITRE_GAGNE: Element = ("PlayerIconNamePersonality", "6cbea72c2609bf5449dc8a68af7ad445", "titre", 1433946677);
const HONNEUR: Element = ("ClubIconAndNameNationIconDivisionNameRow", "758ae8a176729ab4c88176b052cae2fa", "row", 1850369140);
const MODELES: [&str; 7] = [ATTRIBUTS, INFOS, PERSO, TENDANCES, PASSE.0, TITRE_GAGNE.0, HONNEUR.0];
const MOI: &str = "game.GameCurrentManager";
const T_ENTRAINEUR: i64 = 1315990649;
const T_CONTRAT: i64 = 1668247156;
const HISTORIQUE: &str = "MyHistoryBlock";
const TROPHEES: &str = "MyHistoryTile_2x2";
const CONTRAT: &str = "MyContractTile_4x4";
const PROFIL: &str = "MyProfileTile_8x4";
const AU_CLUB: &str = "CurrentClubStatsData";
const PASSERELLE: &str = "MyHistoryTile_4x2";
/// libellé de FM, donnée, teinte
type Chiffre = (&'static str, &'static str, Option<Couleur>);
const CLUB: [Chiffre; 3] =
    [("Win Percentage", "TotalGamesWonRatio", VERT), ("Games Played", "TotalGamesPlayed", None), ("Days In Change", "DaysInCharge", None)];
const RESULTATS: [Chiffre; 3] =
    [("Games Won", "TotalGamesWon", VERT), ("Games Drawn", "TotalGamesDrawn", GRIS_NUL), ("Games Lost", "TotalGamesLost", ROUGE)];
const AU_CLUB_TITRES: [(&str, &str); 3] =
    [("League Win", "TotalLeagueWins"), ("Cups", "TotalCupWins"), ("League Promotions", "TotalNoPromotions")];
const PREFIXE: &str = "UIPickerProfilEntraineur";
const CADRE: &str = "frame-generic-with-padding";
const GRIS: [&str; 2] = ["body-sm", "global-text-secondary"];
const GRIS_LIGNE: [&str; 4] = ["body-sm", "global-text-secondary", "content-no-wrap", "content-ellipsis"];
const VALEUR: [&str; 2] = ["body-md-strong", "global-text-primary"];
const MOYENNE: [&str; 4] = ["heading-md", "global-text-primary", "content-no-wrap", "content-ellipsis"];
const GROSSE: [&str; 4] = ["heading-xl", "global-text-primary", "content-no-wrap", "content-ellipsis"];
/// couleur d'accent du thème
const ACCENT: &str = "tifo-text-brand-horizon";

fn part() -> Css {
    css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0 }
}

/// part, et cède aussi en hauteur
fn part_h() -> Css {
    fus(part(), css! { "min-height" => 0 })
}

impl P<'_> {
    fn y_si(&mut self, parent: i64, chemin: &str, inverse: bool, css: Css) -> Result<i64> {
        let v = self.si(parent, chemin, inverse)?;
        self.style(v, fus(css! { "align-self" => "stretch" }, css))?;
        Ok(v)
    }

    /// le cadre de FM (fond, bord, marge) devient une simple boîte
    fn y_sans_cadre(&mut self, nom: &str) -> Result<i64> {
        let r = self.cherche(None, &format!("cadre .{CADRE}"), |t, r| t.classes(r).iter().any(|c| c == CADRE))?;
        garder_classes(&mut self.o.t, r, |c| c != CADRE);
        sd_set(&mut self.o.t, r, "name", Value::from(nom));
        sd_set(&mut self.o.t, r, "name_UxmlAttributeFlags", Value::Int(1));
        for k in self.o.t.parcours(Some(r)) {
            if self.o.t.template_alias(k).starts_with("layout-divider") {
                self.o.t.retirer(k);
            }
        }
        Ok(r)
    }

    fn y_vider(&mut self, nom: &str) -> Result<i64> {
        let r = self.y_sans_cadre(nom)?;
        vider(&mut self.o.t, r);
        poser_classes(&mut self.o.t, r, &[]);
        let racine = self.o.t.racine().and_then(|x| self.o.t.enfants(x).first().copied()).ok_or_else(|| absent("racine"))?;
        regles_effets(&mut self.o, racine, "")?;
        Ok(r)
    }

    // ---------- les blocs
    /// attributs et réputation ; dessous, infos et tendances
    fn y_attributs(&mut self, nom: &str) -> Result<()> {
        let cadre = self.y_sans_cadre(nom)?;
        let colonnes = self.o.t.enfants(cadre);
        if colonnes.len() != 2 {
            return Err(absent(format!("{ATTRIBUTS} : colonnes")));
        }
        self.style(cadre, css! { "flex-direction" => "column" })?;
        let css = css! {
            "flex-direction" => "row", "align-self" => "stretch", "flex-grow" => 0, "flex-shrink" => 1,
            "flex-basis" => HAUT_ATTRIBUTS, "min-height" => 0,
        };
        let haut = self.boite(cadre, css, &[])?;
        for (i, col) in colonnes.iter().copied().enumerate() {
            self.o.t.deplacer(col, haut, None)?;
            poser_classes(&mut self.o.t, col, &[]);
            let droite = if i == 0 { ECART } else { 0.0 };
            let css = css! { "flex-direction" => "column", "padding" => MARGE, "margin-bottom" => 0, "margin-right" => droite };
            self.habiller(col, fus(part(), css))?;
            let tete = self.o.t.enfants(col).first().copied().ok_or_else(|| absent(format!("{ATTRIBUTS} : titre")))?;
            let &[titre, note] = self.o.t.enfants(tete).as_slice() else { return Err(absent(format!("{ATTRIBUTS} : titre"))) };
            poser_classes(&mut self.o.t, titre, &STYLE_TITRE);
            poser_classes(&mut self.o.t, note, &[GRIS[0], GRIS[1], "margin-right-global-gap-regular"]);
            self.style(tete, css! { "margin-bottom" => 8 })?;
        }
        self.y_reputation(colonnes[1])?;
        let css = css! { "flex-direction" => "row", "align-self" => "stretch", "min-height" => 0, "margin-top" => ECART };
        let bas = self.boite(cadre, fus(part(), css), &[])?;
        let css = css! { "padding" => MARGE, "margin-bottom" => 0 };
        let tu = self.tuile(bas, fus(part_h(), fus(css.clone(), css! { "margin-right" => ECART })))?;
        self.y_infos(tu)?;
        let tu = self.tuile(bas, fus(part_h(), css))?;
        self.y_tendances(tu)?;
        self.y_tailles(cadre)
    }

    /// le contenu ne pousse plus son cadre (absolu) ; en Large, copie agrandie de 1 / ZOOM_LARGE puis réduite d'autant
    fn y_tailles(&mut self, cadre: i64) -> Result<()> {
        const SENS: i64 = 131083;
        let (z, contenu) = (ZOOM_LARGE, self.o.t.enfants(cadre));
        let rang = regle_de(&self.o, cadre)?.iter().any(|p| p.0 == SENS && p.2.first().and_then(|v| v.1.as_str()) == Some("row"));
        let zone = self.boite(cadre, fus(part_h(), css! { "align-self" => "stretch" }), &[])?;
        let v = self.si_entier(zone, MODE_AFFICHAGE, OP_SUP, 0)?;
        let normal = etendu(&mut self.o, v)?;
        let sens = if rang { "row" } else { "column" };
        let css = css! { "position" => "absolute", "left" => 0, "right" => 0, "top" => 0, "bottom" => 0, "flex-direction" => sens };
        let page = self.boite(normal, css, &[])?;
        for k in contenu {
            self.o.t.deplacer(k, page, None)?;
        }
        let v = self.si_entier(zone, MODE_AFFICHAGE, OP_EGAL, 0)?;
        let large = etendu(&mut self.o, v)?;
        let copie = self.o.t.cloner(page, large, None)?;
        let marge = (1.0 - 1.0 / z) * 50.0;
        self.style(copie, css! { "left" => pct(marge), "top" => pct(marge), "width" => pct(100.0 / z), "height" => pct(100.0 / z) })?;
        let bords = ["right", "bottom"].map(|n| crate::styles::propriete(n).map(|p| p.0));
        let mut props = regle_de(&self.o, copie)?;
        props.retain(|p| !bords.contains(&Some(p.0)));
        poser_regle(&mut self.o, copie, &props)?;
        self.echelle(copie, z, z)
    }

    /// BindingRemapper à nous : ce que les morceaux de FM et leurs clics attendent
    fn y_passerelle(&mut self, parent: i64, maps: &[(&str, &str, i64)], css: Css) -> Result<i64> {
        self.remap(parent, maps, fus(css! { "align-self" => "stretch" }, css))
    }

    /// la zone ouvre l'écran de la tuile de FM `modele` (voile au survol, éclair au clic)
    fn y_clic(&mut self, zone: i64, quoi: &str, modele: &str) -> Result<()> {
        let s = self.source(modele)?;
        let ev = s
            .t
            .toutes_refs()
            .filter(|r| r.get("type").is_some_and(|t| txt(t, "class").contains("SIButton")))
            .filter_map(|r| r.get("data").and_then(|d| d.get("Events")))
            .find(|e| e.get("m_bytes").and_then(Value::as_list).is_some_and(|b| !b.is_empty()) || matches!(e.get("m_bytes"), Some(Value::Bytes(b)) if !b.is_empty()))
            .cloned()
            .ok_or_else(|| absent(format!("{modele} : bouton")))?;
        self.cliquable(zone, quoi, ev)
    }

    /// WrappedObjectList de FM ; chaque élément = modèle `e`
    pub(super) fn y_liste_de(&mut self, parent: i64, chemin: &str, e: Element, css: Css) -> Result<i64> {
        let (s, r) = self.trouver(st::SOURCE_LISTE.0, "WrappedObjectList", |t, r| {
            t.nom(r) == st::SOURCE_LISTE.1 && typ(t, r) == "WrappedObjectList"
        })?;
        let w = self.o.t.cloner_externe(&s.t, r, parent, None)?;
        self.o.t.retirer_styles(w);
        if let Some(sd) = self.o.t.sd_mut(w) {
            let lien = sd.get("VisualFuncBinding").ok_or_else(|| absent("liaison de la liste"))?;
            let lien = crate::staff::path_arg(lien, chemin)?;
            sd.set("name", Value::from(""));
            sd.set("ItemParamName", Value::from(e.2));
            sd.set("ItemTemplate", mapv(vec![("m_AssetGUID", Value::from(e.1)), ("m_SubObjectName", Value::from("")), ("m_SubObjectType", Value::from(""))]));
            sd.set("VisualFuncBinding", lien);
        }
        poser_classes(&mut self.o.t, w, &[]);
        self.style(w, fus(css! { "flex-shrink" => 0 }, css))?;
        Ok(w)
    }

    fn y_titre(&mut self, modele: &str, libelle: &str, parent: i64, css: Css) -> Result<()> {
        let mut classes = STYLE_TITRE.to_vec();
        classes.extend(&GRIS_LIGNE[2..]);
        self.texte_de(modele, libelle, parent, &classes, fus(css! { "flex-shrink" => 0 }, css))?;
        Ok(())
    }

    /// une carte par compétition du club ; celles que l'entraîneur n'a pas gagnées ont une largeur nulle
    fn y_palmares(&mut self, nom: &str) -> Result<()> {
        let cadre = self.y_vider(nom)?;
        self.habiller(cadre, css! { "flex-grow" => 1, "flex-direction" => "column", "padding" => MARGE, "margin-bottom" => 0 })?;
        let maps = [("manager", MOI, T_ENTRAINEUR), ("person", MOI, TYPE_PERSONNE)];
        let rm = self.y_passerelle(cadre, &maps, css! { "flex-shrink" => 0 })?;
        let css = css! {
            "flex-direction" => "row", "align-items" => "center", "align-self" => "stretch", "border-radius" => CARTE_ARRONDI,
            "margin-bottom" => 6,
        };
        let tete = self.boite(rm, css, &[])?;
        self.y_titre(TROPHEES, "trophies", tete, css! { "flex-grow" => 1 })?;
        for (libelle, donnee) in AU_CLUB_TITRES {
            let chemin = format!("Person.CurrentClub{donnee}");
            self.texte_lie(&chemin, tete, &[VALEUR[0], ACCENT], css! { "margin-left" => 14, "margin-right" => 4 })?;
            self.texte_de(AU_CLUB, libelle, tete, &GRIS_LIGNE, vec![])?;
        }
        self.y_clic(tete, "palmares", TROPHEES)?;
        let (s, r) = self.trouver("ClubSiteBlock", "SIScrollView", |t, r| typ(t, r) == "SIScrollView")?;
        let defile = self.o.t.cloner_externe(&s.t, r, cadre, None)?;
        vider(&mut self.o.t, defile);
        poser_classes(&mut self.o.t, defile, &[]);
        regle_vide(&mut self.o.t, defile);
        const VERTICAL: i64 = 0;
        for (k, v) in [
            ("name", Value::from("")),
            ("mode", Value::Int(VERTICAL)),
            ("horizontalScrollerVisibility", Value::Int(st::BARRE_CACHEE)),
            ("verticalScrollerVisibility", Value::Int(st::BARRE_AUTO)),
        ] {
            sd_set(&mut self.o.t, defile, k, v);
            sd_set(&mut self.o.t, defile, &format!("{k}_UxmlAttributeFlags"), Value::Int(1));
        }
        self.style(defile, fus(part_h(), css! { "align-self" => "stretch" }))?;
        let css = css! { "width" => pct(100.0), "flex-direction" => "row", "flex-wrap" => "wrap" };
        self.y_liste_de(defile, &format!("{MOI}.Club.HistoryHonours.HistoryHonoursList"), HONNEUR, css)?;
        self.y_tailles(cadre)
    }

    // ---------- les trois modèles libres
    /// modèle libre vidé : un paramètre du type voulu
    pub(super) fn y_ligne_vide(&mut self, e: Element, nom: &str) -> Result<i64> {
        let racine = self.o.t.racine().ok_or_else(|| absent(e.0))?;
        vider(&mut self.o.t, racine);
        let r = self.copier("ClubHistoryHonourCardRow", "paramètre", racine, vec![], |t, r| typ(t, r) == "BindingExpect")?;
        vider(&mut self.o.t, r);
        poser_classes(&mut self.o.t, r, &[]);
        sd_set(&mut self.o.t, r, "name", Value::from(nom));
        sd_set(&mut self.o.t, r, "name_UxmlAttributeFlags", Value::Int(1));
        let mut p = self.o.t.sd(r).and_then(|d| d.get("Parameters")).and_then(Value::as_list).and_then(|l| l.first()).cloned();
        let p = p.as_mut().ok_or_else(|| absent("paramètre"))?;
        p.set("name", Value::from(e.2));
        p.set("type", mapv(vec![("id", Value::Int(e.3))]));
        sd_set(&mut self.o.t, r, "Parameters", Value::List(vec![p.clone()]));
        Ok(r)
    }

    fn y_par_taille(&mut self, parent: i64) -> Result<[(&'static Carte, i64); 4]> {
        let (grand, petit) = ("app.GridBreakpointIsLarge", "app.GridBreakpointIsSmall");
        let large = self.y_si(parent, grand, false, vec![])?;
        let a = self.si_entier(large, MODE_AFFICHAGE, OP_EGAL, 2)?;
        let b = self.si_entier(large, MODE_AFFICHAGE, OP_INF_EGAL, 1)?;
        let c = self.y_si(parent, petit, false, vec![])?;
        let d = self.y_si(parent, grand, true, vec![])?;
        let d = self.y_si(d, petit, true, vec![])?;
        Ok([(&GRAND, a), (&MOYEN, b), (&PETIT, c), (&MOYEN, d)])
    }

    fn y_egaux(&mut self, parent: i64, a: &str, b: &str) -> Result<i64> {
        visible_identique(&mut self.o, self.src, parent, a, b, "")
    }

    /// la liste de FM = tous les entraîneurs du club : seuls les titres de l'entraîneur du joueur sont gardés
    fn y_entraineur_du_club(&mut self, nom: &str) -> Result<()> {
        let r = self.y_ligne_vide(PASSE, nom)?;
        let v = self.y_egaux(r, "passe.Manager.UniqueId", &format!("{MOI}.UniqueId"))?;
        self.y_liste_de(v, "passe.CareerMilestones", TITRE_GAGNE, css! { "flex-direction" => "column", "flex-wrap" => "nowrap" })?;
        Ok(())
    }

    /// la date d'un titre, seulement s'il est de la compétition de la carte ; taille fixe : voir y_compteur
    fn y_titre_gagne(&mut self, nom: &str) -> Result<()> {
        let r = self.y_ligne_vide(TITRE_GAGNE, nom)?;
        let v = self.y_egaux(r, "titre.Competition.UniqueId", "row.Competition.UniqueId")?;
        for (c, v) in self.y_par_taille(v)? {
            let css = css! { "width" => c.carte, "height" => NOMBRE, "flex-shrink" => 0, "justify-content" => "center" };
            let b = self.boite(v, css, &[])?;
            self.texte_lie("titre.MilestoneDate", b, &["body-sm", "global-text-primary"], css! { "text-align" => "middle-center" })?;
        }
        Ok(())
    }

    fn y_dates(&mut self, parent: i64) -> Result<()> {
        let css = css! { "flex-direction" => "column", "flex-wrap" => "nowrap" };
        self.y_liste_de(parent, &format!("{MOI}.Team.TeamContainer.PastManagers"), PASSE, css)?;
        Ok(())
    }

    /// nombre de titres, que FM ne donne pas : les N dates (invisibles) empilées font une colonne haute de N x NOMBRE ;
    /// la bande 1, 2, 3… est calée sur le haut de cette colonne et la fenêtre n'en montre que le bas = le chiffre N.
    /// N = 0 : colonne vide, donc carte de largeur nulle
    fn y_compteur(&mut self, parent: i64) -> Result<()> {
        let css = css! {
            "height" => NOMBRE, "flex-shrink" => 0, "overflow" => "hidden", "flex-direction" => "column", "justify-content" => "flex-end",
        };
        let fenetre = self.boite(parent, css, &[])?;
        let colonne = self.boite(fenetre, css! { "flex-shrink" => 0, "flex-direction" => "column" }, &[])?;
        let d = self.boite(colonne, css! { "flex-shrink" => 0, "flex-direction" => "column", "opacity" => 0.0 }, &[])?;
        self.y_dates(d)?;
        let css = css! { "position" => "absolute", "left" => 0, "right" => 0, "top" => 0, "flex-direction" => "column" };
        let bande = self.boite(colonne, css, &[])?;
        for i in 1..=NOMBRE_MAX {
            let css = css! { "height" => NOMBRE, "flex-shrink" => 0, "text-align" => "middle-center" };
            self.texte_fixe(&i.to_string(), bande, &["heading-small-16px"], css)?;
        }
        Ok(())
    }

    /// carte d'une compétition : image, nom (dates au survol), nombre
    fn y_honneur(&mut self, nom: &str) -> Result<()> {
        let r = self.y_ligne_vide(HONNEUR, nom)?;
        let (logo, logo_r) = self.trouver(st::SOURCE_LOGO, "SIImage", st::est_logo)?;
        let (survol, survol_r) = self.trouver(st::SOURCE_SURVOL, "zone de survol", st::est_survol)?;
        for (c, v) in self.y_par_taille(r)? {
            let haut = 8.0 + c.image + 4.0 + c.nom;
            let css = css! {
                "height" => haut + NOMBRE + 8.0, "flex-direction" => "column", "flex-shrink" => 0, "overflow" => "hidden",
                "justify-content" => "flex-end", "padding-bottom" => 8,
            };
            let carte = self.boite(v, css, &[])?;
            let css = css! {
                "position" => "absolute", "left" => 0, "top" => 0, "width" => c.carte, "height" => haut,
                "flex-direction" => "column", "align-items" => "center", "padding-top" => 8,
            };
            let corps = self.boite(carte, css, &[])?;
            let css = css! { "width" => c.image, "height" => c.image, "flex-shrink" => 0, "margin-bottom" => 4 };
            let cadre = self.boite(corps, css, &[])?;
            // ids 1 à 7 = continents : FM montrerait leur logo
            let chemin = "row.Competition.UniqueId";
            let vi = st::visible(self.c.l, &mut self.o.t, cadre, chemin, st::OP_SUPERIEUR, st::ID_MAX_CONTINENT, "", None)?;
            st::image(&mut self.o, &logo, logo_r, vi.ok_or_else(|| absent("comparaison de FM"))?, c.image)?;
            let (zone, bulle) = st::zone_survol(self.c.l, &mut self.o, &survol, survol_r, corps, c.nom)?;
            let mut css = css! { "white-space" => "normal", "width" => c.carte - 8.0, "text-align" => "upper-center" };
            if let Some(p) = c.police {
                css.extend(css! { "font-size" => p });
            }
            self.texte_lie("row.Competition.Name", zone, &["body-sm", "global-text-primary"], css)?;
            let bulle = bulle.ok_or_else(|| absent("bulle de survol"))?;
            let b = self.boite(bulle, css! { "flex-direction" => "column", "padding" => 6 }, &[])?;
            self.y_dates(b)?;
            self.y_compteur(carte)?;
        }
        Ok(())
    }

    /// tableau de la page Mon historique de FM, à la place de « Infos d'entraîneur » (rangées en haut à droite)
    fn y_historique(&mut self, nom: &str) -> Result<()> {
        let cadre = self.y_vider(nom)?;
        self.habiller(cadre, css! { "flex-grow" => 1, "flex-direction" => "column", "padding" => MARGE, "margin-bottom" => 0 })?;
        let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0, "flex-direction" => "column" };
        let rm = self.y_passerelle(cadre, &[("manager", MOI, T_ENTRAINEUR)], css)?;
        let css = css! {
            "flex-direction" => "row", "align-self" => "stretch", "flex-shrink" => 0, "margin-bottom" => 6, "border-radius" => CARTE_ARRONDI,
        };
        let entete = self.boite(rm, css, &[])?;
        self.y_titre(HISTORIQUE, "Job History", entete, vec![])?;
        self.y_clic(entete, "historique", TROPHEES)?;
        self.copier(HISTORIQUE, "tableau", rm, part_h(), |t, r| typ(t, r) == "BindableSwitchElement")?;
        self.y_tailles(cadre)
    }

    /// contrat au-dessus, club actuel en gros chiffres dessous
    fn y_contrat_et_club(&mut self, nom: &str) -> Result<()> {
        let cadre = self.y_vider(nom)?;
        self.style(cadre, css! { "flex-direction" => "column", "flex-grow" => 1 })?;
        let contrat = format!("{MOI}.FullContract");
        let maps = [("contract", contrat.as_str(), T_CONTRAT), ("human", MOI, TYPE_PERSONNE), ("person", MOI, TYPE_PERSONNE)];
        let rm = self.y_passerelle(cadre, &maps, fus(part_h(), css! { "margin-bottom" => ECART }))?;
        let tuile = || fus(part_h(), css! { "padding" => MARGE + 4.0, "margin-bottom" => 0, "overflow" => "hidden" });
        let tu = self.tuile(rm, tuile())?;
        self.style(tu, css! { "flex-direction" => "column", "justify-content" => "space-between" })?;
        let lg = self.boite(tu, css! { "flex-direction" => "row", "align-items" => "center" }, &[])?;
        self.y_titre(CONTRAT, "Wages", lg, css! { "flex-grow" => 1 })?;
        self.texte_lie("contract.Wage.DisplayValue", lg, &[GROSSE[0], ACCENT, GROSSE[2], GROSSE[3]], vec![])?;
        self.nomme(CONTRAT, "HasContractDuration", tu, vec![])?;
        let lg = self.boite(tu, css! { "flex-direction" => "row", "align-self" => "stretch" }, &[])?;
        self.y_chiffre(lg, CONTRAT, ("Type", "contract.ContractStatusWithType.DisplayValue", None), &MOYENNE, false)?;
        self.y_chiffre(lg, "ManagerialStatsData", ("Total career earnings", "Person.HumanTotalCareerEarnings", None), &MOYENNE, true)?;
        self.y_clic(tu, "contrat", CONTRAT)?;

        let v = self.y_si(cadre, "Person.Team", false, part_h())?; // sans club : pas de tuile, comme FM
        let rm = self.y_passerelle(v, &[("person", MOI, TYPE_PERSONNE)], part_h())?;
        let tu = self.tuile(rm, tuile())?;
        self.y_titre(AU_CLUB, "Current Club - X", tu, css! { "margin-bottom" => 8 })?;
        for (groupe, ecart) in [(CLUB, 8), (RESULTATS, 0)] {
            let css = css! { "flex-direction" => "row", "align-self" => "stretch", "margin-bottom" => ecart };
            let lg = self.boite(tu, fus(part_h(), css), &[])?;
            for (i, (libelle, donnee, couleur)) in groupe.into_iter().enumerate() {
                let chemin = format!("Person.CurrentClub{donnee}");
                self.y_chiffre(lg, AU_CLUB, (libelle, &chemin, couleur), &GROSSE, i == 2)?;
            }
        }
        self.y_tailles(cadre)
    }

    /// case : gros chiffre, libellé de FM dessous ; couleur : teinte du chiffre et du fond
    fn y_chiffre(&mut self, parent: i64, modele: &str, c: (&str, &str, Option<Couleur>), classes: &[&str], dernier: bool) -> Result<()> {
        let (libelle, chemin, couleur) = c;
        let fond = couleur.map_or([1.0, 1.0, 1.0, 0.05], |c| [c[0], c[1], c[2], 0.10]);
        let css = css! {
            "flex-direction" => "column", "align-items" => "center", "justify-content" => "center", "padding" => 6,
            "border-radius" => CARTE_ARRONDI, "overflow" => "hidden", "margin-right" => if dernier { 0.0 } else { ECART },
            "background-color" => fond,
        };
        let b = self.boite(parent, fus(part_h(), css), &[])?;
        self.texte_lie(chemin, b, classes, couleur.map_or(vec![], |c| css! { "color" => c }))?;
        self.texte_de(modele, libelle, b, &GRIS_LIGNE, css! { "max-width" => pct(100.0) })?;
        Ok(())
    }

    /// sous les attributs mentaux, qui ont 4 lignes de moins que les autres
    fn y_reputation(&mut self, colonne: i64) -> Result<()> {
        let css = css! {
            "flex-direction" => "row", "align-items" => "center", "align-self" => "stretch", "flex-shrink" => 0, "padding" => 12,
            "border-radius" => CARTE_ARRONDI, "background-color" => [1.0, 1.0, 1.0, 0.05],
        };
        let c = self.boite(colonne, css, &[])?;
        self.boite(c, css! { "flex-shrink" => 0, "margin-right" => 8 }, &["game-concepts-manager_reputation_large"])?;
        self.texte_de(PROFIL, "Reputation", c, &STYLE_TITRE, css! { "flex-grow" => 1 })?;
        let note = format!("{MOI}.ManagerReputation");
        let maps = [("rating", note.as_str(), 0), ("person", MOI, TYPE_PERSONNE)];
        let rm = self.y_passerelle(c, &maps, css! { "align-self" => "center", "flex-shrink" => 0 })?;
        self.copier(PROFIL, "ReputationCell", rm, vec![], |t, r| t.template_alias(r) == "ReputationCell")?;
        Ok(())
    }

    fn y_infos(&mut self, tuile: i64) -> Result<()> {
        let zone = self.defile(tuile, None)?;
        // (modèle, élément, combien de parents remonter)
        for (rang, bas) in [
            ([(INFOS, "personality", 0), (INFOS, "tactical-style-visible", 0)], 14),
            ([(INFOS, "preferred-formations", 0), (INFOS, "coaching-qualification", 1)], 14),
            ([(PERSO, "LanguagesSpoken", 0), (PERSO, "FavouriteClub", 0)], 0),
        ] {
            let lg = self.rangee(zone, css! { "margin-bottom" => bas })?;
            for (i, (modele, nom, monter)) in rang.into_iter().enumerate() {
                let (s, mut r) = self.trouver(modele, nom, |t, r| t.nom(r) == nom)?;
                for _ in 0..monter {
                    r = s.t.parent_de(r).ok_or_else(|| absent(nom))?;
                }
                let k = self.greffer(&s, r, lg, fus(part(), css! { "margin-right" => if i == 0 { ECART } else { 0.0 } }))?;
                if typ(&self.o.t, k) == "SIVisible" {
                    if let Some(corps) = self.o.t.enfants(k).first().copied() {
                        poser_classes(&mut self.o.t, corps, &[]);
                    }
                }
                poser_classes(&mut self.o.t, k, &[]);
                for x in self.o.t.parcours(Some(k)) {
                    if typ(&self.o.t, x) == "SIText" {
                        let gris = self.o.t.classes(x).iter().any(|c| c == GRIS[1]);
                        poser_classes(&mut self.o.t, x, if gris { &GRIS } else { &VALEUR });
                        // texte long : à la ligne, jamais hors de la tuile
                        self.style(x, css! { "white-space" => "normal", "max-width" => pct(100.0), "flex-shrink" => 1 })?;
                    }
                }
            }
        }
        Ok(())
    }

    fn y_tendances(&mut self, tuile: i64) -> Result<()> {
        let tete = self.copier(TENDANCES, "titre", tuile, css! { "margin-bottom" => 6 }, |t, r| {
            t.classes(r).iter().any(|c| c == "justify-content-space-between") && t.enfants(r).first().is_some_and(|k| typ(t, *k) == "SIText")
        })?;
        let titre = self.o.t.enfants(tete)[0];
        poser_classes(&mut self.o.t, titre, &STYLE_TITRE);
        self.copier(TENDANCES, "liste", tuile, vec![], |t, r| typ(t, r) == "BindableSwitchElement")?;
        Ok(())
    }
}

fn marque(t: &Modele) -> bool {
    a_prefixe(t, PREFIXE)
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let nom = c.version(PREFIXE, VERSION);
    let mut deja = true;
    for m in MODELES {
        deja &= a_nom(&c.actuel(m)?.t, &nom);
    }
    if deja {
        return Ok((true, vec!["Mon profil moderne : déjà posé".into()], vec![]));
    }
    let src = c.sources()?;
    let mut ecrits = Vec::new();
    for m in MODELES {
        // modèles libres : vidés, plus rien à copier dedans, les boîtes viennent de la cellule de FM
        let cadre_fm = [PASSE.0, TITRE_GAGNE.0, HONNEUR.0].contains(&m);
        let mut p = P { cadre_fm, remap_de: Some(PASSERELLE), ..P::new(c.original(m, &marque)?, &src, c, PREFIXE) };
        match m {
            ATTRIBUTS => p.y_attributs(&nom)?,
            INFOS => p.y_historique(&nom)?,
            PERSO => p.y_palmares(&nom)?,
            TENDANCES => p.y_contrat_et_club(&nom)?,
            _ if m == PASSE.0 => p.y_entraineur_du_club(&nom)?,
            _ if m == TITRE_GAGNE.0 => p.y_titre_gagne(&nom)?,
            _ => p.y_honneur(&nom)?,
        }
        ecrits.extend(ecrire(p.o, Some(&src))?);
    }
    Ok((true, vec!["Mon profil moderne : posé".into()], ecrits))
}

pub fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    c.remettre(&MODELES, &marque)
}
