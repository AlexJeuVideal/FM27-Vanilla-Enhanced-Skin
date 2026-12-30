//! Message NXGN (et « 50 meilleurs joueurs du monde », même bloc de FM) : podium des 3 premiers, puis une petite carte par joueur
//! (essai Python essai_nxgn_podium v4, validé par le joueur le 2026-12-30). Pas de couleur de poste ici (sa règle) ; seul le nom
//! ouvre la fiche. Chaque joueur vient de la fonction de FM « élément n° X d'une liste » : une liste en grille n'a rien donné en jeu.
//! TopPlayerRow est gardé pour le mod NxGn : il cherche #players-list, BindingExpect_TopPlayerRow, #player et #2ndHalf, et veut les
//! 50 joueurs construits, une seule fois -> liste de FM hors de vue, avec le nom seulement.

use super::data_equipe::{page, sp, tx, EQUIPE, GRIS_LIGNE, GROS_CHIFFRE, SOUS_TITRE_LIGNE, T, VALEUR_LIGNE};
use super::portail::{nommer, SURVOL};
use super::*;
use crate::moneyball::fiche_data::outils_de;

const VERSION: i64 = 5;
const PREFIXE: &str = "UIPickerNxgnPodium";
const BLOC: &str = "TopPlayersInTheWorldNewsStoryBlock";
const CARTE: &str = "TopPlayerRow";
const CARTE_GUID: &str = "208c1314d8255a844b4f6255d5d0e27a";
/// type de FM « joueur + rang »
const T_RANG: i64 = 1500280673;
const JOUEURS: &str = "TopPlayers.Players";
const RANG: &str = "playerWithRank";
const PLACE: &str = "uipickernxgn";

/// px, une petite carte
const HAUT_CARTE: f64 = 56.0;
const PHOTO: f64 = 38.0;
const ECART: f64 = 10.0;
const PAR_LIGNE: usize = 5;
/// shortcut: 50 joueurs construits un par un, à revoir si FM change la taille du classement
const TOTAL: usize = 50;
const HAUT_PODIUM: f64 = 244.0;

/// une place du podium : px, et la teinte (or, argent, bronze : juste un air)
struct Marche {
    place: usize,
    haut: f64,
    photo: f64,
    teinte: [f64; 4],
}
/// de gauche à droite
const PODIUM: [Marche; 3] = [
    Marche { place: 2, haut: 206.0, photo: 80.0, teinte: [0.80, 0.84, 0.90, 0.24] },
    Marche { place: 1, haut: HAUT_PODIUM, photo: 112.0, teinte: [0.96, 0.77, 0.26, 0.26] },
    Marche { place: 3, haut: 206.0, photo: 80.0, teinte: [0.80, 0.48, 0.24, 0.28] },
];
const MATCHS: &str = "binding.overallappearances.propertyvalue";
const NOTE: &str = "binding.overallaveragerating.propertyvalue";
const STATS: [(T, &str); 4] = [
    (tx("Matchs", "Apps"), MATCHS),
    (tx("Buts", "Goals"), "binding.overallgoals.propertyvalue"),
    (tx("Passes D.", "Assists"), "binding.overallassists.propertyvalue"),
    (tx("Note moy.", "Avg rating"), NOTE),
];
const NOM_LIGNE: [&str; 4] = ["body-md", "global-text-primary", "content-no-wrap", "content-ellipsis"];
const NOM_PLACE: [&str; 2] = ["heading-xl", "global-text-primary"];

/// places de chaque ligne de petites cartes
fn lignes() -> Vec<Vec<usize>> {
    (PODIUM.len() + 1..=TOTAL).collect::<Vec<_>>().chunks(PAR_LIGNE).map(<[usize]>::to_vec).collect()
}

fn variable(place: usize) -> String {
    format!("{PLACE}{place}")
}

