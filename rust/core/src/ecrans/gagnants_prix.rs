//! « Gagnants de prix » (Monde, continent, nation, compétition), même présentation pour tous les prix (essai Python
//! essai_gagnants_prix v4, validé par le joueur le 2026-12-30). Données, listes et textes de FM gardés.
//! - Prix de joueur et d'équipe : podium 2 / 1 / 3 de la saison choisie, puis « Tous les gagnants », une carte par saison ; un clic
//!   change le podium. Seul le NOM d'un joueur ouvre sa fiche.
//! - Onze (année, semaine) : grand terrain, et un joueur par ligne à droite. But de l'année : une carte par saison.
//! - Derrière : le fond de la compétition du prix (table de FM, GameBackgroundController). Mêmes images que l'option « fond des
//!   pages » : elle les repeint à la couleur du skin quand les fonds sous licence sont éteints.

use super::data_equipe::{
    page, partout, pl, sp, tx, ACTIF, EQUIPE, GRIS, GRIS_LIGNE, SOUS_TITRE_LIGNE, T, TEXTE_FM, VALEUR_LIGNE,
};
use super::portail::{mettre, nommer, regle};
use super::*;
use crate::hierarchie::OP_SUP;
use crate::moneyball::fiche_data::outils_de;
use crate::moneyball::{args_de, poser_args};
use crate::staff::path_arg;

const VERSION: i64 = 5;
const PREFIXE: &str = "UIPickerGagnantsPrix";
/// cartes par ligne en Grand, Moyen, Petit
const COLONNES: [i64; 3] = [6, 6, 7];
const COLONNES_BUTS: [i64; 3] = [3, 3, 4];
/// px : une saison, une place du podium (sans son titre), un but, un joueur du terrain, un joueur de la liste
const CARTE_HAUT: f64 = 60.0;
const CARTE_PHOTO: f64 = 42.0;
const PLACE_HAUT: f64 = 158.0;
const PLACE_PHOTO: f64 = 92.0;
const BUT_HAUT: f64 = 168.0;
const BUT_PHOTO: f64 = 64.0;
const ONZE_PHOTO: f64 = 64.0;
const ONZE_LARGE: f64 = 150.0;
const LISTE_PHOTO: f64 = 40.0;
const LIGNE_MINI: f64 = 44.0;
const LIGNE_MAXI: f64 = 96.0;
/// marge intérieure de la grande tuile de FM (siblock-padding)
const BORD_FM: f64 = 16.0;
const ECART: f64 = 10.0;
/// ce dont le 1er dépasse
const MARCHE: f64 = 14.0;
/// colonne des stats
const STATS_LARGE: f64 = 190.0;
const PART_TERRAIN: f64 = 1.2;
const PELOUSE_OPACITE: f64 = 0.6;
const ZEBRE: [f64; 4] = [1.0, 1.0, 1.0, 0.045];
const FOND_OPACITE: f64 = 0.55;
const CHOISI_OPACITE: f64 = 0.35;
/// titre, largeur, donnée. Du texte, comme FM : `averagerating` est ici « 8,40 », jamais RegularPlayerRatingCell (elle attend un
/// nombre : FM plante)
const LISTE_COLONNES: [(T, f64, &str); 4] = [
    (tx("Poste", "Position"), 110.0, "positionstring"),
    (tx("Matchs", "Apps"), 70.0, "appearances"),
    (tx("Buts", "Goals"), 60.0, "goals"),
    (tx("Note", "Rating"), 80.0, "averagerating"),
];
/// place, nom chez FM, teinte (or, argent, bronze) ; de gauche à droite
const PODIUM: [(i32, &str, [f64; 4]); 3] = [
    (2, "2ndPlace", [0.80, 0.84, 0.90, 0.24]),
    (1, "1stPlace", [0.96, 0.77, 0.26, 0.26]),
    (3, "3dPlace", [0.80, 0.48, 0.24, 0.28]),
];
/// n° de la compétition -> son image. Sans la Coupe du monde (1301385) : hors du bundle que l'option repeint.
const FONDS: [(i32, &str); 29] = [
    (11, "b1977fe656aaba643b270b760d60faa1"), (12, "54b9b02e44763d2449b981c6781c04d5"), (13, "f2df4cab100758f43898acd4e63c7eda"),
    (14, "98d8f97953ff09d47bfe05afd55b50b8"), (1301429, "98d8f97953ff09d47bfe05afd55b50b8"),
    (1301427, "92296dcc207ecb94fa8d2fce1732a3ab"), (1301394, "4fd7f35918f197241bbd9a3760022b1c"),
    (1301396, "d84f41036107e9f4b96d2b5630d83591"), (31051584, "902ecf586430c6a4ca0880d270837ca6"),
    (1301397, "e42c652cef119b04aa840ea332b3f870"), (2000179924, "b0bcb979437b83d4a9ce603d6d532957"),
    (22, "1f8a43606555e7447b1440fa7f7b7d86"), (23, "1f8a43606555e7447b1440fa7f7b7d86"),
    (92030194, "1f8a43606555e7447b1440fa7f7b7d86"), (35010926, "5730df730822c0541a55326cf063a83f"),
    (2000148115, "7965e3b3593e6ef4384e03001ecce12b"), (29, "410e7c3d100e122498a034b489a16615"),
    (30, "6e345ead841a5154ba1261d79d665583"), (33, "001378f5301145549ab41054e3f34d15"), (6, "0b9333bc97eb2ff4c812b8ff349562e0"),
    (7880000, "f7d32ca98fedb404cb95c2fb7c472b23"), (7920263, "2794869213bbab240b90ff5d4d8d08f0"),
    (2000149107, "34a4f55bf69142d44bb9775e9c3ba88f"), (2000101095, "dbc6237ff44b0a64cbc8d2bc46833027"),
    (2000107193, "8abd710b67da8974583e9006df04fd8b"), (2000132563, "1f662cd64838688458915e0f27da8d43"),
    (130023, "0766f73cad963ea4d8a0398487845047"), (130024, "be1604d43ee2f6941acda0436507de2a"),
    (2000543964, "0d9b0fff8cb098940ae9f3b9869fb453"),
];

