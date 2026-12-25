//! Club > Vue d'ensemble, version moderne : stade au centre, cartes autour (club, infos, installations, maillots, fiche du
//! stade), rangée championnat / matchs / personnes, puis effectif | trophées + onglets | transferts.
//! Par-dessus les fonctions classiques (club_page_bas, salle_trophees, club_bandeau_installations) : ClubSiteHeader et
//! ClubSite partent de l'original, ClubSiteBlock est complété sur place (d'autres fonctions y écrivent), `defaire` l'inverse.
//! Même page dans les 3 tailles d'affichage : mise en page du Petit, plus grande que l'écran puis réduite (ZOOM).

use super::*;
use crate::hierarchie::index_de;
use crate::pouces::chemin_arg;

pub const VERSION: i64 = 22;
/// px, haut de page ; plus haut = le bas dépasse de l'écran
const HAUTEUR: f64 = 528.0;
/// en Grand : place gagnée pour grossir la page
const HAUTEUR_GRAND: f64 = 504.0;
const MARGE: f64 = 28.0;
const ECART: f64 = 16.0;
/// %, colonnes de gauche et de droite
const COTE: f64 = 25.0;
const LOGO: f64 = 112.0;
/// nom du club : un nom sur 2 lignes doit tenir (à 46, sans marge en Petit)
const NOM: f64 = 42.0;
const CL_NOM: &str = "uipicker-page-club-nom";
const MAILLOT: (f64, f64) = (122.0, 150.0);
/// voile noir sur la couleur du club (texte blanc lisible sur un club clair)
const ASSOMBRIR: f64 = 0.40;
/// px, 2e couleur du club au bord gauche de sa carte
const BANDE: f64 = 8.0;
const BLANC: [f64; 4] = [1.0, 1.0, 1.0, 1.0];
const GRIS: [f64; 4] = [0.72, 0.76, 0.80, 1.0];
/// couleur du club derrière le haut : opacité en haut / en bas ; avec un thème seulement
const LUEUR: [f32; 2] = [0.32, 0.0];
const LOGO_COUPE: f64 = 32.0;
/// Grand, Moyen, Petit : (largeur, hauteur) ; FM grossit de 1,5 / 1,2 ; hauteur un peu moins : la barre du haut grossit aussi
const ZOOM: [Option<(f64, f64)>; 3] = [Some((1.04 / 1.5, 0.657)), Some((1.0 / 1.2, 0.82)), None];
const INFOS_COUPE: &str = "ClubInfoReportBlock";
const COUPE: &str = "club.ContinentalCompetition";
const CARTE_TROPHEE: &str = "CareerMilestoneYearRow";
/// carte d'un trophée, version Grand remise à la taille du Petit : agrandissement, marges haut / bas et gauche / droite
const TROPHEE_GRAND: (f64, f64, f64) = (1.35, 20.0, 16.0);
const NOM_STADE: f64 = 38.0;
/// espaces resserrés en Grand et Moyen : le texte agrandi des cartes du dessous prenait la hauteur du nom du club (2 lignes coupées)
/// (classe, propriété, px en Grand, px en Moyen)
const SERRE: [(&str, &str, f64, f64); 2] = [
    ("uipicker-page-club-serre-bloc", "margin-top", -6.0, -3.0),
    ("uipicker-page-club-serre-case", "margin-top", -3.5, -2.0),
];
/// les résultats à droite du mot « Forme » (dessous, un nom sur 2 lignes était coupé)
const CL_FORME: &str = "uipicker-page-club-forme";
const CL_FORME_MOT: &str = "uipicker-page-club-forme-mot";
/// px, hauteur imposée par FM (.site-header-container)
const ENTETE_FM: f64 = 185.0;

const ENTETE: &str = "ClubSiteHeader";
const INFOS: &str = "ClubSiteHeaderTemplate";
const SAISON: &str = "ClubSiteHeaderSeasonInformationTemplate";
const BLOC: &str = "ClubSiteBlock";
const SITE: &str = "ClubSite";
const PREFIXE: &str = "UIPickerPageClub";
const CL_GRAND: &str = "uipicker-page-club-grand";
const STADE: &str = "UIPickerClubBasStade";
const FOND_CLUB: &str = "Team.Club.TitlebarBackgroundColour";
const TEXTE_CLUB: &str = "Team.Club.TitlebarTextColour";
const INSTALLATIONS: &str = "UIPickerBandeauInstallations-";
/// nom de l'élément dans l'en-tête actuel (début du nom), largeur %
const LISTE_INFOS: [(&str, f64); 6] = [
    ("Rep", 28.0),
    ("ProfessionalStatus", 35.0),
    ("UIPickerBandeauPersonnalite", 37.0),
    ("UIPickerBandeauFinances", 28.0),
    ("UIPickerBandeauSurnom", 35.0),
    ("OppGender", 37.0),
];
/// px, une ligne de transfert (prix sur deux lignes : 36 chez FM, ils se chevauchaient)
const LIGNE_TRANSFERT: f64 = 46.0;
/// lignes de rivaux de FM (13 px), agrandies
const ZOOM_RIVAUX: f64 = 1.45;
const LUEUR_SOURCE: &str = "NewsForYouSiteHeader";
const LUEUR_FN: &str = "9f612110";

fn nom_(x: &str) -> String {
    format!("{PREFIXE}{x}")
}

pub(super) fn renvoi(t: &Modele, r: i64, from: &str) -> bool {
    renvoie(t, r, Some(from), None)
}

fn existe(t: &Modele, r: i64) -> bool {
    t.elem(r).is_some()
}

