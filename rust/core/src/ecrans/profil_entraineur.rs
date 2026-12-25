//! Portail > Mon profil (page de l'entraîneur du joueur), version moderne : une seule tuile de FM pleine page, trois colonnes
//! (maquette `divers\maquettes\mon_profil\`, v8). Attributs, mentaux, étoiles de préparateur | diplômes, identité de jeu et
//! tendances, historique et relations | club actuel, contrat, trophées (gagnés PAR LUI, au club actuel), étapes de carrière.
//! Page = écran MyCareerMyProfileCard : ses blocs ne sont cités par aucun autre écran (fiches du staff inchangées) ; les trois
//! autres blocs sont rendus à FM et sortis de la grille.
//! Six modèles que FM ne cite nulle part servent d'éléments de liste.
//! Pas de version classique du skin : retiré = l'écran de FM.

use super::*;
use crate::hierarchie::OP_SUP;
const OP_INF: i32 = 0;
use crate::salle_trophees as st;

const VERSION: i64 = 11;
pub const BUNDLES: &[&str] = &[crate::finances_tuile_unique::TUILES_BUNDLE];
const ENSEMBLE: &str = "MyCareerMyProfileCardGridCompositionSet";
/// affichage Large de FM (tout x 1,5) : contenu réduit, sinon plus de place que pour 4 lignes
const ZOOM_LARGE: f64 = 0.75;
/// px : marge intérieure d'une tuile, écart entre deux tuiles
const MARGE: f64 = 10.0;
const ECART: f64 = 8.0;
/// px : ligne d'attribut de FM ; titre + marges d'une tuile d'attributs
const LIGNE: f64 = 28.0;
const TETE_ATTRIBUTS: f64 = 52.0;
/// px : anneau des victoires
const ANNEAU: f64 = 116.0;
/// px : une carte de trophée
struct Carte {
    carte: f64,
    image: f64,
    nom: f64,
    police: Option<f64>,
}
const GRAND: Carte = Carte { carte: 168.0, image: 88.0, nom: 20.0, police: None };
const MOYEN: Carte = Carte { carte: 164.0, image: 54.0, nom: 18.0, police: Some(12.0) }; // deux rangées de 4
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
/// étapes de carrière : l'entraîneur du club, puis un titre (« row » : pour l'image de la compétition)
const ETAPES: Element = ("BuyinStatusBarAndLast30Days", "e5c2285fec968024ba6b7aef5e74f5e3", "passe", 1734620786);
const ETAPE: Element = ("BuyinStatusBarAndContractDescription", "057dbc6f14d82164f9e979df9684bfb6", "row", 1433946677);
/// anneau des victoires de FM (« managerrecord » : le nom que ses liaisons attendent)
const VICTOIRES: Element = ("BiographicalDetailsTile_2x2", "b96d43d4ed6895040b4a1a148e58a312", "managerrecord", 1734620786);
/// blocs de la page à nous, puis ceux des versions 1 à 7, rendus à FM
const POSES: [&str; 7] = [ATTRIBUTS, PASSE.0, TITRE_GAGNE.0, HONNEUR.0, ETAPES.0, ETAPE.0, VICTOIRES.0];
const RENDUS: [&str; 3] = [INFOS, PERSO, TENDANCES];
const DIPLOMES: &str = "MyCoachingBadgesTile_8x4";
const DIPLOME: &str = "Person.CoachingBadges.CoachingQualificationBadgeID";
const RELATIONS: &str = "MyRelationshipsTile_4x4";
const ANCIEN_ENTRAINEUR: &str = "ManagerHistoryDetailsBlock";
const VERT_FAIT: Couleur = [0.18, 0.62, 0.31, 1.0];
const ORANGE: Couleur = [0.85, 0.52, 0.08, 1.0];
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
const CLUB: [Chiffre; 2] = [("Games Played", "TotalGamesPlayed", None), ("Days In Change", "DaysInCharge", None)];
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

    // ---------- les blocs
    fn y_page(&mut self, nom: &str) -> Result<()> {
        let cadre = self.y_sans_cadre(nom)?;
        let listes = self.o.t.enfants(cadre);
        if listes.len() != 2 {
            return Err(absent(format!("{ATTRIBUTS} : colonnes")));
        }
        let racine = self.o.t.racine().and_then(|x| self.o.t.enfants(x).first().copied()).ok_or_else(|| absent("racine"))?;
        regles_effets(&mut self.o, racine, "")?;
        let maps = [("person", MOI, TYPE_PERSONNE), ("human", MOI, TYPE_PERSONNE), ("manager", MOI, T_ENTRAINEUR)];
        let page = self.y_passerelle(cadre, &maps, fus(part_h(), css! { "flex-direction" => "row" }))?;
        let mut colonnes = [page; 3];
        for (i, part) in [21, 45, 34].into_iter().enumerate() {
            let droite = if i < 2 { ECART } else { 0.0 };
            let css = css! { "flex-direction" => "column", "align-self" => "stretch", "flex-grow" => part, "margin-right" => droite };
            colonnes[i] = self.boite(page, fus(part_h(), css), &[])?;
        }
        let [gauche, milieu, droite] = colonnes;

        for (col, lignes) in listes.into_iter().zip([9.0, 5.0]) {
            self.y_attributs(gauche, col, TETE_ATTRIBUTS + lignes * LIGNE)?;
        }
        let tu = self.y_tuile(gauche, 1, 0.0)?;
        self.y_etoiles(tu)?;

        let tu = self.tuile(milieu, css! { "padding" => MARGE, "margin-bottom" => ECART })?;
        self.y_diplomes(tu)?;
        let rang = self.y_rang(milieu, 5, ECART)?;
        let tu = self.y_tuile(rang, 1, ECART)?;
        self.y_nom("Identité de jeu", "Playing identity", tu)?;
        self.y_infos(tu)?;
        self.y_reputation(tu)?;
        let tu = self.y_tuile(rang, 1, 0.0)?;
        self.y_tendances(tu)?;
        let rang = self.y_rang(milieu, 5, 0.0)?;
        let tu = self.y_tuile(rang, 73, ECART)?;
        self.y_historique(tu)?;
        let tu = self.y_tuile(rang, 27, 0.0)?;
        self.y_relations(tu)?;

        self.y_club(droite)?;
        self.y_contrat(droite)?;
        let tu = self.y_tuile(droite, 3, 0.0)?;
        self.style(tu, css! { "margin-bottom" => ECART })?;
        self.y_palmares(tu)?;
        let tu = self.y_tuile(droite, 2, 0.0)?;
        self.y_nom("Étapes de carrière", "Career milestones", tu)?;
        let zone = self.defile(tu, None)?;
        let css = css! { "flex-direction" => "column", "flex-wrap" => "nowrap", "width" => pct(100.0) };
        self.y_liste_de(zone, &format!("{MOI}.Team.TeamContainer.PastManagers"), ETAPES, css)?;
        self.y_tailles(cadre)
    }

    /// tuile qui prend sa part de la place, dans les deux sens
    fn y_tuile(&mut self, parent: i64, part: i32, droite: f64) -> Result<i64> {
        let css = css! { "padding" => MARGE, "margin-bottom" => 0, "margin-right" => droite, "flex-grow" => part, "overflow" => "hidden" };
        self.tuile(parent, fus(part_h(), css))
    }

    fn y_rang(&mut self, parent: i64, part: i32, bas: f64) -> Result<i64> {
        let css = css! { "flex-direction" => "row", "align-self" => "stretch", "flex-grow" => part, "margin-bottom" => bas };
        self.boite(parent, fus(part_h(), css), &[])
    }

    /// titre à nous d'une tuile
    fn y_nom(&mut self, fr: &str, en: &str, tuile: i64) -> Result<i64> {
        let l = self.tx(fr, en);
        self.titre_carte(tuile, &l)
    }

    /// une des deux listes d'attributs de FM, à sa hauteur exacte
    fn y_attributs(&mut self, parent: i64, col: i64, haut: f64) -> Result<()> {
        self.o.t.deplacer(col, parent, None)?;
        poser_classes(&mut self.o.t, col, &[]);
        let css = css! {
            "flex-direction" => "column", "padding" => MARGE, "margin-bottom" => ECART, "flex-grow" => 0, "flex-shrink" => 0,
            "height" => haut,
        };
        self.habiller(col, css)?;
        let tete = self.o.t.enfants(col).first().copied().ok_or_else(|| absent(format!("{ATTRIBUTS} : titre")))?;
        let &[titre, note] = self.o.t.enfants(tete).as_slice() else { return Err(absent(format!("{ATTRIBUTS} : titre"))) };
        poser_classes(&mut self.o.t, titre, &STYLE_TITRE);
        poser_classes(&mut self.o.t, note, &[GRIS[0], GRIS[1], "margin-right-global-gap-regular"]);
        self.style(tete, css! { "margin-bottom" => 8, "flex-shrink" => 0 })
    }

    /// les 9 ateliers, calcul et ordre d'etoiles_staff ; « i » et calcul au survol, comme sur la fiche d'un préparateur
    fn y_etoiles(&mut self, tu: i64) -> Result<()> {
        use crate::etoiles_staff::{cellule_libre, etoiles_personne, ATELIERS};
        self.y_nom("Étoiles de préparateur", "Coaching stars", tu)?;
        let cellule = cellule_libre(self.c.l)?.ok_or_else(|| absent("cellule d'étoiles"))?;
        let aide = crate::staff_fiche::Aide::charger(self.c.l, self.c.tx)?;
        let (s, renvoi) = self.trouver(PASSERELLE, "BindingRemapper", |t, r| typ(t, r) == "BindingRemapper")?;
        for (i, (_, a, b, numero)) in ATELIERS.into_iter().enumerate() {
            let fond = [1.0, 1.0, 1.0, if i % 2 == 0 { 0.05 } else { 0.0 }];
            let css = css! {
                "align-items" => "center", "align-self" => "stretch", "flex-basis" => 21, "flex-grow" => 1, "flex-shrink" => 1,
                "max-height" => 56, "padding-left" => 8, "padding-right" => 8, "background-color" => fond, "border-radius" => 2,
            };
            let lg = self.rangee(tu, css)?;
            let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "min-width" => 0 };
            let nom = self.texte_id(CONTRAT, "Wages", numero as i32, lg, &["body-md", "global-text-primary", "content-no-wrap", "content-ellipsis"], css)?;
            etoiles_personne(&mut self.o.t, lg, &cellule, (&s.t, renvoi), a, b)?;
            if let Some(aide) = &aide {
                aide.poser(&mut self.o, lg, nom, (a, b, numero as i32))?;
            }
        }
        Ok(())
    }

    /// échelle des 7 diplômes : FM les numérote de 1 (Continental Pro) à 7 (National C), 8 = aucun
    fn y_diplomes(&mut self, tu: i64) -> Result<()> {
        const ROND: f64 = 32.0;
        let tete = self.rangee(tu, css! { "align-items" => "center", "align-self" => "stretch" })?;
        let titre = self.y_nom("Diplômes", "Coaching badges", tete)?;
        self.style(titre, css! { "flex-grow" => 1 })?;
        self.texte_lie("Person.CoachingBadges.CoachingQualificationBadgeString", tete, &VALEUR, vec![])?;
        let rang = self.rangee(tu, css! { "align-self" => "stretch", "margin-top" => 4 })?;
        for (i, (fr, en)) in [
            ("National C", "National C"), ("National B", "National B"), ("National A", "National A"),
            ("Continental C", "Continental C"), ("Continental B", "Continental B"), ("Continental A", "Continental A"),
            ("Continental Pro", "Continental Pro"),
        ].into_iter().enumerate() {
            let numero = 7 - i as i32;
            let etape = self.colonne(rang, fus(part(), css! { "align-items" => "center" }))?;
            if i > 0 {
                // trait vers le diplôme d'avant, de bord à bord : dessiné après lui, il couperait sa coche
                let css = css! { "position" => "absolute", "left" => pct(-50.0), "right" => pct(50.0), "margin-left" => ROND / 2.0, "margin-right" => ROND / 2.0, "top" => ROND / 2.0 - 1.0, "height" => 3 };
                let trait_ = self.boite(etape, fus(css, css! { "background-color" => [1.0, 1.0, 1.0, 0.14] }), &[])?;
                let v = self.si_entier(trait_, DIPLOME, OP_INF_EGAL, numero)?;
                let v = etendu(&mut self.o, v)?;
                self.boite(v, fus(plein(), css! { "background-color" => VERT_FAIT }), &[])?;
            }
            let css = css! {
                "width" => ROND, "height" => ROND, "flex-shrink" => 0, "border-radius" => ROND / 2.0,
                "background-color" => [0.20, 0.23, 0.28, 1.0],
            };
            let rond = self.boite(etape, css, &[])?;
            // arrondi sur chaque couche : découpé par « overflow », FM ne lisse pas le bord
            for (op, couleur) in [(OP_INF, VERT_FAIT), (OP_EGAL, ORANGE)] {
                let v = self.si_entier(rond, DIPLOME, op, numero)?;
                let v = etendu(&mut self.o, v)?;
                let css = css! {
                    "background-color" => couleur, "border-radius" => ROND / 2.0, "align-items" => "center", "justify-content" => "center",
                };
                let f = self.boite(v, fus(plein(), css), &[])?;
                self.boite(f, css! { "width" => 20, "height" => 20, "flex-shrink" => 0 }, &["ui-concepts-tick_medium"])?;
            }
            let l = self.tx(fr, en);
            self.texte_fixe(&l, etape, &GRIS_LIGNE, css! { "margin-top" => 4, "max-width" => pct(100.0) })?;
        }
        let bas = self.boite(tu, css! { "align-self" => "stretch", "margin-top" => 6, "flex-shrink" => 0 }, &[])?;
        for nom in ["no-active-study", "active-study"] {
            self.nomme(DIPLOMES, nom, bas, vec![])?;
        }
        Ok(())
    }

    /// les six compteurs de FM, à ses couleurs, une ligne chacun (sa liste de personnes reste vide ici : vu en jeu, v8)
    fn y_relations(&mut self, tu: i64) -> Result<()> {
        let zone = self.colonne(tu, fus(part_h(), css! { "align-self" => "stretch", "border-radius" => CARTE_ARRONDI }))?;
        self.y_nom("Relations", "Relationships", zone)?;
        for (i, (fr, en, donnee, niveau)) in [
            ("Très proches", "Very close", "VeryClose", 7), ("Proches", "Close bond", "Close", 6),
            ("Connaissances", "Acquaintances", "Acquaintance", 5), ("Contacts", "Contacts", "Contact", 4),
            ("Rivaux", "Rivals", "Rival", 3), ("Adversaires", "Adversaries", "Adversary", 2),
        ].into_iter().enumerate() {
            let css = css! {
                "align-items" => "center", "align-self" => "stretch", "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 24, "max-height" => 56,
                "padding-left" => 8, "padding-right" => 8, "border-radius" => 2,
                "background-color" => [1.0, 1.0, 1.0, if i % 2 == 0 { 0.05 } else { 0.0 }],
            };
            let lg = self.rangee(zone, css)?;
            let l = self.tx(fr, en);
            self.texte_fixe(&l, lg, &["body-md", "global-text-primary", "content-no-wrap"], css! { "flex-grow" => 1 })?;
            let couleur = format!("text-color-linear-ranges-7-values-{niveau}");
            self.texte_lie(&format!("Human.RelationshipWithHumanRanks.{donnee}RelationshipCount"), lg, &["heading-md", &couleur], vec![])?;
        }
        self.y_clic(zone, "relations", RELATIONS)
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
    fn y_palmares(&mut self, cadre: i64) -> Result<()> {
        let css = css! {
            "flex-direction" => "row", "align-items" => "center", "align-self" => "stretch", "border-radius" => CARTE_ARRONDI,
            "margin-bottom" => 6,
        };
        let tete = self.boite(cadre, fus(css, css! { "flex-shrink" => 0 }), &[])?;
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
        Ok(())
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
            let mut css = css! { "width" => c.carte - 8.0, "text-align" => "upper-center" };
            if let Some(p) = c.police {
                css.extend(css! { "font-size" => p });
            }
            self.texte_lie("row.Competition.Name", zone, &["body-sm", "global-text-primary", "content-no-wrap", "content-ellipsis"], css)?;
            let bulle = bulle.ok_or_else(|| absent("bulle de survol"))?;
            let b = self.boite(bulle, css! { "flex-direction" => "column", "padding" => 6 }, &[])?;
            self.y_dates(b)?;
            self.y_compteur(carte)?;
        }
        Ok(())
    }

    /// tableau de la page Mon historique de FM
    fn y_historique(&mut self, tu: i64) -> Result<()> {
        let css = css! {
            "flex-direction" => "row", "align-self" => "stretch", "flex-shrink" => 0, "margin-bottom" => 6, "border-radius" => CARTE_ARRONDI,
        };
        let entete = self.boite(tu, css, &[])?;
        self.y_titre(HISTORIQUE, "Job History", entete, vec![])?;
        self.y_clic(entete, "historique", TROPHEES)?;
        self.copier(HISTORIQUE, "tableau", tu, part_h(), |t, r| typ(t, r) == "BindableSwitchElement")?;
        Ok(())
    }

    fn y_contrat(&mut self, parent: i64) -> Result<()> {
        let contrat = format!("{MOI}.FullContract");
        let maps = [("contract", contrat.as_str(), T_CONTRAT)];
        let rm = self.y_passerelle(parent, &maps, css! { "flex-shrink" => 0, "margin-bottom" => ECART })?;
        let tu = self.tuile(rm, css! { "padding" => MARGE, "margin-bottom" => 0 })?;
        let lg = self.boite(tu, css! { "flex-direction" => "row", "align-items" => "center" }, &[])?;
        let titre = self.y_nom("Contrat", "Contract", lg)?;
        self.style(titre, css! { "flex-grow" => 1 })?;
        self.texte_lie("contract.Wage.DisplayValue", lg, &[GROSSE[0], ACCENT, GROSSE[2], GROSSE[3]], vec![])?;
        self.nomme(CONTRAT, "HasContractDuration", tu, vec![])?;
        let lg = self.boite(tu, css! { "flex-direction" => "row", "align-self" => "stretch", "height" => 54 }, &[])?;
        self.y_chiffre(lg, CONTRAT, ("Type", "contract.ContractStatusWithType.DisplayValue", None), &MOYENNE, false)?;
        self.y_chiffre(lg, "ManagerialStatsData", ("Total career earnings", "Person.HumanTotalCareerEarnings", None), &MOYENNE, true)?;
        self.y_clic(tu, "contrat", CONTRAT)
    }

    /// anneau des victoires, puis les chiffres au club ; sans club : pas de tuile, comme FM
    fn y_club(&mut self, parent: i64) -> Result<()> {
        let v = self.y_si(parent, "Person.Team", false, css! { "flex-shrink" => 0 })?;
        let tu = self.tuile(v, css! { "padding" => MARGE, "margin-bottom" => ECART })?;
        self.y_titre(AU_CLUB, "Current Club - X", tu, css! { "margin-bottom" => 6 })?;
        let rang = self.rangee(tu, css! { "align-self" => "stretch", "height" => ANNEAU })?;
        let css = css! { "width" => ANNEAU, "height" => ANNEAU, "flex-shrink" => 0, "margin-right" => ECART + 4.0, "overflow" => "hidden" };
        let place = self.boite(rang, css, &[])?;
        let css = css! { "flex-direction" => "column", "flex-wrap" => "nowrap" };
        self.y_liste_de(place, &format!("{MOI}.Team.TeamContainer.PastManagers"), VICTOIRES, css)?;
        let cases = self.colonne(rang, part())?;
        for (groupe, ecart) in [(&CLUB[..], ECART), (&RESULTATS[..], 0.0)] {
            let css = css! { "flex-direction" => "row", "align-self" => "stretch", "margin-bottom" => ecart };
            let lg = self.boite(cases, fus(part_h(), css), &[])?;
            for (i, (libelle, donnee, couleur)) in groupe.iter().copied().enumerate() {
                let chemin = format!("Person.CurrentClub{donnee}");
                self.y_chiffre(lg, AU_CLUB, (libelle, &chemin, couleur), &GROSSE, i + 1 == groupe.len())?;
            }
        }
        Ok(())
    }

    /// jauge ronde de FM, seulement pour l'entraîneur du joueur ; le pourcentage au milieu
    fn y_victoires(&mut self, nom: &str) -> Result<()> {
        let r = self.y_ligne_vide(VICTOIRES, nom)?;
        let v = self.y_egaux(r, "managerrecord.Manager.UniqueId", &format!("{MOI}.UniqueId"))?;
        let b = self.boite(v, css! { "width" => ANNEAU, "height" => ANNEAU, "flex-shrink" => 0 }, &[])?;
        let css = css! { "width" => ANNEAU, "height" => ANNEAU, "margin-right" => 0 };
        self.copier(ANCIEN_ENTRAINEUR, "jauge", b, css, |t, r| typ(t, r) == "SIRadialGauge")?;
        let c = self.boite(b, fus(plein(), css! { "align-items" => "center", "justify-content" => "center" }), &[])?;
        sans_clic(&mut self.o.t, c);
        self.texte_lie("Person.CurrentClubTotalGamesWonRatio", c, &["heading-lg", "global-text-primary"], vec![])?;
        let l = self.tx("Victoires", "Wins");
        self.texte_fixe(&l, c, &GRIS_LIGNE, vec![])?;
        Ok(())
    }

    /// étapes : les titres de l'entraîneur du joueur, date, image et nom de la compétition
    fn y_etapes(&mut self, nom: &str) -> Result<()> {
        let r = self.y_ligne_vide(ETAPES, nom)?;
        let v = self.y_egaux(r, "passe.Manager.UniqueId", &format!("{MOI}.UniqueId"))?;
        self.y_liste_de(v, "passe.CareerMilestones", ETAPE, css! { "flex-direction" => "column", "flex-wrap" => "nowrap" })?;
        Ok(())
    }

    fn y_etape(&mut self, nom: &str) -> Result<()> {
        const HAUT: f64 = 32.0;
        let r = self.y_ligne_vide(ETAPE, nom)?;
        let (logo, logo_r) = self.trouver(st::SOURCE_LOGO, "SIImage", st::est_logo)?;
        let css = css! { "height" => HAUT, "align-items" => "center", "flex-shrink" => 0, "padding-left" => 8 };
        let lg = self.rangee(r, css)?;
        self.texte_lie("row.MilestoneDate", lg, &GRIS_LIGNE, css! { "width" => 104, "flex-shrink" => 0 })?;
        let cadre = self.boite(lg, css! { "width" => 26, "height" => 26, "flex-shrink" => 0, "margin-right" => 12 }, &[])?;
        // ids 1 à 7 = continents : FM montrerait leur logo
        let vi = st::visible(self.c.l, &mut self.o.t, cadre, "row.Competition.UniqueId", st::OP_SUPERIEUR, st::ID_MAX_CONTINENT, "", None)?;
        st::image(&mut self.o, &logo, logo_r, vi.ok_or_else(|| absent("comparaison de FM"))?, 26.0)?;
        self.texte_lie("row.Competition.Name", lg, &["body-md", "global-text-primary", "content-no-wrap"], vec![])?;
        Ok(())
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
            "flex-direction" => "row", "align-items" => "center", "align-self" => "stretch", "flex-shrink" => 0, "padding" => 8,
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
            (&[(INFOS, "personality", 0), (INFOS, "tactical-style-visible", 0)][..], 10),
            (&[(INFOS, "preferred-formations", 0), (PERSO, "FavouriteClub", 0)][..], 10),
            (&[(PERSO, "LanguagesSpoken", 0)][..], 0),
        ] {
            let lg = self.rangee(zone, css! { "margin-bottom" => bas })?;
            for (i, (modele, nom, monter)) in rang.iter().copied().enumerate() {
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
        self.copier(TENDANCES, "liste", tuile, part_h(), |t, r| typ(t, r) == "BindableSwitchElement")?;
        // « Évite » : caché par FM quand il n'y a rien
        self.nomme("NonPlayerAttributesBlock", "tends-not-to-visible", tuile, css! { "flex-shrink" => 0, "align-self" => "stretch" })?;
        Ok(())
    }
}