const MONDE: &str = "ContinentAwardWinnersBlock";
const NATION: &str = "NationAwardWinnersBlock";
const COMPETITION: &str = "CompetitionSiteAboutAwardWinnersBlock";
const JOUEUR: &str = "CompetitionSiteAboutAwardWinnersBlockBestPlayerListRow";
const EQUIPES: &str = "CompetitionSiteAboutAwardWinnersBlockBestSquadListRow";
const BUT: &str = "CompetitionSiteAboutAwardWinnersBlockBestGoalRow";
const BUT_CARTE: &str = "CompetitionSiteAboutAwardWinnersBlockBestGoalInnerRow";
const BUT_GUID: &str = "e2dcdae225d59b54f8ec727833514e01";
/// cités par aucun bundle (2026-12-30) ; le joueur de terrain de FM sert aussi à un article
const CARTE: &str = "ClubSiteCard";
const CARTE_GUID: &str = "81020f24cbf8a7e40998721388023eb9";
const PION: &str = "IGESearchRow";
const PION_GUID: &str = "91b447129218929458610eb09d3d3d46";
/// FM d'avant : terrain inclus par la page Monde
const TERRAIN_FM: &str = "CompetitionSiteAboutAwardWinnersBestTeamPitchBlock";
const MODELES: [&str; 9] = [MONDE, NATION, COMPETITION, JOUEUR, EQUIPES, BUT, BUT_CARTE, CARTE, PION];
/// un des joueurs de selectedhistory.Winners
const T_JOUEUR_ONZE: i64 = 1450127687;
/// « awardhistoryitem »
const T_SAISON: i64 = 2052272500;
const T_NATION: i64 = 1145176074;
const ONZE: &str = "uipickeronze";
const CHOIX: &str = "selectedwinner";
const CHOISI: &str = "UIPickerGagnantsPrix-choisi";
const VOILE: &str = "UIPickerGagnantsPrix-voile";
/// BindIntComparisonToSwitch : enfant 1 si vrai, 0 sinon
const FN_COMPARE: &str = "f6f314e9";
const LISTE: &str = "StreamedObjectList";
const NOM_LIGNE: [&str; 4] = ["body-md", "global-text-primary", "content-no-wrap", "content-ellipsis"];
const TITRE_LIGNE: [&str; 4] = ["heading-xl", "global-text-primary", "content-no-wrap", "content-ellipsis"];
const ACCENT_LIGNE: [&str; 4] = ["heading-xl", "tifo-text-brand-horizon", "content-no-wrap", "content-ellipsis"];

fn colonne_pleine() -> Css {
    fus(sp(), css! { "flex-direction" => "column", "align-self" => "stretch" })
}

fn pleine_largeur(haut: f64) -> Css {
    css! { "height" => haut, "width" => pct(100.0), "flex-shrink" => 0 }
}