impl P<'_> {
    /// dedans : `binding` = le joueur, `team` = son équipe
    fn nx_joueur(&mut self, parent: i64, place: usize, css: Css) -> Result<i64> {
        let joueur = format!("{}.Player", variable(place));
        let rm = self.remap(parent, &[("binding", &joueur, TYPE_PERSONNE)], css.clone())?;
        self.remap(rm, &[("team", "binding.Team", EQUIPE), ("reportcontextteam", "binding.Team", EQUIPE)], css)
    }

    /// BindingSetter de FM avec nos variables et nos fonctions, vide et sans style
    pub(super) fn nx_regleur(&mut self, parent: i64, refs: Vec<Value>, fns: Vec<Value>) -> Result<i64> {
        let reg = self.copier("YouthSetupTile_4x2", "régleur", parent, vec![], |t, r| typ(t, r) == "BindingSetter")?;
        vider(&mut self.o.t, reg);
        fixer_classes(&mut self.o.t, reg, &[]);
        nommer(&mut self.o.t, reg, "");
        for (cle, v) in [("BindFunction", fns), ("ValueVariables", vec![]), ("ReferenceVariables", refs)] {
            super::portail::mettre(&mut self.o.t, reg, cle, Value::List(v));
        }
        Ok(reg)
    }

    fn nx_bloc(&mut self) -> Result<()> {
        let racine = self.du_nom(None, "BindingExpect_TopPlayersInTheWorldBlock")?;
        let zone = self.du_nom(None, "players-list")?;
        self.cherche(Some(zone), "grille des joueurs", |t, r| t.nom(r) == "PlayersGrid" && typ(t, r).ends_with("GridSelector"))?;
        vider(&mut self.o.t, zone);
        self.dt_regles(racine)?;
        let tout = self.colonne(zone, css! { "align-self" => "stretch", "flex-shrink" => 0 })?;
        let nom = self.c.version(PREFIXE, VERSION);
        nommer(&mut self.o.t, tout, &nom);

        let k = outils_de(&|m| self.source(m))?;
        let fns = (1..=TOTAL).map(|n| k.element_n(JOUEURS, &variable(n), n - 1)).collect::<Result<Vec<_>>>()?;
        let refs = (1..=TOTAL).map(|n| k.variable(&variable(n), T_RANG)).collect();
        let reg = self.nx_regleur(tout, refs, fns)?;
        let lignes = lignes();
        let css = css! {
            "height" => HAUT_PODIUM + lignes.len() as f64 * (ECART + HAUT_CARTE), "flex-grow" => 0, "flex-shrink" => 0,
            "align-self" => "stretch", "flex-direction" => "column",
        };
        self.style(reg, css)?;

        let lg = self.rangee(reg, css! { "height" => HAUT_PODIUM, "flex-shrink" => 0, "align-items" => "flex-end" })?;
        for (i, m) in PODIUM.iter().enumerate() {
            self.nx_marche(lg, m, if i + 1 < PODIUM.len() { ECART } else { 0.0 })?;
        }
        for places in lignes {
            let lg = self.rangee(reg, css! { "height" => HAUT_CARTE, "flex-shrink" => 0, "margin-top" => ECART })?;
            // dernière ligne centrée, cartes de la même largeur
            let vides = (PAR_LIGNE - places.len()) as f64 / 2.0;
            let bord = |cote: &'static str| fus(sp(), vec![("flex-grow", vides.into()), ("height", HAUT_CARTE.into()), (cote, (vides * ECART).into())]);
            if vides > 0.0 {
                self.boite(lg, bord("margin-right"), &[])?;
            }
            for &n in &places {
                let ecart = if Some(&n) == places.last() { 0.0 } else { ECART };
                let c = self.boite(lg, fus(sp(), css! { "height" => HAUT_CARTE, "margin-right" => ecart }), &[])?;
                self.nx_petite(c, n)?;
            }
            if vides > 0.0 {
                self.boite(lg, bord("margin-left"), &[])?;
            }
        }
        // pour le mod seulement : les 50 joueurs dans une liste de FM, hors de vue
        let css = css! {
            "position" => "absolute", "left" => 0, "top" => 0, "width" => pct(100.0), "height" => 1, "overflow" => "hidden", "opacity" => 0,
        };
        let cadre = self.boite(tout, css, &[])?;
        self.dt_sans_clic(cadre);
        self.dt_liste(cadre, "Mod", css! { "flex-direction" => "column", "flex-wrap" => "nowrap", "flex-shrink" => 0 }, CARTE_GUID, (JOUEURS, RANG))
    }

    /// photo sans fond
    fn nx_tete(&mut self, parent: i64, cote: f64, css: Css) -> Result<()> {
        let base = css! { "width" => cote, "height" => cote, "flex-shrink" => 0, "align-items" => "center", "justify-content" => "center" };
        let b = self.boite(parent, fus(base, css), &[])?;
        if cote > 60.0 {
            // q_portrait garde la petite photo de FM
            let rm = self.remap(b, &[("person", "binding", TYPE_PERSONNE)], css! { "flex-shrink" => 0 })?;
            self.q_photo(rm, cote)
        } else {
            self.q_portrait(b, cote)
        }
    }

    fn nx_marche(&mut self, parent: i64, m: &Marche, ecart: f64) -> Result<()> {
        let premier = m.place == 1;
        let css = css! { "height" => m.haut, "overflow" => "hidden", "border-radius" => CARTE_ARRONDI, "margin-right" => ecart };
        let b = self.boite(parent, fus(sp(), css), &[])?;
        fond_tuile(&mut self.o, b)?;
        calque(&mut self.o, self.src, b, "", css! { "background-color" => m.teinte }, &[])?;
        let css = css! {
            "width" => pct(100.0), "height" => m.haut, "flex-direction" => "column", "align-items" => "center", "justify-content" => "center",
        };
        let c = self.nx_joueur(b, m.place, css)?;
        self.nx_tete(c, m.photo, css! { "margin-bottom" => 4 })?;
        let css = css! { "align-items" => "center", "justify-content" => "center", "padding-left" => 6, "padding-right" => 6 };
        let lg = self.rangee(c, css)?;
        self.p_info(lg)?;
        self.dt_nom(lg, &SOUS_TITRE_LIGNE)?;
        let lg = self.rangee(c, css! { "margin-top" => 6, "padding-left" => 8, "padding-right" => 8 })?;
        for (titre, chemin) in STATS {
            let k = self.colonne(lg, fus(sp(), css! { "align-items" => "center" }))?;
            let css = css! { "font-size" => if premier { 20 } else { 17 }, "flex-shrink" => 0 };
            let v = self.texte_lie(chemin, k, &VALEUR_LIGNE, css)?;
            if chemin == NOTE {
                self.dt_en_note(v, chemin)?;
            }
            self.dt_fixe(titre, k, &GRIS_LIGNE, css! { "flex-shrink" => 0 })?;
        }
        let coin = self.boite(c, css! { "position" => "absolute", "left" => 12, "top" => 8 }, &[])?;
        self.texte_fixe(&m.place.to_string(), coin, if premier { &GROS_CHIFFRE } else { &NOM_PLACE }, vec![])?;
        let coin = self.boite(c, css! { "position" => "absolute", "right" => 10, "top" => 10 }, &[])?;
        self.q_logo(coin, 30.0)
    }

    /// place, photo, « i » + nom sur les matchs joués, club
    fn nx_petite(&mut self, parent: i64, place: usize) -> Result<()> {
        let css = css! {
            "width" => pct(100.0), "height" => HAUT_CARTE, "flex-direction" => "row", "align-items" => "center",
            "padding-left" => 8, "padding-right" => 10, "border-radius" => CARTE_ARRONDI,
        };
        let p = self.boite(parent, css, &[SURVOL])?;
        fond_tuile(&mut self.o, p)?;
        self.texte_lie(&format!("{}.Ranking", variable(place)), p, &GRIS_LIGNE, css! { "width" => 24, "flex-shrink" => 0 })?;
        let css = css! { "height" => HAUT_CARTE, "flex-direction" => "row", "align-items" => "center" };
        let c = self.nx_joueur(p, place, fus(sp(), css))?;
        self.nx_tete(c, PHOTO, css! { "margin-right" => 8 })?;
        let k = self.colonne(c, fus(sp(), css! { "justify-content" => "center" }))?;
        let n = self.rangee(k, css! { "align-items" => "center" })?;
        self.p_info(n)?;
        self.dt_nom(n, &NOM_LIGNE)?;
        let m = self.rangee(k, css! { "align-items" => "center" })?;
        self.texte_lie(MATCHS, m, &VALEUR_LIGNE, css! { "flex-shrink" => 0, "margin-right" => 5 })?;
        self.dt_fixe(tx("matchs", "apps"), m, &GRIS_LIGNE, css! { "flex-shrink" => 0 })?;
        let b = self.boite(c, css! { "flex-shrink" => 0, "margin-left" => 6 }, &[])?;
        self.q_logo(b, 24.0)
    }

    /// un joueur pour le mod : jamais vu, le moins de choses possible
    fn nx_carte(&mut self) -> Result<()> {
        let e = self.dt_racine("Carte", &[(RANG, T_RANG, false)])?;
        nommer(&mut self.o.t, e, "BindingExpect_TopPlayerRow");
        self.style(e, css! { "height" => 24, "flex-shrink" => 0 })?;
        let p = self.boite_en(e, css! { "height" => 24, "flex-shrink" => 0 }, &[], "player", None)?;
        let n = self.boite_en(p, css! { "flex-shrink" => 0 }, &[], "2ndHalf", None)?; // nom lu par le journal du mod
        self.texte_lie(&format!("{RANG}.Player.Name"), n, &NOM_LIGNE, vec![])?;
        let nom = self.c.version(PREFIXE, VERSION);
        self.boite_en(e, css! { "position" => "absolute", "width" => 0, "height" => 0 }, &[], &nom, None)?;
        Ok(())
    }
}

fn appliquer(c: &Contexte) -> Result<Pose> {
    let src = c.sources()?;
    let mut e = page(c, &src, BLOC, PREFIXE, |p| p.nx_bloc())?;
    e.extend(page(c, &src, CARTE, PREFIXE, |p| p.nx_carte())?);
    Ok((true, vec!["message NXGN : podium et petites cartes".into()], e))
}

fn retirer(c: &Contexte, _classique: bool) -> Result<Pose> {
    c.remettre(&[BLOC, CARTE], &|t| a_prefixe(t, PREFIXE))
}

pub const ECRAN: Ecran = Ecran { nom: "nxgn_podium", parent: None, appliquer, retirer, bundles: &[], autres: None };

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_joueur_a_une_place() {
        let l = lignes();
        let mut places: Vec<usize> = PODIUM.iter().map(|m| m.place).chain(l.iter().flatten().copied()).collect();
        places.sort_unstable();
        assert_eq!(places, (1..=TOTAL).collect::<Vec<_>>());
        assert_eq!(l.last().map(Vec::as_slice), Some(&[49, 50][..]));
    }
}