fn marque(t: &Modele) -> bool {
    a_prefixe(t, PREFIXE)
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let nom = c.version(PREFIXE, VERSION);
    let mut deja = true;
    for m in POSES {
        deja &= a_nom(&c.actuel(m)?.t, &nom);
    }
    if deja {
        return Ok((true, vec!["Mon profil moderne : déjà posé".into()], vec![]));
    }
    let src = c.sources()?;
    let mut ecrits = c.remettre(&RENDUS, &marque)?.2;
    for m in POSES {
        // modèles libres : vidés, plus rien à copier dedans, les boîtes viennent de la cellule de FM
        let mut p = P { cadre_fm: m != ATTRIBUTS, remap_de: Some(PASSERELLE), ..P::new(c.original(m, &marque)?, &src, c, PREFIXE) };
        match m {
            ATTRIBUTS => p.y_page(&nom)?,
            _ if m == PASSE.0 => p.y_entraineur_du_club(&nom)?,
            _ if m == TITRE_GAGNE.0 => p.y_titre_gagne(&nom)?,
            _ if m == ETAPES.0 => p.y_etapes(&nom)?,
            _ if m == ETAPE.0 => p.y_etape(&nom)?,
            _ if m == VICTOIRES.0 => p.y_victoires(&nom)?,
            _ => p.y_honneur(&nom)?,
        }
        ecrits.extend(ecrire(p.o, Some(&src))?);
    }
    Ok((true, vec!["Mon profil moderne : posé".into()], ecrits))
}

/// la page seule sur toute la grille, aux trois tailles
pub fn autres(a: &mut [Atelier], o: &[Option<Atelier>], retirer: bool, _classique: bool) -> Result<Vec<String>> {
    let orig = o[0].as_ref().ok_or_else(|| absent("grille d'origine"))?;
    Ok(crate::finances_tuile_unique::une_seule(&mut a[0], orig, retirer, ENSEMBLE, ATTRIBUTS, "")?.1)
}

pub fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    let (_, mut msgs, mut ecrits) = c.remettre(&POSES, &marque)?;
    let (_, m, e) = c.remettre(&RENDUS, &marque)?;
    msgs.extend(m);
    ecrits.extend(e);
    Ok((true, msgs, ecrits))
}