impl P<'_> {
    fn gp_type(&self, depuis: Option<i64>, genre: &str) -> Result<i64> {
        self.cherche(depuis, genre, |t, r| typ(t, r) == genre)
    }

    fn gp_racine(&self) -> Result<i64> {
        self.o.t.racine().and_then(|r| self.o.t.enfants(r).first().copied()).ok_or_else(|| absent("racine"))
    }

    fn gp_parent(&self, r: i64) -> Result<i64> {
        self.o.t.parent_de(r).ok_or_else(|| absent("parent"))
    }

    /// élément de FM gardé, sans ses styles
    fn gp_nu(&mut self, r: i64, css: Css, classes: &[&str]) -> Result<()> {
        fixer_classes(&mut self.o.t, r, classes);
        self.style(r, css)
    }

    /// SIVisible sur une donnée, étiré
    fn gp_si(&mut self, parent: i64, chemin: &str, inverse: bool) -> Result<i64> {
        let v = self.si(parent, chemin, inverse)?;
        self.style(v, css! { "align-self" => "stretch" })?;
        Ok(v)
    }

    fn gp_marque(&mut self, parent: i64) -> Result<()> {
        let nom = self.c.version(PREFIXE, VERSION);
        self.boite_en(parent, css! { "position" => "absolute", "width" => 0, "height" => 0 }, &[], &nom, None)?;
        Ok(())
    }

    /// photo de « person », sans couleur de poste
    fn gp_tete(&mut self, parent: i64, cote: f64, css: Css) -> Result<()> {
        let base = css! { "width" => cote, "height" => cote, "flex-shrink" => 0, "align-items" => "center", "justify-content" => "center" };
        let b = self.boite(parent, fus(base, css), &[])?;
        // q_portrait garde la petite photo de FM
        if cote > 60.0 { self.q_photo(b, cote) } else { self.q_portrait(b, cote) }
    }

    /// dedans : binding / person = le joueur, team = son équipe
    fn gp_personne(&mut self, parent: i64, joueur: &str, equipe: Option<&str>, css: Css, index: Option<usize>) -> Result<i64> {
        let mut liens = vec![("binding", joueur, TYPE_PERSONNE), ("person", joueur, TYPE_PERSONNE)];
        if let Some(e) = equipe {
            liens.extend([("team", e, EQUIPE), ("reportcontextteam", e, EQUIPE)]);
        }
        self.remap_en(parent, &liens, css, index)
    }

    fn gp_nom(&mut self, parent: i64, classes: &[&str]) -> Result<()> {
        let lg = self.rangee(parent, css! { "align-items" => "center", "min-width" => 0 })?;
        self.p_info(lg)?;
        self.dt_nom(lg, classes)
    }

    fn gp_sans_barre(&mut self, liste: i64, haut: f64) {
        const JAMAIS: i64 = 2;
        mettre(&mut self.o.t, liste, "FixedElementSize", Value::Float(haut));
        mettre(&mut self.o.t, liste, "VerticalScrollerVisibility", Value::Int(JAMAIS));
        mettre(&mut self.o.t, liste, "HorizontalScrollerVisibility", Value::Int(JAMAIS));
    }

    // ---------- le fond de la compétition
    /// aiguillage « chemin == valeur » : rien, ou la case rendue ; seule la branche choisie est construite
    fn gp_compare(&mut self, parent: i64, chemin: &str, valeur: i32) -> Result<i64> {
        let (s, r) = self.trouver(NATION, "comparaison de FM", |t, r| {
            typ(t, r) == "BindableSwitchElement"
                && t.sd(r)
                    .and_then(|d| va(d, &["Binding", "m_visualFunction", "m_target", "m_guid"]))
                    .and_then(Value::as_str)
                    .is_some_and(|g| g.starts_with(FN_COMPARE))
        })?;
        let mut liaison = s.t.sd(r).and_then(|d| d.get("Binding")).cloned().ok_or_else(|| absent("comparaison de FM"))?;
        let f = path_arg(liaison.get("m_visualFunction").unwrap_or(&Value::None), chemin)?;
        liaison.set("m_visualFunction", f);
        let sw = self.dt_aiguille(parent, chemin, "")?;
        sd_set(&mut self.o.t, sw, "Binding", liaison);
        let mut args = args_de(&self.o.t, sw, "Binding")?;
        let [op, nombre, ..] = args.as_mut_slice() else { return Err(absent("comparaison de FM : arguments")) };
        op.1 = OP_EGAL.to_le_bytes().to_vec();
        nombre.1 = valeur.to_le_bytes().to_vec();
        poser_args(&mut self.o.t, sw, "Binding", &args);
        self.gp_nu(sw, plein(), &[])?;
        self.dt_sans_clic(sw);
        self.boite(sw, vec![], &[])?;
        self.boite(sw, plein(), &[])
    }

    fn gp_image(&mut self, parent: i64, guid: &str) -> Result<()> {
        let r = self.nomme("GameWorldBackground", "background_image", parent, vec![])?;
        let t = &mut self.o.t;
        vider(t, r);
        fixer_classes(t, r, &["siimage"]);
        sd_set(t, r, "name", Value::from(""));
        sd_set(t, r, "name_UxmlAttributeFlags", Value::Int(0));
        sd_set(t, r, "ImageKind", Value::Int(0));
        mettre(t, r, "ScaleMode", Value::Int(0)); // étirée sur la boîte (mêmes proportions)
        sd_set(t, r, "StaticImage_UxmlAttributeFlags", Value::Int(1));
        sd_set(t, r, "Binding_UxmlAttributeFlags", Value::Int(0));
        let d = t.sd_mut(r).ok_or_else(|| absent("image de fond"))?;
        poser(d, &["StaticImage", "m_AssetGUID"], Value::from(guid));
        let b = d.get_mut("Binding").ok_or_else(|| absent("image de fond"))?;
        lier(b, "");
        b.set("m_kind", Value::Int(0));
        poser(b, &["m_visualFunction", "m_outputs", "m_variable", "m_argumentBytes"], Value::List(vec![]));
        self.dt_sans_clic(r);
        self.style(r, fus(plein(), css! { "width" => pct(100.0), "height" => pct(100.0), "opacity" => FOND_OPACITE }))
    }

    /// l'image de la compétition derrière tout le contenu ; une seule est chargée
    fn gp_fond(&mut self, parent: i64, chemin: &str) -> Result<()> {
        let css = css! {
            "overflow" => "hidden", "border-radius" => 8, "left" => -BORD_FM, "top" => -BORD_FM, "right" => -BORD_FM, "bottom" => -BORD_FM,
        };
        let zone = calque(&mut self.o, self.src, parent, &format!("{PREFIXE}Fond"), fus(partout(), css), &[])?;
        self.o.t.deplacer(zone, parent, Some(0))?;
        for (numero, guid) in FONDS {
            let b = self.gp_compare(zone, chemin, numero)?;
            self.dt_sans_clic(b);
            self.gp_image(b, guid)?;
        }
        Ok(())
    }

    // ---------- podium
    /// une place de FM (titre + liste d'un seul gagnant) en tuile teintée
    fn gp_place(&mut self, r: i64, teinte: [f64; 4], css: Css) -> Result<()> {
        let base = css! { "flex-direction" => "column", "padding" => 10, "overflow" => "hidden", "border-radius" => CARTE_ARRONDI };
        self.gp_nu(r, fus(fus(sp(), base), css), &[])?;
        fond_tuile(&mut self.o, r)?;
        let enfants = self.o.t.enfants(r);
        let (titre, suite) = enfants.split_first().ok_or_else(|| absent("titre d'une place"))?;
        self.gp_nu(*titre, css! { "height" => 24, "flex-shrink" => 0 }, &["row-direction-normal", "align-items-center"])?;
        // aiguillage, ou deux SIVisible : la liste, « pas de données »
        for &k in suite {
            self.gp_nu(k, css! { "align-self" => "stretch", "flex-shrink" => 0, "flex-direction" => "column" }, &[])?;
            for x in self.o.t.parcours(Some(k)) {
                if typ(&self.o.t, x) == "SIText" {
                    self.gp_nu(x, css! { "width" => pct(100.0), "height" => PLACE_HAUT, "text-align" => "middle-center" }, &GRIS)?;
                }
            }
        }
        let li = self.gp_type(Some(r), LISTE)?;
        self.gp_nu(li, pleine_largeur(PLACE_HAUT), &[])?;
        self.gp_sans_barre(li, PLACE_HAUT);
        let c = calque(&mut self.o, self.src, r, "", css! { "background-color" => teinte }, &[])?;
        self.o.t.deplacer(c, r, Some(0))
    }

    /// cadre : #PreviousAwardsList (tableau) | séparateur | #SelectedAwardPlayers (3 places)
    fn gp_podium(&mut self, cadre: i64) -> Result<()> {
        let liste = self.du_nom(Some(cadre), "PreviousAwardsList")?;
        let places = self.du_nom(Some(cadre), "SelectedAwardPlayers")?;
        let page = self.gp_parent(places)?;
        if self.o.t.parent_de(liste) != Some(page) {
            return Err(absent("liste et podium côte à côte"));
        }
        self.gp_nu(page, colonne_pleine(), &[])?;
        // du parent de la page jusqu'à la grande tuile de FM comprise
        let (mut ancetres, mut r) = (vec![], page);
        while !self.o.t.classes(r).iter().any(|c| c == "siblock-padding") {
            r = self.gp_parent(r)?;
            ancetres.push(r);
        }
        // monde, nation : la hauteur ne descend pas toute seule
        if !ancetres.iter().any(|&r| typ(&self.o.t, r) == "SIVisible") {
            for r in ancetres {
                self.style(r, colonne_pleine())?;
            }
        }
        let trois = PODIUM.iter().map(|p| self.du_nom(Some(places), p.1)).collect::<Result<Vec<_>>>()?;
        for (parent, gardes) in [(page, vec![liste, places]), (places, trois.clone())] {
            for k in self.o.t.enfants(parent) {
                if !gardes.contains(&k) {
                    self.o.t.retirer(k);
                }
            }
        }
        // le prix, la saison choisie
        let tete = self.rangee(page, css! { "align-items" => "center", "margin-top" => 10, "margin-bottom" => 8 })?;
        let titre = self.du_nom(Some(liste), "text")?;
        self.o.t.deplacer(titre, tete, None)?;
        self.gp_nu(titre, css! { "flex-shrink" => 1, "min-width" => 0 }, &TITRE_LIGNE)?;
        self.texte_lie(&format!("{CHOIX}.DisplayString"), tete, &ACCENT_LIGNE, css! { "margin-left" => 12, "flex-shrink" => 0 })?;
        self.o.t.deplacer(tete, page, Some(0))?;
        // le podium, avant la liste
        self.o.t.deplacer(places, page, Some(1))?;
        self.gp_nu(places, css! { "flex-direction" => "row", "align-self" => "stretch", "flex-shrink" => 0 }, &[])?;
        for (i, ((n, _, teinte), r)) in PODIUM.into_iter().zip(trois).enumerate() {
            self.o.t.deplacer(r, places, Some(i))?;
            let mut css = vec![];
            if i < 2 {
                css.extend(css! { "margin-right" => ECART });
            }
            if n != 1 {
                css.extend(css! { "margin-top" => MARCHE });
            }
            self.gp_place(r, teinte, css)?;
        }
        // toutes les saisons
        vider(&mut self.o.t, liste);
        self.gp_nu(liste, fus(colonne_pleine(), css! { "margin-top" => 10 }), &[])?;
        self.dt_titre(liste, tx("Tous les gagnants", "All winners"), ACTIF, None, vec![], None)?;
        for ((case, _), n) in self.dt_par_taille(liste, pl())?.into_iter().zip(COLONNES) {
            self.gp_galerie(case, n, CARTE_GUID, "binding", CHOIX)?;
        }
        Ok(())
    }

    /// grille de FM dans une zone qui défile : une carte par saison ; la carte cliquée va dans `choix`
    fn gp_galerie(&mut self, parent: i64, colonnes: i64, gabarit: &str, parametre: &str, choix: &str) -> Result<()> {
        let z = self.copier("NationContent", "liste en grille", parent, vec![], |t, r| {
            typ(t, r) == "SIScrollView" && t.enfants(r).into_iter().any(|k| typ(t, k) == "GridSelector")
        })?;
        regle_vide(&mut self.o.t, z);
        self.style(z, fus(sp(), css! { "align-self" => "stretch" }))?;
        let g = self.gp_type(Some(z), "GridSelector")?;
        garder_classes(&mut self.o.t, g, |c| !c.starts_with("quick_start"));
        let sd = self.o.t.sd(g).ok_or_else(|| absent("grille"))?;
        let champ = |k: &str| sd.get(k).cloned().ok_or_else(|| absent(format!("grille : {k}")));
        let (mut modele, mut choisi) = (champ("ItemTemplate")?, champ("SelectionValueBinding")?);
        let lien = path_arg(&champ("VisualFuncBinding")?, "award.PastWinners")?;
        modele.set("m_AssetGUID", Value::from(gabarit));
        choisi.set("m_path", Value::from(choix));
        let clic = !choix.is_empty();
        for (k, v) in [
            ("VisualFuncBinding", lien),
            ("ItemTemplate", modele),
            ("ItemParamName", Value::from(parametre)),
            ("Columns", Value::Int(colonnes)),
            ("SelectionValueBinding", choisi),
            ("SelectedStyle", Value::from(if clic { CHOISI } else { "" })),
            ("SelectingSameItemDeselects", Value::Int(0)),
            ("DefaultSelectFirstElement", Value::Int(i64::from(clic))),
            ("DisableSelection", Value::Int(i64::from(!clic))),
        ] {
            mettre(&mut self.o.t, g, k, v);
        }
        Ok(())
    }

    /// plus beau but : la liste de FM (une saison par ligne) devient une grille
    fn gp_buts(&mut self, liste: i64) -> Result<()> {
        let parent = self.gp_parent(liste)?;
        let titre = self.du_nom(Some(parent), "text")?;
        self.gp_nu(titre, css! { "flex-shrink" => 0, "margin-top" => 10, "margin-bottom" => 8 }, &TITRE_LIGNE)?;
        self.o.t.retirer(liste);
        for ((case, _), n) in self.dt_par_taille(parent, pl())?.into_iter().zip(COLONNES_BUTS) {
            self.gp_galerie(case, n, BUT_GUID, "row", "")?;
        }
        Ok(())
    }

    // ---------- les gabarits
    /// une saison : photo | saison, stat, « i » + nom | logo ; un club si le prix va à une équipe
    fn gp_saison(&mut self) -> Result<()> {
        let e = self.dt_racine("Carte", &[("binding", T_SAISON, false)])?;
        let nom = self.c.version(PREFIXE, VERSION);
        nommer(&mut self.o.t, e, &nom);
        self.style(e, css! { "width" => pct(100.0) })?;
        let css = css! { "height" => CARTE_HAUT, "flex-direction" => "column", "overflow" => "hidden", "border-radius" => CARTE_ARRONDI };
        let c = self.boite(e, fus(css, marges(ECART / 2.0)), &[&classe("carte")])?;
        fond_tuile(&mut self.o, c)?;
        calque(&mut self.o, self.src, c, "", vec![], &[ACTIF, VOILE])?;
        calque(&mut self.o, self.src, c, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
        regle(&mut self.o, &[(&format!(".{VOILE}"), false)], vec![(OPACITE, vec![(2, Value::Float(0.0))])], None, 0)?;
        let c = self.remap(c, &[("saison", "binding", T_SAISON)], css! { "align-self" => "stretch", "flex-shrink" => 0 })?;
        const JOUEUR_PRIX: &str = "saison.winnerdefault.Person";
        const EQUIPE_PRIX: &str = "saison.winnerdefault.Team";
        let rang = css! {
            "height" => CARTE_HAUT, "flex-direction" => "row", "align-items" => "center", "padding-left" => 8, "padding-right" => 8,
        };
        let saison = |s: &mut Self, k: i64| s.texte_lie("saison.displaystring", k, &GRIS_LIGNE, css! { "flex-shrink" => 0 });

        let v = self.gp_si(c, JOUEUR_PRIX, false)?;
        let p = self.gp_personne(v, JOUEUR_PRIX, Some(EQUIPE_PRIX), rang.clone(), None)?;
        self.gp_tete(p, CARTE_PHOTO, css! { "margin-right" => 8 })?;
        let k = self.colonne(p, fus(sp(), css! { "justify-content" => "center" }))?;
        let lg = self.rangee(k, css! { "align-items" => "center", "justify-content" => "space-between", "height" => 18 })?;
        saison(self, lg)?;
        let css = css! { "align-items" => "center", "align-self" => "center", "flex-shrink" => 1, "min-width" => 0, "margin-left" => 8 };
        let s = self.rangee(lg, css)?;
        let css = css! { "flex-shrink" => 0, "margin-right" => 4 };
        self.texte_lie("saison.winnerdefault.StatValue.PropertyValue", s, &VALEUR_LIGNE, css)?;
        let css = css! { "flex-shrink" => 1, "min-width" => 0 };
        self.texte_lie("saison.winnerdefault.StatValue.DisplayValue", s, &GRIS_LIGNE, css)?;
        self.gp_nom(k, &NOM_LIGNE)?;
        let b = self.boite(p, css! { "flex-shrink" => 0, "margin-left" => 6 }, &[])?;
        self.q_logo(b, 24.0)?;

        let v = self.gp_si(c, JOUEUR_PRIX, true)?;
        let sans = self.boite(v, css! { "flex-direction" => "column" }, &[])?;
        let v = self.gp_si(sans, EQUIPE_PRIX, false)?;
        let q = self.remap(v, &[("team", EQUIPE_PRIX, EQUIPE)], rang.clone())?;
        let b = self.boite(q, css! { "flex-shrink" => 0, "margin-right" => 10 }, &[])?;
        self.q_logo(b, 36.0)?;
        let k = self.colonne(q, fus(sp(), css! { "justify-content" => "center" }))?;
        saison(self, k)?;
        self.texte_lie("team.Name", k, &NOM_LIGNE, css! { "max-width" => pct(100.0) })?;
        let v = self.gp_si(sans, EQUIPE_PRIX, true)?;
        let css = css! { "flex-direction" => "column", "align-items" => "flex-start", "justify-content" => "center" };
        let k = self.boite(v, fus(rang, css), &[])?;
        saison(self, k)?;
        self.dt_fixe(tx("Non attribué", "Not awarded"), k, &GRIS, vec![])?;
        Ok(())
    }

    /// le contenu d'une place : grande photo | « i » + nom, âge et poste, nation, club | stats de FM
    fn gp_ligne_joueur(&mut self) -> Result<()> {
        let racine = self.gp_type(None, "BindingExpect")?;
        self.dt_regles(racine)?;
        self.style(racine, css! { "width" => pct(100.0) })?;
        let stats = self.du_nom(None, "StatList")?;
        let stats = self.gp_parent(stats)?;
        let lg = self.gp_parent(stats)?;
        let cadre = self.gp_parent(lg)?;
        let ancien = self.gp_type(Some(lg), "BindingRemapper")?;
        let nation = self.cherche(Some(ancien), "cellule de la nation", |t, r| t.template_alias(r) == "NationCell")?;
        let ligne = css! { "height" => PLACE_HAUT, "flex-direction" => "row", "align-items" => "center" };
        self.gp_nu(lg, fus(ligne.clone(), css! { "width" => pct(100.0) }), &[])?;
        let p = self.gp_personne(lg, "row.Person", Some("row.Team"), fus(sp(), ligne), Some(0))?;
        self.gp_tete(p, PLACE_PHOTO, css! { "margin-right" => 12 })?;
        let k = self.colonne(p, fus(sp(), css! { "justify-content" => "center" }))?;
        self.gp_nom(k, &SOUS_TITRE_LIGNE)?;
        let a = self.rangee(k, css! { "align-items" => "center", "margin-top" => 3 })?;
        self.texte_lie("row.Age", a, &TEXTE_FM, css! { "flex-shrink" => 0, "margin-right" => 4 })?;
        self.dt_fixe(tx("ans", "years old"), a, &GRIS, css! { "flex-shrink" => 0, "margin-right" => 12 })?;
        let souple = || css! { "flex-shrink" => 1, "min-width" => 0 };
        self.texte_lie("person.BestPositionShortString", a, &NOM_LIGNE, souple())?;
        let n = self.remap(k, &[("nation", "row.Person.Nation", T_NATION)], css! { "margin-top" => 3, "overflow" => "hidden" })?;
        self.o.t.cloner(nation, n, None)?;
        let a = self.rangee(k, css! { "align-items" => "center", "margin-top" => 5 })?;
        let b = self.boite(a, css! { "flex-shrink" => 0, "margin-right" => 6 }, &[])?;
        self.q_logo(b, 20.0)?;
        self.texte_lie("team.Name", a, &NOM_LIGNE, souple())?;
        self.o.t.retirer(ancien);
        // « pas de données » : FM le fait à la largeur de son ancienne colonne
        for r in self.o.t.enfants(racine) {
            if r != cadre {
                let k = *self.o.t.enfants(r).first().ok_or_else(|| absent("« pas de données »"))?;
                self.style(k, css! { "width" => pct(100.0), "height" => PLACE_HAUT })?;
            }
        }
        let css = css! {
            "width" => STATS_LARGE, "flex-shrink" => 0, "flex-direction" => "column", "justify-content" => "center", "margin-left" => 10,
        };
        self.gp_nu(stats, css, &[])?;
        self.gp_marque(racine)
    }

    /// cellule de club et 4 lignes de FM, à la taille d'une place
    fn gp_ligne_equipe(&mut self) -> Result<()> {
        let racine = self.gp_type(None, "BindingExpect")?;
        self.style(racine, css! { "width" => pct(100.0) })?;
        let lg = *self.o.t.enfants(racine).first().ok_or_else(|| absent("ligne d'équipe"))?;
        let [club, stats] = self.o.t.enfants(lg)[..] else { return Err(absent("club et stats")) };
        let css = css! { "height" => PLACE_HAUT, "width" => pct(100.0), "flex-direction" => "row", "align-items" => "center" };
        self.gp_nu(lg, css, &[])?;
        self.gp_nu(club, fus(sp(), css! { "overflow" => "hidden" }), &[])?;
        let css = css! { "width" => STATS_LARGE, "flex-shrink" => 0, "flex-direction" => "column", "margin-left" => 10 };
        self.gp_nu(stats, css, &[])?;
        self.gp_marque(racine)
    }

    /// une saison de plus beaux buts en une carte ; 2e et 3e dessous, seulement s'ils existent
    fn gp_saison_buts(&mut self) -> Result<()> {
        let racine = self.gp_type(None, "BindingExpect")?;
        self.style(racine, css! { "width" => pct(100.0) })?;
        let ancien = *self.o.t.enfants(racine).first().ok_or_else(|| absent("saison de buts"))?;
        let css = css! { "flex-direction" => "column", "padding" => 12, "overflow" => "hidden", "border-radius" => CARTE_ARRONDI };
        let c = self.boite(racine, fus(css, marges(ECART / 2.0)), &[])?;
        fond_tuile(&mut self.o, c)?;
        let css = css! { "font-size" => 18, "flex-shrink" => 0, "margin-bottom" => 6 };
        self.texte_lie("row.DisplayString", c, &ACCENT_LIGNE, css)?;
        for (n, nom) in [(1, "1stPlace"), (2, "2ndPlace"), (3, "3dPlace")] {
            let r = self.du_nom(Some(ancien), nom)?;
            let [titre, _, vide] = self.o.t.enfants(r)[..] else { return Err(absent(format!("{nom} : titre, liste, vide"))) };
            self.o.t.retirer(if n == 1 { titre } else { vide });
            for k in self.o.t.enfants(r) {
                let classes: &[&str] = if k == titre { &["row-direction-normal"] } else { &[] };
                self.gp_nu(k, css! { "flex-shrink" => 0 }, classes)?;
            }
            let li = self.gp_type(Some(r), LISTE)?;
            self.gp_nu(li, pleine_largeur(BUT_HAUT), &[])?;
            self.gp_sans_barre(li, BUT_HAUT);
            let ou = if n == 1 { c } else { self.si_entier(c, "row.WinnersCount", OP_SUP, n - 1)? };
            self.o.t.deplacer(r, ou, None)?;
            self.gp_nu(r, css! { "flex-direction" => "column", "flex-shrink" => 0, "align-self" => "stretch" }, &[])?;
        }
        self.o.t.retirer(ancien);
        self.gp_marque(racine)
    }

    /// un but : photo, « i » + nom, date | club contre club | description
    fn gp_carte_but(&mut self) -> Result<()> {
        let racine = self.gp_racine()?;
        self.dt_regles(racine)?;
        let anciens = self.o.t.enfants(racine);
        let (club, contre, autre) = (self.du_nom(None, "Team")?, self.du_nom(None, "VS")?, self.du_nom(None, "OppositeTeam")?);
        let date = self.du_nom(None, "Date")?;
        let texte = self.cherche(None, "description du but", |t, r| {
            t.liaison(r, "TextBinding").as_deref() == Some("innerrow.GoalDescriptionString")
        })?;
        self.gp_nu(racine, css! { "height" => BUT_HAUT, "width" => pct(100.0), "flex-direction" => "column" }, &[])?;
        let css = css! { "height" => BUT_PHOTO, "flex-shrink" => 0, "flex-direction" => "row", "align-items" => "center" };
        let haut = self.gp_personne(racine, "innerrow.Person", None, css, None)?;
        self.gp_tete(haut, BUT_PHOTO, css! { "margin-right" => 10 })?;
        let k = self.colonne(haut, fus(sp(), css! { "justify-content" => "center" }))?;
        self.gp_nom(k, &SOUS_TITRE_LIGNE)?;
        self.o.t.deplacer(date, k, None)?;
        self.gp_nu(date, css! { "margin-top" => 3 }, &["global-text-secondary"])?;
        let lg = self.rangee(racine, css! { "height" => 34, "align-items" => "center", "margin-top" => 4 })?;
        for r in [club, contre, autre] {
            self.o.t.deplacer(r, lg, None)?;
        }
        for r in [club, autre] {
            self.gp_nu(r, css! { "flex-shrink" => 1, "min-width" => 0, "overflow" => "hidden" }, &[])?;
        }
        let css = css! { "margin-left" => 8, "margin-right" => 8, "flex-shrink" => 0 };
        self.gp_nu(contre, css, &["global-text-secondary"])?;
        self.o.t.deplacer(texte, racine, None)?;
        let css = css! { "white-space" => "normal", "margin-top" => 4, "flex-shrink" => 1, "overflow" => "hidden" };
        self.gp_nu(texte, css, &GRIS)?;
        for r in anciens {
            self.o.t.retirer(r);
        }
        self.gp_marque(racine)
    }

    // ---------- le onze
    /// lg : la rangée terrain / tableau de FM, refaite
    fn gp_onze(&mut self, lg: i64) -> Result<()> {
        vider(&mut self.o.t, lg);
        self.gp_nu(lg, fus(sp(), css! { "flex-direction" => "row", "align-self" => "stretch", "margin-top" => 10 }), &[])?;
        let tuile = || fus(colonne_pleine(), css! { "overflow" => "hidden", "border-radius" => CARTE_ARRONDI });
        let g = self.boite(lg, fus(tuile(), css! { "flex-grow" => PART_TERRAIN, "margin-right" => ECART, "padding" => 24 }), &[])?;
        let css = css! { "opacity" => PELOUSE_OPACITE };
        calque(&mut self.o, self.src, g, "", css, &["tactics-collapsable-pitch-grass-colour"])?;
        let p = self.copier(COMPETITION, "terrain", g, vec![], |t, r| typ(t, r) == "FMTacticsPanel")?;
        // sans sa classe : 452 x 660 px fixes
        self.gp_nu(p, fus(sp(), css! { "align-self" => "stretch", "width" => pct(100.0) }), &[])?;
        let mut pion = self.o.t.sd(p).and_then(|d| d.get("PositionTemplateAsset")).cloned().ok_or_else(|| absent("joueur du terrain"))?;
        pion.set("m_AssetGUID", Value::from(PION_GUID));
        mettre(&mut self.o.t, p, "FillAllAvailableSpace", Value::Int(1));
        mettre(&mut self.o.t, p, "PositionTemplateAsset", pion);

        let d = self.boite(lg, fus(tuile(), css! { "padding" => 12 }), &[])?;
        fond_tuile(&mut self.o, d)?;
        let tete = self.dt_titre(d, tx("Joueurs", "Players"), ACTIF, None, vec![], None)?;
        self.boite(tete, css! { "flex-grow" => 1 }, &[])?;
        for (titre, large, _) in LISTE_COLONNES {
            self.dt_fixe(titre, tete, &GRIS_LIGNE, css! { "width" => large, "flex-shrink" => 0, "text-align" => "middle-center" })?;
        }
        let k = outils_de(&|m| self.source(m))?;
        let nom = |n: usize| format!("{ONZE}{n}");
        let refs = (0..11).map(|n| k.variable(&nom(n), T_JOUEUR_ONZE)).collect();
        let fns = (0..11).map(|n| k.element_n("selectedhistory.Winners", &nom(n), n)).collect::<Result<Vec<_>>>()?;
        let reg = self.nx_regleur(d, refs, fns)?;
        self.dt_sans_clic(reg);
        self.style(reg, colonne_pleine())?;
        for n in 0..11 {
            self.gp_ligne_onze(reg, &nom(n), n % 2 == 0)?;
        }
        Ok(())
    }

    /// photo | « i » + nom sur nation et club | poste, matchs, buts, note
    fn gp_ligne_onze(&mut self, parent: i64, chemin: &str, teinte: bool) -> Result<()> {
        let (joueur, equipe) = (format!("{chemin}.Player"), format!("{chemin}.Team"));
        let v = self.gp_si(parent, &joueur, false)?;
        self.style(v, fus(sp(), css! { "min-height" => LIGNE_MINI, "max-height" => LIGNE_MAXI }))?;
        let css = css! { "align-self" => "stretch", "flex-direction" => "row", "align-items" => "center", "padding-left" => 8 };
        let p = self.gp_personne(v, &joueur, Some(&equipe), fus(sp(), css), None)?;
        if teinte {
            calque(&mut self.o, self.src, p, "", css! { "background-color" => ZEBRE }, &[])?;
        }
        self.gp_tete(p, LISTE_PHOTO, css! { "margin-right" => 10 })?;
        let k = self.colonne(p, fus(sp(), css! { "justify-content" => "center" }))?;
        self.gp_nom(k, &NOM_LIGNE)?;
        let a = self.rangee(k, css! { "align-items" => "center", "height" => 18, "overflow" => "hidden" })?;
        let css = css! { "flex-shrink" => 0, "margin-right" => 12 };
        let n = self.remap(a, &[("nation", &format!("{joueur}.Nation"), T_NATION)], css)?;
        self.copier(JOUEUR, "nation", n, vec![], |t, r| t.template_alias(r) == "NationCell")?;
        let b = self.boite(a, css! { "flex-shrink" => 0, "margin-right" => 5 }, &[])?;
        self.q_logo(b, 16.0)?;
        self.texte_lie("team.Name", a, &GRIS_LIGNE, css! { "flex-shrink" => 1, "min-width" => 0 })?;
        for (_, large, champ) in LISTE_COLONNES {
            let classes = if champ == "averagerating" { &VALEUR_LIGNE } else { &NOM_LIGNE };
            let css = css! { "width" => large, "flex-shrink" => 0, "text-align" => "middle-center" };
            self.texte_lie(&format!("{chemin}.{champ}"), p, classes, css)?;
        }
        Ok(())
    }

    /// un joueur du terrain : photo, « i » + nom
    fn gp_pion(&mut self) -> Result<()> {
        let racine = self.dt_racine("Pion", &[("position", T_JOUEUR_ONZE, false)])?;
        let nom = self.c.version(PREFIXE, VERSION);
        nommer(&mut self.o.t, racine, &nom);
        let css = || css! { "width" => ONZE_LARGE, "flex-direction" => "column", "align-items" => "center" };
        self.style(racine, css())?;
        let p = self.gp_personne(racine, "position.Player", None, css(), None)?;
        self.gp_tete(p, ONZE_PHOTO, css! { "margin-bottom" => 2 })?;
        let lg = self.rangee(p, css! { "align-items" => "center", "justify-content" => "center" })?;
        self.p_info(lg)?;
        self.dt_nom(lg, &VALEUR_LIGNE)
    }

    // ---------- les 3 blocs
    fn gp_bloc(&mut self, competition: &str) -> Result<()> {
        let racine = self.gp_racine()?;
        self.dt_regles(racine)?;
        let etapes = [(format!(".{CHOISI}"), false), (format!(".{VOILE}"), false)];
        let etapes: Vec<(&str, bool)> = etapes.iter().map(|(s, d)| (s.as_str(), *d)).collect();
        regle(&mut self.o, &etapes, vec![(OPACITE, vec![(2, Value::Float(CHOISI_OPACITE))])], None, 0)?;
        for r in self.o.t.trouver(|t, r| t.nom(r) == "SelectedAwardPlayers") {
            let cadre = self.gp_parent(r)?;
            self.gp_podium(cadre)?;
        }
        for r in self.o.t.trouver(|t, r| t.nom(r) == "Pitch" || t.template_alias(r) == TERRAIN_FM) {
            let lg = self.gp_parent(r)?;
            let dessus = self.gp_parent(lg)?;
            // Monde : la hauteur ne descend pas toute seule
            if typ(&self.o.t, dessus) == "BindableSwitchElement" {
                self.gp_nu(dessus, colonne_pleine(), &[])?;
            }
            self.gp_onze(lg)?;
        }
        for r in self.o.t.trouver(|t, r| typ(t, r) == LISTE && t.liaison(r, "Binding").as_deref() == Some("award.PastWinners")) {
            self.gp_buts(r)?;
        }
        let donnees = self.du_nom(None, "HasData")?;
        self.gp_fond(donnees, competition)?;
        self.gp_marque(donnees)
    }
}