impl P<'_> {
    fn c_petit(&mut self, parent: i64, nom: &str, index: Option<usize>) -> Result<i64> {
        let v = visible_entier(&mut self.o, self.src, parent, MODE_AFFICHAGE, OP_EGAL, 2, nom)?;
        if index.is_some() {
            self.o.t.deplacer(v, parent, index)?;
        }
        Ok(v)
    }

    /// r jamais affiché (gardé pour défaire) ; l'enveloppe prend la place et la mise en page de r
    fn c_cacher(&mut self, r: i64) -> Result<i64> {
        let parent = self.o.t.parent_de(r).ok_or_else(|| absent("élément à cacher"))?;
        let i = index_de(&self.o.t, parent, r);
        let v = visible_entier(&mut self.o, self.src, parent, MODE_AFFICHAGE, OP_INF_EGAL, -1, &nom_("Cache"))?;
        self.o.t.deplacer(v, parent, Some(i))?;
        self.o.t.deplacer(r, v, None)?;
        if self.o.t.template_alias(r).is_empty() {
            let regle = self.o.t.elem(r).and_then(|e| e.get("m_RuleIndex")).cloned().unwrap_or(Value::Int(-1));
            if let Some(e) = self.o.t.elem_mut(v) {
                e.set("m_RuleIndex", regle);
            }
        }
        Ok(v)
    }

    pub(super) fn sans_regle(&mut self, r: i64, css: Css) -> Result<()> {
        regle_vide(&mut self.o.t, r);
        self.style(r, css)
    }

    /// texte et clic d'un title-link de FM
    pub(super) fn c_donnees_lien(&self, lien: i64) -> Result<(Value, Option<Value>)> {
        let t = &self.o.t;
        let donnees: Vec<Value> = t
            .elem(lien)
            .and_then(|e| e.get("m_SerializedDataOverride"))
            .and_then(Value::as_list)
            .unwrap_or(&[])
            .iter()
            .filter_map(|o| va(o, &["m_SerializedData", "rid"]).and_then(Value::as_i64))
            .filter_map(|r| t.reference(r).and_then(|x| x.get("data")).cloned())
            .collect();
        let texte = donnees.iter().find_map(|d| d.get("TextBinding").filter(|b| b.as_map().is_some())).cloned().ok_or_else(|| absent("titre de FM (title-link)"))?;
        let ev = donnees.iter().find_map(|d| d.get("Events").filter(|e| e.get("m_bytes").and_then(octets).is_some_and(|b| !b.is_empty()))).cloned();
        Ok((texte, ev))
    }

    /// title-link de FM (souligné, couleur à part) -> même titre que les autres cartes, même clic, même texte
    fn c_titre_lien(&mut self, lien: i64) -> Result<()> {
        let (texte, ev) = self.c_donnees_lien(lien)?;
        let t = &self.o.t;
        let parent = t.parent_de(lien).ok_or_else(|| absent("titre de FM"))?;
        let i = index_de(t, parent, lien);
        let css = css! { "flex-direction" => "row", "flex-shrink" => 0, "margin-bottom" => 10 };
        let mut support = self.boite_en(parent, css, &[], "", Some(i))?;
        let mut classes = STYLE_TITRE.to_vec();
        if let Some(ev) = ev {
            support = bouton(&mut self.o, self.src, support, &nom_("Titre"), ev, false)?;
            self.o.t.set_classes(support, vec![]);
            self.style(support, fus(sans_cadre(), marges(0.0)))?;
            classes.push("sitext-hover-cursor");
        }
        let n = self.texte(support, &classes, css! { "font-size" => TITRE })?;
        sd_set(&mut self.o.t, n, "TextBinding", texte);
        sd_set(&mut self.o.t, n, "TextBinding_UxmlAttributeFlags", Value::Int(1));
        self.o.t.retirer(lien);
        Ok(())
    }

    // ---------- haut : stade au centre, cartes autour
    fn c_haut(&mut self, parent: i64) -> Result<()> {
        // team / selectedstadium comme dans le bloc Stade
        let rm = self.copier(BLOC, "stade du club", parent, vec![], |t, r| renvoi(t, r, "selectedstadium"))?;
        vider(&mut self.o.t, rm);
        fixer_classes(&mut self.o.t, rm, &[]);
        // et teamcontainer comme dans l'en-tête de FM (statut, forme, équipe de l'autre genre)
        let (s, r) = self.trouver(INFOS, "teamcontainer", |t, r| renvoi(t, r, "teamcontainer"))?;
        let mut maps = mappings(&s.t, r);
        maps.extend(mappings(&self.o.t, rm));
        sd_set(&mut self.o.t, rm, "Mappings", Value::List(maps));
        self.style(rm, css! { "flex-direction" => "row", "height" => HAUTEUR, "flex-shrink" => 0, "margin-bottom" => ECART })?;
        sd_set(&mut self.o.t, rm, "name", Value::from(nom_("Haut")));
        sd_set(&mut self.o.t, rm, "name_UxmlAttributeFlags", Value::Int(1));
        let cote = || css! { "width" => pct(COTE), "flex-shrink" => 0, "flex-direction" => "column" };
        let gauche = self.boite(rm, cote(), &[])?;

        let cadre = self.nomme(BLOC, STADE, rm, vec![])?;
        sd_set(&mut self.o.t, cadre, "name", Value::from(nom_("Stade")));
        self.sans_regle(
            cadre,
            css! {
                "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "margin-left" => ECART,
                "margin-right" => ECART, "border-radius" => GRANDE_ARRONDI, "overflow" => "hidden",
            },
        )?;
        let du_type = |t: &Modele, ty: &str| t.enfants(cadre).into_iter().filter(|k| typ(t, *k) == ty).collect::<Vec<i64>>();
        let (images, textes) = (du_type(&self.o.t, "SIImage"), du_type(&self.o.t, "VisualElement"));
        let (&[couleur, _, _], &[haut, bas]) = (images.as_slice(), textes.as_slice()) else {
            return Err(absent("photo du stade : forme inattendue,"));
        };
        for im in images {
            sans_clic(&mut self.o.t, im);
        }
        let droite = self.boite(rm, cote(), &[])?;
        let ville = *self.o.t.enfants(haut).get(1).ok_or_else(|| absent("ville du stade"))?;
        self.c_club(gauche, couleur, ville)?;
        self.c_infos(gauche)?;
        self.c_installations(gauche)?;
        let c = self.carte(droite, css! { "margin-bottom" => ECART, "flex-shrink" => 0 }, "")?;
        self.c_maillots(c)?;
        let c = self.carte(droite, css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0 }, "")?;
        self.c_fiche_stade(c, haut, bas)
    }

    /// aplat d'une couleur du club (SIImage de l'échantillon de couleur de FM, déjà sous la photo du stade)
    fn c_aplat(&mut self, modele: i64, parent: i64, chemin: &str, css: Css) -> Result<()> {
        let a = self.o.t.cloner(modele, parent, None)?;
        if let Some(b) = self.o.t.sd_mut(a).and_then(|d| d.get_mut("Binding")) {
            let vf = b.get("m_visualFunction").ok_or_else(|| absent("couleur du club"))?;
            let neuf = crate::staff::path_arg(vf, chemin)?;
            b.set("m_visualFunction", neuf);
        }
        regle_vide(&mut self.o.t, a);
        sans_clic(&mut self.o.t, a);
        self.style(a, fus(css! { "position" => "absolute", "top" => 0, "bottom" => 0, "left" => 0 }, css))
    }

    fn c_club(&mut self, parent: i64, couleur: i64, ville: i64) -> Result<()> {
        let css = css! {
            "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "margin-bottom" => ECART, "padding" => 0,
            "flex-direction" => "row", "align-items" => "center",
        };
        let c = self.carte(parent, css, &nom_("Club"))?;
        self.c_aplat(couleur, c, FOND_CLUB, css! { "right" => 0 })?;
        let v = self.boite(c, fus(plein(), css! { "background-color" => [0.0, 0.0, 0.0, ASSOMBRIR] }), &[])?;
        sans_clic(&mut self.o.t, v);
        self.c_aplat(couleur, c, TEXTE_CLUB, css! { "width" => BANDE })?;
        let logo = self.copier(INFOS, "logo", c, vec![], |t, r| t.template_alias(r) == "ClubIcon")?;
        let css = css! { "width" => LOGO, "height" => LOGO, "flex-shrink" => 0, "margin-left" => BANDE + 18.0, "margin-right" => 20 };
        self.sans_regle(logo, css)?;
        let css = css! {
            "flex-direction" => "column", "align-items" => "flex-start", "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0,
            "min-width" => 0, "padding-right" => 14,
        };
        let b = self.boite(c, css, &[])?;
        let nom = self.copier(INFOS, "nom du club", b, vec![], |t, r| t.liaison(r, "TextBinding").as_deref() == Some("club.LongName"))?;
        garder_classes(&mut self.o.t, nom, |k| k != "fm-club-primary-color");
        self.style(nom, css! { "color" => BLANC, "white-space" => "normal", "max-width" => pct(100.0) })?;
        // taille par classe (règle : `site`)
        let police = crate::styles::propriete("font-size").map_or(0, |x| x.0);
        let reste: Regle = regle_de(&self.o, nom)?.into_iter().filter(|p| p.0 != police).collect();
        poser_regle(&mut self.o, nom, &reste)?;
        ajouter_classes(&mut self.o.t, nom, &[CL_NOM]);
        let ligne = self.boite(b, css! { "flex-direction" => "row", "align-items" => "center", "margin-top" => 4, "flex-wrap" => "wrap" }, &[])?;
        self.nomme(INFOS, "Nation", ligne, css! { "margin-right" => 14 })?;
        self.o.t.deplacer(ville, ligne, None)?;
        self.style(ville, css! { "margin-right" => 14, "margin-top" => 0, "margin-bottom" => 0 })?;
        self.texte_de(INFOS, "Founded", ligne, &["body-md-regular"], css! { "margin-right" => 6, "margin-bottom" => 0 })?;
        self.texte_lie("club.YearFounded", ligne, &["body-md-strong"], vec![])?;
        self.textes(ligne, css! { "font-size" => 16, "color" => BLANC })?;
        let forme = self.nomme(INFOS, "Form", b, vec![])?;
        self.sans_traits(forme);
        self.sans_regle(forme, css! { "align-self" => "flex-start", "margin-top" => 6 })?;
        let mot = self.cherche(Some(forme), "mot « Forme »", |t, r| typ(t, r) == "SIText")?;
        let rang = self.o.t.parent_de(mot).ok_or_else(|| absent("mot « Forme »"))?;
        ajouter_classes(&mut self.o.t, rang, &[CL_FORME]);
        ajouter_classes(&mut self.o.t, mot, &[CL_FORME_MOT]);
        self.textes(forme, css! { "color" => BLANC, "font-size" => 13 })
    }

    fn c_infos(&mut self, parent: i64) -> Result<()> {
        let c = self.carte(parent, css! { "flex-shrink" => 0, "margin-bottom" => ECART, "padding-bottom" => 4 }, "")?;
        let titre = self.tx("Le club", "The club");
        self.titre_carte(c, &titre)?;
        let rang = self.boite(c, css! { "flex-direction" => "row", "flex-wrap" => "wrap" }, &[SERRE[0].0])?;
        for (nom, largeur) in LISTE_INFOS {
            let css = css! { "width" => pct(largeur), "margin-bottom" => 6, "align-items" => "flex-start", "overflow" => "hidden" };
            let case = self.boite(rang, css, &[SERRE[1].0])?;
            let debut = format!("{nom}-");
            let (s, mut r) = self.trouver(INFOS, &format!("info {nom}"), |t, r| {
                let n = t.nom(r);
                n == nom || (nom.starts_with("UIPicker") && n.starts_with(&debut))
            })?;
            if nom == "OppGender" {
                r = s.t.parent_de(r).unwrap_or(r); // avec sa condition (club qui a une équipe de l'autre genre)
            }
            let x = self.greffer(&s, r, case, vec![])?;
            self.sans_traits(x);
            self.sans_regle(x, css! { "align-self" => "flex-start" })?;
            for k in self.o.t.parcours(Some(x)) {
                if typ(&self.o.t, k) == "SIText" {
                    let secondaire = self.o.t.classes(k).iter().any(|c| c == "global-text-secondary");
                    let css = if secondaire { css! { "color" => GRIS, "font-size" => 13 } } else { css! { "color" => BLANC, "font-size" => 16 } };
                    self.style(k, css)?;
                }
            }
        }
        Ok(())
    }

    /// case à part après le championnat ; club sans coupe continentale : pas de case du tout
    fn c_coupe(&mut self, championnat: i64) -> Result<()> {
        let rangee = self.o.t.parent_de(championnat).ok_or_else(|| absent("rangée de la saison"))?;
        let v = self.nomme(INFOS_COUPE, "HasContCup", rangee, vec![])?;
        let i = index_de(&self.o.t, rangee, championnat);
        self.o.t.deplacer(v, rangee, Some(i + 1))?;
        vider(&mut self.o.t, v);
        if let Some(sd) = self.o.t.sd_mut(v) {
            sd.set("name", Value::from(nom_("Europe")));
            poser(sd, &["Binding", "m_direct", "Path", "m_path"], Value::from(COUPE));
        }
        fixer_classes(&mut self.o.t, v, &["align-self-stretch-class"]);
        let css = css! {
            "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "overflow" => "hidden",
            "border-left-width" => 1, "border-color" => GRANDE_LISERE,
        };
        self.style(v, css)?;
        let c = self.boite(v, css! { "flex-direction" => "column" }, &["padding-horizontal-global-padding-large", "padding-vertical-global-padding-regular"])?;
        let cl = ["body-sm-regular", "global-text-secondary", "content-ellipsis", "content-no-wrap", "margin-bottom-global-gap-regular"];
        self.texte_de(INFOS_COUPE, "Continental Competition", c, &cl, vec![])?;
        let rm = self.remap(c, &[("comp", COUPE, 1145176089)], vec![])?;
        let l = self.rangee(rm, css! { "align-items" => "center" })?;
        let logo = self.copier(SAISON, "logo de compétition", l, vec![], |t, r| t.template_alias(r) == "CompIcon")?;
        fixer_classes(&mut self.o.t, logo, &["margin-right-global-gap-regular"]);
        self.style(logo, css! { "width" => LOGO_COUPE, "height" => LOGO_COUPE, "flex-shrink" => 0 })?;
        let cl = ["heading-md", "global-text-primary", "content-ellipsis", "content-no-wrap"];
        self.texte_lie("comp.Name", l, &cl, css! { "flex-shrink" => 1, "min-width" => 0 })?;
        Ok(())
    }

    /// note + étoiles de l'en-tête actuel, 2 par ligne ; option « installations : sans » du bandeau : pas de carte
    fn c_installations(&mut self, parent: i64) -> Result<()> {
        let Ok((s, racine)) = self.trouver(INFOS, "installations", |t, r| t.nom(r).starts_with(INSTALLATIONS)) else { return Ok(()) };
        let carte = self.carte(parent, css! { "flex-shrink" => 0 }, &nom_("Installations"))?;
        let titre = self.tx("Installations", "Facilities");
        self.titre_carte(carte, &titre)?;
        let t = &s.t;
        let mut rangs: Vec<Vec<i64>> = Vec::new();
        for g in t.enfants(racine).first().map(|k| t.enfants(*k)).unwrap_or_default() {
            if !t.template_alias(g).is_empty() {
                continue;
            }
            let cols: Vec<Vec<i64>> = t.enfants(g).into_iter().map(|c| t.enfants(c)).collect();
            for i in 0..cols.iter().map(Vec::len).min().unwrap_or(0) {
                rangs.push(cols.iter().map(|c| c[i]).collect());
            }
        }
        if rangs.len() != 4 || rangs.iter().any(|c| c.len() != 3) {
            return Err(absent("installations : forme inattendue,"));
        }
        let grille = self.boite(carte, css! { "flex-direction" => "row", "flex-wrap" => "wrap" }, &[SERRE[0].0])?;
        // ordre : entraînement | encadrement, puis formation | recrutement
        for (i, k) in [0, 2, 1, 3].into_iter().enumerate() {
            let (titre, note, etoiles) = (rangs[k][0], rangs[k][1], rangs[k][2]);
            let b = self.boite(grille, css! { "width" => pct(50.0), "margin-bottom" => if i < 2 { 4 } else { 0 } }, &[SERRE[1].0])?;
            let x = self.greffer(&s, titre, b, vec![])?;
            self.textes(x, css! { "font-size" => 13, "color" => GRIS })?;
            let ligne = self.boite(b, css! { "flex-direction" => "row", "align-items" => "center" }, &[])?;
            let n = self.greffer(&s, note, ligne, css! { "margin-right" => 8 })?;
            self.textes(n, css! { "font-size" => 20, "color" => BLANC })?;
            self.greffer(&s, etoiles, ligne, vec![])?;
        }
        Ok(())
    }

    fn c_maillots(&mut self, carte: i64) -> Result<()> {
        let titre = self.tx("Maillots", "Kits");
        self.titre_carte(carte, &titre)?;
        let rang = self.boite_en(carte, css! { "flex-direction" => "row", "justify-content" => "space-around" }, &[], &nom_("Maillots"), None)?;
        for (texte, chemin) in [("Home", "KitHome"), ("Away", "KitAway"), ("Third", "KitThird")] {
            let mut parent = rang;
            if texte == "Third" {
                // condition de FM : le club a un 3e maillot
                parent = self.nomme("KitsBlock", "ThirdKitVisible", rang, vec![])?;
                vider(&mut self.o.t, parent);
                sd_set(&mut self.o.t, parent, "name", Value::from(nom_("Troisieme")));
            }
            let case = self.boite(parent, css! { "align-items" => "center", "flex-shrink" => 0 }, &[])?;
            let im = self.copier("KitsBlock", &format!("maillot {texte}"), case, vec![], |t, r| {
                t.classes(r).iter().any(|c| c == "kits-t-shirt")
                    && t.sd(r).and_then(|d| d.get("Binding")).is_some_and(|b| contient(&args_liaison(b), chemin))
            })?;
            sd_set(&mut self.o.t, im, "ScaleMode", Value::Int(2)); // image ajustée à sa boîte
            sans_clic(&mut self.o.t, im);
            self.style(im, css! { "width" => MAILLOT.0, "height" => MAILLOT.1 })?;
            let css = css! { "color" => BLANC, "font-size" => 14, "margin-top" => 4, "-unity-text-align" => "middle-center" };
            self.texte_de("KitsBlock", texte, case, &["body-md-strong"], css)?;
        }
        Ok(())
    }

    /// nom (lien vers les infrastructures) et 4 chiffres, sortis de la photo
    fn c_fiche_stade(&mut self, carte: i64, haut: i64, bas: i64) -> Result<()> {
        let titre = self.tx("Stade", "Stadium");
        self.titre_carte(carte, &titre)?;
        for r in [haut, bas] {
            self.o.t.deplacer(r, carte, None)?;
            regle_vide(&mut self.o.t, r);
        }
        self.style(haut, css! { "align-items" => "flex-start", "margin-bottom" => 14, "max-width" => pct(100.0) })?;
        for x in self.o.t.parcours(Some(haut)) {
            if typ(&self.o.t, x) == "SIText" {
                fixer_classes(&mut self.o.t, x, &["thematic-sm", "sitext-hover-cursor"]);
                self.style(x, css! { "font-size" => NOM_STADE, "color" => BLANC, "white-space" => "normal" })?;
            }
        }
        self.sans_traits(bas);
        self.style(bas, css! { "flex-direction" => "row", "flex-wrap" => "wrap" })?;
        for case in self.o.t.enfants(bas) {
            self.sans_regle(case, css! { "width" => pct(50.0), "align-items" => "flex-start", "margin-bottom" => 14 })?;
            for (i, v) in self.o.t.enfants(case).into_iter().enumerate() {
                if i == 0 {
                    self.style(v, css! { "color" => GRIS, "font-size" => 13, "-unity-text-align" => "middle-left" })?;
                } else {
                    self.textes(v, css! { "color" => BLANC, "font-size" => 18, "-unity-text-align" => "middle-left" })?;
                }
            }
        }
        Ok(())
    }

    // ---------- rangée classement / match / personnes
    fn c_moment(&mut self, parent: i64) -> Result<()> {
        let b = self.carte(parent, css! { "padding" => 0, "flex-shrink" => 0 }, &nom_("Moment"))?;
        let s = self.source(SAISON)?;
        let racine = s.t.racine().and_then(|r| s.t.enfants(r).first().copied()).ok_or_else(|| absent("rangée de la saison"))?;
        let r = self.greffer(&s, racine, b, vec![])?;
        let fonds: Vec<i64> = self
            .o
            .t
            .parcours(Some(r))
            .into_iter()
            .filter(|x| self.o.t.classes(*x).iter().any(|c| c == "background-color-global-sink-surface-base"))
            .collect();
        if fonds.len() < 5 {
            return Err(absent("cartes de la saison"));
        }
        for (i, x) in fonds.into_iter().enumerate() {
            garder_classes(&mut self.o.t, x, |c| !["background-color-", "border-radius-", "margin-right-"].iter().any(|p| c.starts_with(p)));
            if i > 0 {
                self.style(x, css! { "border-left-width" => 1, "border-color" => GRANDE_LISERE })?;
            }
        }
        let championnat = self.du_nom(Some(r), "LeaguePosition")?;
        self.c_coupe(championnat)
    }

    /// dégradé de FM « couleur du club, opacité début -> fin », derrière le haut de la page, éteint avant le bas
    fn c_lueur(&mut self, parent: i64) -> Result<()> {
        let g = self.copier(LUEUR_SOURCE, "dégradé du club", parent, vec![], |t, r| {
            typ(t, r) == "SIGradient"
                && t.sd(r)
                    .and_then(|d| va(d, &["BindGradientFunc", "m_target", "m_guid"]))
                    .and_then(Value::as_str)
                    .is_some_and(|x| x.starts_with(LUEUR_FN))
        })?;
        vider(&mut self.o.t, g);
        fixer_classes(&mut self.o.t, g, &[]);
        let inattendu = || absent("dégradé du club : forme inattendue,");
        let sd = self.o.t.sd_mut(g).ok_or_else(inattendu)?;
        sd.set("name", Value::from(nom_("Lueur")));
        let f = sd.get_mut("BindGradientFunc").ok_or_else(inattendu)?;
        let mut args = arguments_de(f)?;
        let quatre = |a: &[u8]| arg_type(a).is_ok_and(|(_, j)| a.len() - j == 4);
        if args.len() != 3 || !arg_type(&args[0])?.0.starts_with("SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]") || !args[1..].iter().all(|a| quatre(a)) {
            return Err(inattendu());
        }
        args[0] = valeur(&args[0], &chemin_arg("club.TitlebarBackgroundColour"))?;
        for (a, v) in args[1..].iter_mut().zip(LUEUR) {
            *a = valeur(a, &v.to_le_bytes())?;
        }
        poser_arguments(f, &args);
        sd.set("GradientDirection", Value::Int(0));
        sd.set("GradientDirection_UxmlAttributeFlags", Value::Int(1));
        sans_clic(&mut self.o.t, g);
        self.style(g, plein())
    }

    // ---------- les modèles
    /// à côté du SIGradient de FM (teinté) : le fond est celui de la page, en haut comme en bas
    fn c_entete(&mut self, racine_nom: &str) -> Result<()> {
        let fond = self.cherche(None, "fond de l'en-tête du club", |t, r| typ(t, r) == "SIGradient")?;
        let racine = self.o.t.parent_de(fond).ok_or_else(|| absent("en-tête du club"))?;
        let v = self.c_cacher(fond)?;
        self.sans_regle(v, css! { "width" => pct(100.0), "height" => ENTETE_FM, "flex-shrink" => 0 })?;
        let p = self.c_petit(racine, racine_nom, None)?;
        self.style(p, css! { "width" => pct(100.0), "flex-direction" => "column", "flex-shrink" => 0 })?;
        if self.c.theme {
            self.c_lueur(p)?;
        }
        let b = self.boite(p, css! { "margin-left" => MARGE, "margin-right" => MARGE, "margin-top" => ECART, "margin-bottom" => 0 }, &[])?;
        self.c_haut(b)?;
        self.c_moment(b)?;
        self.un_seul_mode(p)?;
        tailles_en_classes(&mut self.o, p) // règles : `site`
    }

    /// copie du cadre de la page, rangée autrement ; l'original est caché, pas modifié
    fn c_bloc(&mut self, racine_nom: &str) -> Result<()> {
        let debut = |t: &Modele, n: &str, d: Option<i64>| premier(t, d, |r| t.nom(r).starts_with(n));
        let t = &self.o.t;
        let ancien = premier(t, None, |r| t.classes(r).iter().any(|c| c == "siblock-border"));
        let (Some(ancien), true, true) = (ancien, debut(t, "UIPickerClubBas-v", None).is_some(), debut(t, "UIPickerBandeauTrophees-", None).is_some()) else {
            return Err(absent("page club du skin (club_page_bas, salle_trophees)"));
        };
        let racine = t.parent_de(ancien).ok_or_else(|| absent("page club"))?;
        let i = index_de(t, racine, ancien);
        let p = self.c_petit(racine, racine_nom, Some(i + 1))?;
        self.o.t.set_classes(p, vec!["flex-grow-class".into()]);
        let page = self.o.t.cloner(ancien, p, None)?;
        let v = self.c_cacher(ancien)?;
        fixer_classes(&mut self.o.t, v, &["flex-grow-class"]);
        garder_classes(&mut self.o.t, page, |c| c != "siblock-border");

        let t = &self.o.t;
        let dans = |n: &str| debut(t, n, Some(page));
        let (Some(equipe), Some(transferts), Some(onglets), Some(trophees), Some(mut legendes), Some(pied), Some(gauche)) = (
            dans("FirstTeam"),
            dans("TransferHistory"),
            dans("UIPickerClubBasBudgets"),
            dans("UIPickerBandeauTrophees-"),
            premier(t, Some(page), |r| t.nom(r) == "legents-and-icons-view"),
            dans("BottomBarExpandCollapseSwitch_focusser"),
            dans("UIPickerClubBasGauche"),
        ) else {
            return Err(absent("blocs de la page club"));
        };
        while typ(t, legendes) != "BindingExpect" {
            legendes = t.parent_de(legendes).ok_or_else(|| absent("légendes"))?;
        }
        let rang = t.parent_de(gauche).ok_or_else(|| absent("rangée de la page club"))?;
        garder_classes(&mut self.o.t, rang, |c| !c.starts_with("padding-"));
        let vieux = self.o.t.enfants(rang);
        self.style(rang, css! { "min-height" => 0, "flex-shrink" => 1, "align-items" => "stretch" })?;

        let cote = || css! { "width" => pct(COTE), "flex-grow" => 0, "flex-shrink" => 0, "min-height" => 0 };
        for r in [equipe, transferts] {
            regle_vide(&mut self.o.t, r);
        }
        self.o.t.deplacer(equipe, rang, None)?;
        self.en_carte(equipe, cote())?;
        let css = css! {
            "flex-direction" => "column", "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0,
            "min-height" => 0, "margin-left" => ECART, "margin-right" => ECART,
        };
        let centre = self.boite(rang, css, &[])?;
        self.o.t.deplacer(transferts, rang, None)?;
        self.en_carte(transferts, cote())?;
        for r in [equipe, transferts] {
            let lien = self.o.t.enfants(r).into_iter().find(|k| self.o.t.template_alias(*k) == "title-link").ok_or_else(|| absent("titre de la page club"))?;
            self.c_titre_lien(lien)?;
        }

        self.c_transferts(transferts)?;

        self.o.t.deplacer(trophees, centre, None)?;
        self.en_carte(trophees, css! { "margin-bottom" => ECART })?;
        let titre = self.o.t.enfants(trophees).into_iter().find(|k| typ(&self.o.t, *k) == "SIText").ok_or_else(|| absent("titre des trophées"))?;
        self.o.t.set_classes(titre, STYLE_TITRE.iter().map(|c| c.to_string()).collect());
        self.style(titre, css! { "font-size" => TITRE, "margin-bottom" => 6 })?;

        self.o.t.deplacer(onglets, centre, None)?;
        self.en_carte(onglets, vec![])?;
        let parcours = self.o.t.parcours(Some(onglets));
        for g in parcours.into_iter().filter(|r| typ(&self.o.t, *r) == "TabGroup").collect::<Vec<_>>() {
            self.c_onglet_legendes(g, legendes)?;
            self.c_onglet_rivalites(g)?;
        }
        let parcours = self.o.t.parcours(Some(onglets));
        for a in parcours.into_iter().filter(|r| self.o.t.nom(*r) == "About").collect::<Vec<_>>() {
            self.c_a_propos(a)?;
        }
        for r in vieux {
            if r != equipe && r != transferts && self.o.t.enfants(rang).contains(&r) {
                self.o.t.retirer(r);
            }
        }
        self.o.t.retirer(pied); // « Minimiser liste / Afficher d'autres cases »
        self.un_seul_mode(p)?;
        tailles_en_classes(&mut self.o, p)?;
        if let Some(autres) = premier(&self.o.t, None, |r| self.o.t.nom(r) == "BottomBarGridVisible") {
            self.c_cacher(autres)?; // cases du bas restées ouvertes : plus de bouton pour les fermer
        }
        Ok(())
    }

    /// moitié-moitié comme FM : partagée selon le nombre de transferts, la liste la plus longue écrasait l'autre (vu, v19 à v21)
    fn c_transferts(&mut self, carte: i64) -> Result<()> {
        for sens in ["In", "Out"] {
            let partie = self.du_nom(Some(carte), sens)?;
            let table = self.du_nom(Some(partie), "table")?;
            sd_set(&mut self.o.t, table, "FixedElementSize", Value::Float(LIGNE_TRANSFERT));
        }
        Ok(())
    }

    /// onglet à nous, page vide rendue ; place 0 = ouvert d'office (DefaultSelection 0, rien de mémorisé)
    fn c_onglet(&mut self, groupe: i64, place: usize, texte: &str, nom: &str) -> Result<i64> {
        let (boutons, contenu) = (self.du_nom(Some(groupe), "TabButtons")?, self.du_nom(Some(groupe), "TabsContent")?);
        let dernier = |t: &Modele, r: i64| t.enfants(r).last().copied().ok_or_else(|| absent("onglets de la page club"));
        let modele = dernier(&self.o.t, boutons)?;
        let b = self.o.t.cloner(modele, boutons, None)?;
        self.o.t.deplacer(b, boutons, Some(place))?;
        for sd in surcharges(&self.o.t, b) {
            if let Some(sd) = self.o.t.reference_mut(sd).and_then(|x| x.get_mut("data")) {
                if sd.get("TextBinding").is_some() {
                    sd.set("text", Value::from(texte));
                    sd.set("text_UxmlAttributeFlags", Value::Int(1));
                    sd.set("DebugDisplay", Value::from(texte));
                }
            }
        }
        let modele = dernier(&self.o.t, contenu)?;
        let page = self.o.t.cloner_simple(modele, contenu, None)?;
        self.o.t.deplacer(page, contenu, Some(place))?;
        sd_set(&mut self.o.t, page, "name", Value::from(nom_(nom)));
        Ok(page)
    }

    fn c_onglet_legendes(&mut self, groupe: i64, legendes: i64) -> Result<()> {
        let (boutons, contenu) = (self.du_nom(Some(groupe), "TabButtons")?, self.du_nom(Some(groupe), "TabsContent")?);
        self.style(boutons, css! { "align-self" => "flex-start" })?;
        self.style(contenu, css! { "margin-top" => 8 })?;
        let texte = self.tx("Légendes", "Legends");
        let page = self.c_onglet(groupe, 0, &texte, "Legendes")?;
        let c = self.o.t.cloner(legendes, page, None)?;
        self.style(c, css! { "width" => pct(100.0), "margin-top" => 8 })?;
        // cadre de FM : on est déjà dans une carte
        let cadre = *self.o.t.enfants(c).first().ok_or_else(|| absent("légendes"))?;
        fixer_classes(&mut self.o.t, cadre, &["primary-text-colour"]);
        self.style(cadre, css! { "flex-grow" => 1, "width" => pct(100.0) })
    }

    /// les trois listes de FM (derbys, grands rivaux, autres rivaux) côte à côte, une ligne par club
    fn c_onglet_rivalites(&mut self, groupe: i64) -> Result<()> {
        let texte = self.tx("Rivalités", "Rivalries");
        let page = self.c_onglet(groupe, 1, &texte, "Rivalites")?;
        let css = css! { "margin-top" => 8, "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0 };
        let rang = self.rangee(page, css)?;
        for (i, nom) in ["derbies-view", "fierce-rivals-view", "other-rivals-view"].into_iter().enumerate() {
            if i > 0 {
                let d = self.copier("ClubInfoRivalriesBlock", "séparateur", rang, vec![], |t, r| t.template_alias(r) == "layout-divider-solid-vertical")?;
                self.o.t.set_classes(d, ["layout-divider-solid-vertical", "margin-horizontal-global-gap-regular"].map(String::from).to_vec());
            }
            let css = css! {
                "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "min-height" => 0, "max-width" => pct(100.0),
                "max-height" => pct(100.0), "height-auto" => MOT_AUTO, "align-self" => "stretch",
            };
            let vue = self.copier("ClubInfoRivalriesBlock", nom, rang, css, |t, r| t.nom(r) == nom)?;
            for x in self.o.t.parcours(Some(vue)) {
                match typ(&self.o.t, x).to_string().as_str() {
                    "SIScrollView" => {
                        sd_set(&mut self.o.t, x, "verticalScrollerVisibility", Value::Int(0));
                        let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-height" => 0, "overflow" => "hidden" };
                        let place = self.boite(vue, css, &[])?;
                        self.o.t.deplacer(x, place, None)?;
                        self.reduire(x, ZOOM_RIVAUX, ZOOM_RIVAUX, vec![])?;
                        self.echelle(x, ZOOM_RIVAUX, ZOOM_RIVAUX)?;
                    }
                    "WrappedObjectList" => {
                        self.o.t.set_classes(x, vec![]);
                        self.style(x, css! { "flex-direction" => "column", "flex-wrap" => "nowrap", "height-auto" => MOT_AUTO })?;
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    /// texte à gauche, courbe du championnat à droite ; honneurs retirés (salle des trophées juste au-dessus)
    fn c_a_propos(&mut self, about: i64) -> Result<()> {
        let t = &self.o.t;
        let defile = t.enfants(about).into_iter().find(|k| typ(t, *k) == "SIScrollView").ok_or_else(|| absent("à propos du club"))?;
        let du_nom = |n: &str| t.enfants(defile).into_iter().find(|k| t.nom(*k) == n).ok_or_else(|| absent("à propos du club"));
        let (texte, courbe, honneurs) = (du_nom("ClubInfoText")?, du_nom("InactiveClubCheck")?, du_nom("ClubHonours")?);
        self.o.t.retirer(honneurs);
        let rang = self.boite_en(defile, css! { "flex-direction" => "row", "width" => pct(100.0) }, &[], "", Some(0))?;
        self.o.t.deplacer(texte, rang, None)?;
        self.style(texte, css! { "width" => pct(28.0), "flex-shrink" => 0, "margin-right" => 24, "white-space" => "normal" })?;
        self.o.t.deplacer(courbe, rang, None)?;
        self.style(courbe, css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0 })?;
        let h = self.du_nom(Some(courbe), "LeagueHistory")?;
        self.o.t.set_classes(h, vec!["align-items-start".into()]);
        self.style(h, css! { "margin-bottom" => 0 })
    }

    /// le cadre de la page, plus grand que l'écran puis réduit d'autant
    fn c_zoom(&mut self) -> Result<()> {
        let cadre = self.cherche(None, "cadre de la page club", |t, r| t.template_alias(r) == "FigmaBaseSiteTemplate")?;
        let parent = self.o.t.parent_de(cadre).ok_or_else(|| absent("cadre de la page club"))?;
        let i = index_de(&self.o.t, parent, cadre);
        let sw = self.aiguillage(Some(SAISON), parent, &nom_("Zoom"))?;
        self.o.t.deplacer(sw, parent, Some(i))?;
        fixer_classes(&mut self.o.t, sw, &["flex-grow-class"]);
        for (k, z) in ZOOM.into_iter().enumerate() {
            let cl = match k {
                0 => vec!["flex-grow-class", CL_GRAND, classe_texte(0)],
                1 => vec!["flex-grow-class", classe_texte(1)],
                _ => vec!["flex-grow-class"],
            };
            let b = self.boite(sw, vec![], &cl)?;
            let c = self.o.t.cloner(cadre, b, None)?;
            if let Some((x, y)) = z {
                self.reduire(c, x, y, vec![])?;
                self.echelle(c, x, y)?;
            }
        }
        self.o.t.retirer(cadre);
        Ok(())
    }
}

/// rid des données d'un gabarit inclus que ce modèle remplace
pub(crate) fn surcharges(t: &Modele, r: i64) -> Vec<i64> {
    t.elem(r)
        .and_then(|e| e.get("m_SerializedDataOverride"))
        .and_then(Value::as_list)
        .unwrap_or(&[])
        .iter()
        .filter_map(|o| va(o, &["m_SerializedData", "rid"]).and_then(Value::as_i64))
        .collect()
}

/// hauteur de l'en-tête libérée, sur la page club seulement ; haut moins haut en Grand ; cartes des trophées
fn site(o: &mut Ouvert, c: &Contexte, cl: &str) -> Result<()> {
    let racine = o.t.racine().and_then(|r| o.t.enfants(r).first().copied()).ok_or_else(|| absent(SITE))?;
    ajouter_classes(&mut o.t, racine, &[cl]);
    regles_texte(o, racine)?;
    let id = |k: &str| crate::styles::propriete(k).map_or(0, |x| x.0);
    let px = |v: f64| vec![(3, mapv(vec![("unit", Value::Int(1)), ("value", Value::Float(v))]))];
    let i = o.f.ajouter_regle(&[
        (id("height"), String::new(), vec![(1, Value::Int(MOT_AUTO))]),
        (id("flex-shrink"), String::new(), vec![(2, Value::Float(0.0))]),
    ])?;
    selecteur(o, i, 20, &[&[(cl, 3)], &[("site-header-container", 3)]]);
    let i = o.f.ajouter_regle(&[(id("font-size"), String::new(), px(NOM))])?;
    selecteur(o, i, 110, &[&[(CL_NOM, 3)]]);
    let mot = |v: &str| vec![(7, Value::from(v))];
    let i = o.f.ajouter_regle(&[(id("flex-direction"), String::new(), mot("row")), (id("align-items"), String::new(), mot("center"))])?;
    selecteur(o, i, 110, &[&[(CL_FORME, 3)]]);
    let i = o.f.ajouter_regle(&[(id("margin-bottom"), String::new(), px(0.0)), (id("margin-right"), String::new(), px(10.0))])?;
    selecteur(o, i, 110, &[&[(CL_FORME_MOT, 3)]]);
    for (classe, propriete, grand, moyen) in SERRE {
        for (k, v) in [grand, moyen].into_iter().enumerate() {
            let i = o.f.ajouter_regle(&[(id(propriete), String::new(), px(v))])?;
            selecteur(o, i, 110, &[&[(classe_texte(k), 3)], &[(classe, 3)]]);
        }
    }
    // la hauteur intégrée (Petit, Moyen) reste
    let i = o.f.ajouter_regle(&[(id("max-height"), String::new(), px(HAUTEUR_GRAND))])?;
    selecteur(o, i, 110, &[&[(CL_GRAND, 3)], &[(&nom_("Haut"), 6)]]);
    let carte = c.l.ouvrir(CARTE_TROPHEE, false)?;
    let nom = carte.and_then(|m| m.t.parcours(None).into_iter().map(|k| m.t.nom(k)).find(|n| n.ends_with("-mode0")));
    if let Some(nom) = nom {
        // pas dans le modèle : la page Histoire du club s'en sert aussi
        let (z, v, h) = TROPHEE_GRAND;
        let i = o.f.ajouter_regle(&[
            (ECHELLE, String::new(), vec![(2, Value::Float(z)), (2, Value::Float(z))]),
            (id("margin-top"), String::new(), px(v)),
            (id("margin-bottom"), String::new(), px(v)),
            (id("margin-left"), String::new(), px(h)),
            (id("margin-right"), String::new(), px(h)),
        ])?;
        selecteur(o, i, 110, &[&[(cl, 3)], &[(&nom, 6)]]);
    }
    Ok(())
}

/// mot-clé USS « auto »
pub(super) const MOT_AUTO: i64 = 2;

// ------------------------------------------------------------------------------------------------- commandes
fn marques(t: &Modele) -> Vec<i64> {
    t.trouver(|t, r| t.nom(r).starts_with(PREFIXE) || t.classes(r).iter().any(|c| c.starts_with("uipicker-page-club")))
}

fn marque(t: &Modele) -> bool {
    !marques(t).is_empty()
}

/// ClubSiteBlock : enveloppes ouvertes, ajouts retirés
fn defaire(o: &mut Ouvert) -> Result<()> {
    if !marque(&o.t) {
        return Ok(());
    }
    let t = &mut o.t;
    let cache = nom_("Cache");
    for v in t.trouver(|t, r| t.nom(r) == cache) {
        let Some(parent) = t.parent_de(v) else { continue };
        let i = index_de(t, parent, v);
        for (n, k) in t.enfants(v).into_iter().enumerate() {
            t.deplacer(k, parent, Some(i + n))?;
        }
        t.retirer(v);
    }
    for v in marques(t) {
        if existe(t, v) && t.parent_de(v).is_some_and(|p| existe(t, p) && t.enfants(p).contains(&v)) {
            t.retirer(v);
        }
    }
    // nos règles, à la fin de la feuille et portées par plus personne : sinon elle grossit à chaque aller-retour
    let servies: std::collections::HashSet<i64> =
        t.toutes_refs().filter_map(|x| va(x, &["data", "m_RuleIndex"]).and_then(Value::as_i64)).collect();
    if let Some(l) = o.f.valeur.get_mut("m_Rules").and_then(Value::as_list_mut) {
        while l.len() > 1
            && !servies.contains(&(l.len() as i64 - 1))
            && l.last().and_then(|r| r.get("m_ComplexSelectors")).and_then(Value::as_list).is_some_and(<[Value]>::is_empty)
        {
            l.pop();
            o.f.modifiee = true;
        }
    }
    Ok(())
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let (racine, cl) = (c.version(PREFIXE, VERSION), c.version("uipicker-page-club", VERSION));
    let (entete, mut bloc, infos, page) = (c.actuel(ENTETE)?, c.actuel(BLOC)?, c.actuel(INFOS)?, c.actuel(SITE)?);
    let installations = premier(&infos.t, None, |r| infos.t.nom(r).starts_with(INSTALLATIONS)).is_some();
    let t = &entete.t;
    if a_nom(t, &racine)
        && a_nom(&bloc.t, &racine)
        && !page.t.trouver(|t, r| t.classes(r).contains(&cl)).is_empty()
        && c.theme == a_nom(t, &nom_("Lueur"))
        && (installations == a_nom(t, &nom_("Installations")))
    {
        return Ok((true, vec!["page club moderne : déjà posée".into()], vec![]));
    }
    let (entete, page) = (c.original(ENTETE, &marque)?, c.original(SITE, &marque)?);
    defaire(&mut bloc)?;
    let src = c.sources()?;
    let mut bloc2 = c.actuel(BLOC)?;
    defaire(&mut bloc2)?;
    let mut p = P::new(entete, &src, c, PREFIXE);
    p.imposer_source(INFOS, infos);
    p.imposer_source(BLOC, bloc2);
    p.c_entete(&racine)?;
    let mut b = P::new(bloc, &src, c, PREFIXE);
    b.c_bloc(&racine)?;
    let mut z = P::new(page, &src, c, PREFIXE);
    z.c_zoom()?;
    site(&mut z.o, c, &cl)?;
    let mut ecrits = Vec::new();
    for o in [p.o, b.o, z.o] {
        ecrits.extend(ecrire(o, Some(&src))?);
    }
    Ok((true, vec!["page club moderne : posée".into()], ecrits))
}

pub fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    let (ok, mut msgs, mut ecrits) = c.remettre(&[ENTETE, SITE], &marque)?;
    let mut bloc = c.actuel(BLOC)?;
    if marque(&bloc.t) {
        defaire(&mut bloc)?;
        ecrits.extend(ecrire(bloc, None)?);
    }
    if !ecrits.is_empty() {
        msgs = vec!["page club classique remise".into()];
    }
    Ok((ok, msgs, ecrits))
}