fn appliquer(c: &Contexte) -> Result<Pose> {
    let src = c.sources()?;
    let mut e = page(c, &src, MONDE, PREFIXE, |p| p.gp_bloc("award.Competition.UniqueId"))?;
    e.extend(page(c, &src, NATION, PREFIXE, |p| p.gp_bloc("award.Competition.UniqueId"))?);
    e.extend(page(c, &src, COMPETITION, PREFIXE, |p| p.gp_bloc("comp.UniqueId"))?);
    e.extend(page(c, &src, JOUEUR, PREFIXE, |p| p.gp_ligne_joueur())?);
    e.extend(page(c, &src, EQUIPES, PREFIXE, |p| p.gp_ligne_equipe())?);
    e.extend(page(c, &src, BUT, PREFIXE, |p| p.gp_saison_buts())?);
    e.extend(page(c, &src, BUT_CARTE, PREFIXE, |p| p.gp_carte_but())?);
    e.extend(page(c, &src, CARTE, PREFIXE, |p| p.gp_saison())?);
    e.extend(page(c, &src, PION, PREFIXE, |p| p.gp_pion())?);
    Ok((true, vec!["Gagnants de prix : podium, saisons, onze, buts et fonds de compétition".into()], e))
}

fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    c.remettre(&MODELES, &|t| a_prefixe(t, PREFIXE))
}

pub const ECRAN: Ecran = Ecran { nom: "gagnants_prix", parent: None, appliquer, retirer, bundles: &[], autres: None };
