//! Mod StatsSaisons activé : les pizzas remplies au PERCENTILE parmi les joueurs du même poste, le choix de la saison et les « P87 » (essai
//! Python essai_pizza_percentile v6, validé en jeu le 2026-12-28). Fiche et Comparaison, et tous les écrans du mode Moneyball.
//! - `stage` (une variable) porte la saison ET le poste : -(1 + poste + 11 x ans), lu par le mod (mod_stats\Saisons.cs Decoder).
//! - FM ne sait pas sortir un percentile d'une ligne de liste : la part est dessinée DANS la ligne du joueur (LIGNE). Autres lignes : vides.
//! - Comparaison : disque de droite, disque de gauche, puis celui de droite encore s'il est plus petit (SECONDE, dans la ligne du joueur de gauche).
//! - `pz_annoncer` dit au mod quel joueur est montré : il le classe au poste choisi même si ce n'est pas le sien.
//! - Joueur sans classement dans son championnat : l'ancienne pizza et une note ; en Comparaison pour les deux, jamais deux échelles mélangées.
//!
//! shortcut: pas de P dans les petites listes de stats des écrans du mode Moneyball ; à ajouter si le joueur les demande.

use super::fiche::{donnee, numero, FLECHE, JOUEURS, POUR_CENT, PLACE, STATS, TOTAL, T_COMPETITION, T_LIGNE, T_LISTE};
use super::*;
use crate::ecrans::data_equipe::partout;
use crate::hierarchie::index_de;
use crate::moneyball::{self, PIZZA_DIAMETRE as D, VAR_ARC};

const VERSION: i64 = 12;
const FICHE: &str = "PlayerAttributesLargeBlock";
const COMPARAISON: &str = "OnThePitchComparisonMainBlock";
/// les autres écrans du mode Moneyball
const AUTRES: [&str; 8] = [
    "PlayerAttributesTooltipBlock", "ScoutingReportBlock_Small", "ScoutingReportBlock_Large", "PlayerRecommendationsMainBlock",
    "RecruitmentPlayerInfoCarouselWidget", "AttributesTableSmall", "AttributesTableTemplateIndividualTraining", "PlayerAttributesComparison",
];
const LIGNE: (&str, &str) = ("PitchPositionValueDropdownRow", "a6b479bb4b25ee44f92b74d410879ed6");
const SECONDE: (&str, &str) = ("TrainingIntensityConditionDropdownRow", "c9664485e8070104298016aec2415631");
/// même début que l'essai Python : ce qu'il a posé se retire pareil
const NOS: &str = "UIPickerPizzaPct";
const MARQUE: &str = "uipicker-pizza-pct-feuille-";
/// début de toutes nos variables
const V: &str = "uipickerpct";
const SAISON: &str = "uipickerpctsaison";
const LISTE: &str = "uipickerpctliste";
const GENRE: &str = "uipickerpctgenre";
const AUTRE: &str = "uipickerpctautre";
const PREMIER: &str = "uipickerpctpremier";
const ETAPE: &str = "uipickerpctetape";
/// 1 = l'ancienne pizza
const MANQUE: &str = "uipickerpctmanque";
const UN: &str = "uipickerpctun";
const ZERO: &str = "uipickerpctzero";
const SEUIL: &str = "uipickerpctseuil";
/// étape de l'autre joueur (Comparaison)
const ETAPE_AUTRE: &str = "uipickerpctetape2";
const ATTENDRE: &str = "uipickerpctattente";
/// Saisons.cs ; 0 = la page (ou le joueur de gauche), 1 = celui de droite, 2 = infobulle et petits tableaux
const ANNONCES: [i64; 3] = [138, 139, 48];
const ATTENTE: i64 = -128;
/// Saisons.cs Joueurs : numéro 1 à 1000 = classé, 1001 à 2000 = absent du classement (le même joueur, + 1000)
const CLASSES: i64 = 1000;
/// Tous, GB, D (C)… : même ordre que Saisons.Postes du mod
const POSTES: i64 = 11;
/// Comparaison : diamètre de la pizza ; valeur 0 = au bord du rond du milieu
const D_C: f64 = 340.0;
const CREUX_C: f64 = 48.0;
/// GENRE : ce que dessine la ligne du joueur. Valeurs d'une ancienne saison, puis les « P87 »
const PART: i64 = 0;
const GROS: i64 = 1;
const DISQUES: i64 = 2;
const TRES_GROS: i64 = 3;
const DROITE: i64 = 4;
const MOYEN: i64 = 5;
/// (genre, taille du texte, hauteur) des P : vue Stats, pizza à sa taille, pizza réduite par une échelle
const RANG: (i64, f64, f64) = (6, 10.0, HAUT);
const RANG_PIZZA: (i64, f64, f64) = (7, 12.5, 16.0);
const RANG_REDUIT: (i64, f64, f64) = (8, 15.0, 19.0);
/// largeur de la case d'un P dans la vue Stats
const CASE: f64 = 27.0;
/// stats que FM classe à l'envers ou pas : part d'avant, saison en cours seulement
const SANS: [&str; 1] = ["TotalExpectedSavePercentage"];
/// stats que le mod classe en plus de `fiche::CLASSEMENTS` (Rang.cs) ; 200 et plus : pas de n° chez FM
const PLUS: [(&str, i64); 7] = [
    ("PossessionLostPer90", 88), ("ConcededPer90", 35), ("HeadersLostPer90", 139), ("PressuresAttemptedPer90", 200),
    ("PressuresCompletedPer90", 201), ("OpenPlayCrossCompletionPercentage", 202), ("GamesWinPercentage", 203),
];
/// stat que FM trie pour nous (Rang.cs Support) : celle à classer est dans les 16 bits du haut, que FM ignore
const SUPPORT: i64 = 46;
const DUEL: [&str; 2] = ["selectedleftplayer", "selectedrightplayer"];
const VUE: &str = "uipickercomparaisonvue";
const POSTE_MB: &str = "uipickermbposte";
const POSTE_C: &str = "uipickerpctmbposte";
const POSTE_S90: &str = "uipickers90poste";
const ROTATION: i64 = 327680;

fn nom(quoi: &str) -> String {
    format!("{NOS}-v{VERSION}-{quoi}")
}

fn ent(n: &str, v: i64) -> Value {
    variable(n, &format!("Int|{v}|"))
}

/// n° de la stat dans les classements du mod
fn classement(stat: &str) -> Option<i64> {
    numero(stat).or_else(|| PLUS.iter().find(|x| x.0 == stat).map(|x| x.1))
}

/// n° chez FM, pour écrire la valeur d'une ancienne saison
fn chez_fm(stat: &str) -> Option<i64> {
    classement(stat).filter(|&n| n < 200)
}

fn suivante() -> Value {
    variable("nextseason", "Bool|0|")
}

/// le code de Saisons.Decoder ; 100 = tous postes, saison en cours, avec la règle du mod (-1 est à FM)
fn etape(poste: i64, ans: i64) -> i64 {
    if poste == 0 && ans == 0 { 100 } else { -(1 + poste + POSTES * ans) }
}

fn a_nous(t: &Modele) -> bool {
    a_prefixe(t, NOS)
}

// ------------------------------------------------------------------------------------------------- lire un écran de l'app
fn vars_de(t: &Modele, r: i64) -> &[Value] {
    t.sd(r).and_then(|d| d.get("ValueVariables")).and_then(Value::as_list).unwrap_or(&[])
}

fn a_var(t: &Modele, r: i64, n: &str) -> bool {
    vars_de(t, r).iter().any(|x| x.get("m_name").and_then(Value::as_str) == Some(n))
}

/// (joueur, stat) dont un style suit la valeur
fn stat_de(t: &Modele, r: i64) -> Option<(&'static str, String)> {
    let f = t.sd(r)?.get("BindFunction")?;
    let f = f.as_list().map_or(Some(f), <[Value]>::first)?;
    fiche::lue(&va(f, &["m_inputs", "m_variable", "m_argumentBytes"]).and_then(octets)?)
}

fn prop(o: &Ouvert, r: i64, id: i64) -> Result<Option<Value>> {
    Ok(regle_de(o, r)?.into_iter().find(|x| x.0 == id).and_then(|x| x.2.into_iter().next()).map(|x| x.1))
}

fn css_id(nom: &str) -> i64 {
    crate::styles::propriete(nom).map_or(-2, |x| x.0)
}

fn px(o: &Ouvert, r: i64, nom: &str) -> Result<Option<f64>> {
    Ok(prop(o, r, css_id(nom))?.and_then(|v| v.get("value").unwrap_or(&v).as_f64()))
}

fn ascendants(t: &Modele, r: i64) -> Vec<i64> {
    std::iter::successors(t.parent_de(r), |&r| t.parent_de(r)).collect()
}

/// une part de la pizza de l'app
struct Part {
    calque: i64,
    clip: i64,
    bout: i64,
    angle: f64,
    d: f64,
    joueur: &'static str,
    stat: String,
}

fn parts_de(o: &Ouvert) -> Result<Vec<Part>> {
    let (t, mut l) = (&o.t, Vec::new());
    let quoi = || absent("part de la pizza");
    for r in t.parcours(None) {
        if !t.classes(r).iter().any(|c| c.starts_with("uipicker-pizza") && c.ends_with("-part-0")) {
            continue;
        }
        let clip = t.parent_de(r).ok_or_else(quoi)?;
        let calque = t.parent_de(clip).ok_or_else(quoi)?;
        if t.nom(calque).starts_with(NOS) {
            continue;
        }
        let pv = t.parent_de(calque).ok_or_else(quoi)?;
        let suivant = *t.enfants(pv).get(index_de(t, pv, calque) + 1).ok_or_else(quoi)?;
        let bout = *t.enfants(suivant).first().ok_or_else(quoi)?;
        let piste = *t.enfants(calque).first().ok_or_else(quoi)?;
        let angle = prop(o, piste, ROTATION)?.and_then(|v| v.get("value").and_then(Value::as_f64)).unwrap_or(0.0);
        let d = px(o, *t.enfants(clip).last().ok_or_else(quoi)?, "width")?.ok_or_else(quoi)?;
        let (joueur, stat) = stat_de(t, clip).ok_or_else(quoi)?;
        if classement(&stat).is_none() {
            return Err(absent(format!("classement de {stat}")));
        }
        l.push(Part { calque, clip, bout, angle, d, joueur, stat });
    }
    Ok(l)
}

/// les textes de cette zone qui écrivent une stat classée
fn textes_de(t: &Modele, zone: i64) -> Vec<(i64, String)> {
    t.parcours(Some(zone)).into_iter().filter_map(|r| Some((r, donnee(t, r).filter(|s| classement(s).is_some())?))).collect()
}

fn page_moneyball(t: &Modele) -> bool {
    a_nom(t, moneyball::NOM)
}

/// ce que LIGNE et SECONDE recopient
struct Morceaux {
    part: Option<(Rc<Ouvert>, i64, i64)>,
    disques: Option<(Rc<Ouvert>, [i64; 2])>,
}

impl Dessin<'_> {
    fn pz_ajouter(&mut self, r: i64, vars: Vec<Value>, fns: Vec<Value>) -> Result<()> {
        for (k, l) in [("ValueVariables", vars), ("BindFunction", fns)] {
            if !l.is_empty() {
                let sd = self.t().sd_mut(r).and_then(|d| d.get_mut(k)).and_then(Value::as_list_mut);
                sd.ok_or_else(|| absent("régleur de poste"))?.extend(l);
            }
        }
        Ok(())
    }

    /// dans `parent` (qui voit type et stage) : une ligne `guid` par joueur du championnat de `joueur`
    fn pz_classement(&mut self, parent: i64, joueur: &str, guid: &str) -> Result<()> {
        let raide = || css! { "flex-shrink" => 0 };
        let mut c = parent;
        let moi = (joueur != "person").then_some(("person", joueur, TYPE_PERSONNE));
        let suite = [("player", "person", TYPE_PERSONNE), ("comp", "player.Division", T_COMPETITION), ("playerstatslist", "comp.PlayerStats", T_LISTE)];
        for m in moi.into_iter().chain(suite) {
            c = self.f_renvoi(c, m)?;
            self.regle(c, raide())?;
        }
        c = self.regler(c, &[TOTAL], vec![calcul::nombre(JOUEURS, TOTAL, true)])?;
        self.regle(c, raide())?;
        self.liste(c, JOUEURS, guid, css! { "flex-direction" => "column", "flex-wrap" => "nowrap", "flex-shrink" => 0 })?;
        Ok(())
    }

    // ---------- la ligne d'un joueur du classement
    /// la boîte construite seulement dans la ligne du joueur, avec son percentile
    fn pz_debut_ligne(&mut self, plus: &[(&str, i64, Option<&str>)]) -> Result<(i64, i64)> {
        const BLANC: Option<&str> = Some("Color|FFFFFFFF");
        let mut params = vec![("ligne", T_LIGNE, None), ("person", TYPE_PERSONNE, None), ("playerstatslist", T_LISTE, None), (TOTAL, 0, Some("Int|0|"))];
        params.push(("uipickerclub1", 0, BLANC));
        params.extend(plus);
        let e = self.racine(&nom("ligne"), &params, css! { "flex-shrink" => 0 })?;
        let cases = self.egaux(e, "ligne.Player.UniqueId", "person.UniqueId")?;
        for r in cases {
            self.regle(r, css! { "flex-shrink" => 0 })?;
        }
        let c = self.regler(cases[0], &[PLACE], vec![calcul::place(JOUEURS, "ligne", PLACE)])?;
        let c = self.regler(c, &[POUR_CENT], vec![calcul::percentile(PLACE, TOTAL, POUR_CENT, false)])?;
        let c = self.si(c, PLACE, &[(OP_SUP, 0)])?;
        Ok((e, self.si(c, TOTAL, &[(OP_SUP, 1)])?))
    }

    fn pz_ronde(&mut self, parent: i64, d: f64) -> Result<i64> {
        let css = css! {
            "position" => "absolute", "left" => -d / 2.0, "top" => -d / 2.0, "width" => d, "height" => d, "align-items" => "center", "justify-content" => "center",
        };
        self.boite(parent, "", css)
    }

    /// diamètre = bas .. haut pour un percentile de 0 à 100
    fn pz_taille(&mut self, r: i64, bas: f64, haut: f64, plus: f64) -> Result<()> {
        let mut args = args_de(self.t(), r, "BindFunction")?;
        for (a, v) in args.iter_mut().filter(|a| a.0 == T_SINGLE).zip([bas + plus, bas + plus + (haut - bas) / 100.0]) {
            a.1 = (v as f32).to_le_bytes().to_vec();
        }
        args.iter_mut().filter(|a| a.0 == T_CHEMIN).for_each(|a| a.1 = chemin_arg(POUR_CENT));
        poser_args(self.t(), r, "BindFunction", &args);
        Ok(())
    }

    /// le disque de la Comparaison à la couleur du club j, au diamètre du percentile
    fn pz_disque(&mut self, parent: i64, (s, clips): &(Rc<Ouvert>, [i64; 2]), j: usize) -> Result<()> {
        let b = self.pz_ronde(parent, D_C)?;
        let n = self.p.greffer(s, clips[j], b, vec![])?;
        self.pz_taille(n, CREUX_C, D_C, 0.0)
    }

    /// le texte de FM pour la stat classée (« 83 % », « 1,08 »)
    fn pz_valeur(&mut self, parent: i64, classes: &[&str], taille: Option<f64>) -> Result<()> {
        let x = self.f_texte(parent, "", None, 10.0)?;
        if let Some(b) = self.t().sd_mut(x).and_then(|d| d.get_mut("TextBinding")) {
            lier(b, "ligne.statvalue");
        }
        poser_classes(self.t(), x, &[classes, &["content-no-wrap"]].concat());
        let css = css! { "flex-shrink" => 0 };
        self.regle(x, fus(css, taille.map(|v| ("font-size", Value::from(v))).into_iter().collect()))?;
        Ok(())
    }

    fn pz_ligne(&mut self, m: &Morceaux) -> Result<()> {
        let zero = Some("Int|0|");
        let (e, c) = self.pz_debut_ligne(&[
            ("type", 0, zero), ("stage", 0, Some("Int|-1|")), ("nextseason", 0, Some("Bool|0|")), (GENRE, 0, zero), (AUTRE, TYPE_PERSONNE, None), (ETAPE_AUTRE, 0, Some("Int|-128|")),
            (VAR_ARC, 0, Some("Int|1000|")), ("uipickerclub0", 0, Some("Color|FFFFFFFF")),
        ])?;
        if let Some((s, clip, bout)) = &m.part {
            moneyball::regles_pizza(&mut self.p.o.f)?;
            brancher_feuille(&mut self.p.o, e);
            // les jauges de la fiche, remises droites (chaque place les tourne) et au diamètre D
            let part = self.si(c, GENRE, &[(OP_EGAL, PART as i32)])?;
            let creux = D * moneyball::creux_pizza(0.0);
            for (modele, plus) in [(*clip, 0.0), (*bout, 2.0)] {
                // l'arc blanc du bord : rien à 0, sinon un trait seul autour du rond du milieu
                let ici = if plus > 0.0 { self.si(part, POUR_CENT, &[(OP_SUP, 0)])? } else { part };
                let b = self.pz_ronde(ici, D)?; // chacune la sienne : dans la même boîte, FM les empile
                let n = self.p.greffer(s, modele, b, vec![])?;
                self.pz_taille(n, creux, D, plus)?;
                if plus > 0.0 {
                    self.p.style(n, css! { "max-width" => D, "max-height" => D })?;
                }
                for (i, j) in self.t().enfants(n).into_iter().enumerate() {
                    let css = if plus > 0.0 {
                        css! { "position" => "absolute", "left" => 0, "top" => 0, "width" => pct(100.0), "height" => pct(100.0) }
                    } else {
                        let d = D * moneyball::creux_pizza(moneyball::BORNES[i]);
                        css! {
                            "position" => "absolute", "left" => pct(50.0), "top" => pct(50.0), "margin-left" => -d / 2.0, "margin-top" => -d / 2.0, "width" => d, "height" => d,
                        }
                    };
                    self.regle(j, css)?;
                }
            }
        }
        for (g, classes, taille) in [
            (GROS, &["heading-small-16px", "global-text-primary"][..], None),
            (TRES_GROS, &["heading-small-16px", "global-text-primary"][..], Some(19.0)),
            (MOYEN, &["body-md-strong"][..], None),
        ] {
            let v = self.si(c, GENRE, &[(OP_EGAL, g as i32)])?;
            self.pz_valeur(v, classes, taille)?;
        }
        for (g, taille, _) in [RANG, RANG_PIZZA, RANG_REDUIT] {
            let a = self.si(c, GENRE, &[(OP_EGAL, g as i32)])?;
            for (conditions, couleur) in calcul::bandes() {
                let v = self.si(a, POUR_CENT, &conditions)?;
                self.f_rang(v, true, Some(couleur), taille)?;
            }
        }
        if let Some(d) = &m.disques {
            let a = self.si(c, GENRE, &[(OP_EGAL, DISQUES as i32)])?;
            self.pz_disque(a, d, 0)?;
            let suite = self.f_renvoi(a, (PREMIER, POUR_CENT, 0))?;
            self.regle(suite, css! { "flex-shrink" => 0 })?;
            // la liste de l'autre joueur : lui n'est pas forcément dans celle-ci
            let suite = self.reglage(suite, vec![ent("stage", ATTENTE), ent(UN, 1)], vec![si_var(ETAPE_AUTRE, ETAPE_AUTRE, "stage", UN, OP_EGAL, UN)])?;
            self.regle(suite, css! { "flex-shrink" => 0 })?;
            self.pz_classement(suite, AUTRE, SECONDE.1)?;
            let a = self.si(c, GENRE, &[(OP_EGAL, DROITE as i32)])?;
            self.pz_disque(a, d, 1)?;
        }
        self.pz_sans_souris(e);
        Ok(())
    }

    fn pz_seconde(&mut self, m: &Morceaux) -> Result<()> {
        let (e, c) = self.pz_debut_ligne(&[(PREMIER, 0, Some("Int|0|"))])?;
        if let Some(d) = &m.disques {
            let [_, vrai] = self.p.c_compare(c, POUR_CENT, OP_INF_EGAL, PREMIER)?;
            self.pz_disque(vrai, d, 1)?;
        }
        self.pz_sans_souris(e);
        Ok(())
    }

    fn pz_sans_souris(&mut self, r: i64) {
        for x in self.t().parcours(Some(r)) {
            if self.t().sd(x).is_some_and(|d| d.get("pickingMode").is_some()) {
                sans_clic(self.t(), x);
            }
        }
    }

    // ---------- sur les pizzas
    /// dans le régleur `r` qui choisit déjà le poste : l'étape selon le poste (et la saison choisie)
    fn pz_etape(&mut self, r: i64, poste: &str, saisons: bool) -> Result<()> {
        let mut v: Vec<Value> = (0..POSTES).map(|p| ent(&format!("{V}n{p}"), p)).collect();
        v.push(ent(SAISON, 0));
        let mut f = Vec::new();
        v.push(ent(ETAPE, ATTENTE));
        v.extend((0..POSTES).map(|p| ent(&format!("{V}e{p}"), etape(p, 0))));
        v.extend((1..POSTES - 1).map(|p| ent(&format!("{V}d{p}"), ATTENTE)));
        if saisons {
            for p in 0..POSTES {
                v.extend((0..saison::NOMBRE).map(|n| ent(&format!("{V}c{p}x{n}"), etape(p, n))));
            }
        }
        for p in 1..POSTES {
            let sinon = if p == 1 { format!("{V}e0") } else { format!("{V}d{}", p - 1) };
            let vers = if p == POSTES - 1 { ETAPE.to_string() } else { format!("{V}d{p}") };
            f.push(si_var(&format!("{V}e{p}"), &sinon, &vers, poste, OP_EGAL, &format!("{V}n{p}")));
        }
        if saisons {
            v.push(ent(LISTE, 0));
            v.extend((0..saison::NOMBRE).map(|n| ent(&format!("{V}s{n}"), n)));
        }
        self.pz_ajouter(r, v, f)
    }

    /// Autour de la pizza : dit au mod quel joueur elle montre (stat ANNONCES, `stage` = son identifiant). Les classements ne sont demandés
    /// (`stage`) qu'après sa réponse, sinon le joueur y manquerait. Deux joueurs : une étape chacun, un joueur sans championnat ne bloque
    /// pas l'autre. `stats` : vue Stats, saison en cours seulement.
    fn pz_annoncer(&mut self, pv: i64, place: usize, joueurs: &[&str], stats: bool) -> Result<()> {
        let enfants = self.t().enfants(pv);
        for &k in &enfants {
            if prop(&self.p.o, k, css_id("position"))?.is_none() {
                return Err(absent("zone fixe de la pizza"));
            }
        }
        let mut c = pv;
        for (i, j) in joueurs.iter().enumerate() {
            let vars = vec![ent("type", ANNONCES[place + i]), ent("stage", 0), ent(UN, 1), ent(ZERO, 0), suivante()];
            c = self.reglage(c, vars, vec![si_var(&format!("{j}.UniqueId"), UN, "stage", UN, OP_EGAL, UN)])?;
            self.regle(c, partout())?;
            if i == 0 {
                nommer(self.t(), c, &nom("portee"));
            }
            let (moi, comp, liste) = (format!("{V}joueur"), format!("{V}comp"), format!("{V}stats"));
            for (de, vers, genre) in [
                (&moi, j.to_string(), TYPE_PERSONNE), (&comp, format!("{moi}.Division"), T_COMPETITION), (&liste, format!("{comp}.PlayerStats"), T_LISTE),
            ] {
                c = self.f_renvoi(c, (de, &vers, genre))?;
                self.regle(c, partout())?;
            }
            let vu = format!("{V}vu{i}");
            c = self.reglage(c, vec![ent(&vu, 0)], vec![calcul::nombre(&format!("{liste}.Players"), &vu, true)])?;
            self.regle(c, partout())?;
        }
        // nombre de lignes de l'annonce (Saisons.Presence) = le numéro du joueur : 0 ou plus de CLASSES = pas classé
        let mut vars = vec![ent(MANQUE, 0), ent(ZERO, 0), ent(UN, 1), ent(SEUIL, CLASSES), ent(ATTENDRE, ATTENTE)];
        let mut fns = Vec::new();
        let mut total = ZERO.to_string();
        for i in 0..joueurs.len() {
            let [a, b, tot] = ["ma", "mb", "mt"].map(|x| format!("{V}{x}{i}"));
            let vu = format!("{V}vu{i}");
            vars.extend([&a, &b, &tot].map(|x| ent(x, 0)));
            fns.push(si_var(UN, ZERO, &a, &vu, OP_INF_EGAL, ZERO));
            fns.push(si_var(UN, &a, &b, &vu, OP_SUP, SEUIL));
            fns.push(si_var(UN, &total, &tot, &b, OP_EGAL, UN));
            total = tot;
        }
        fns.push(si_var(&total, ZERO, MANQUE, SAISON, OP_EGAL, ZERO));
        let suite = format!("{V}s");
        for i in 0..joueurs.len() {
            let vers = if stats { suite.clone() } else if joueurs.len() > 1 { format!("{V}stage{i}") } else { "stage".into() };
            let (t, u, vu) = (format!("{V}t{i}"), format!("{V}u{i}"), format!("{V}vu{i}"));
            vars.extend([&vers, &t, &u].map(|x| ent(x, ATTENTE)));
            fns.push(calcul::etape_joueur(&vu, ETAPE, &t));
            fns.push(si_var(&t, ATTENDRE, &u, &vu, OP_SUP, ZERO));
            fns.push(si_var(ATTENDRE, &u, &vers, MANQUE, OP_EGAL, UN));
        }
        if stats {
            vars.push(ent("stage", ATTENTE));
            fns.push(si_var(&suite, ATTENDRE, "stage", SAISON, OP_EGAL, ZERO));
        }
        c = self.reglage(c, vars, fns)?;
        self.regle(c, partout())?;
        nommer(self.t(), c, &nom("dedans"));
        for k in enfants {
            self.t().deplacer(k, c, None)?;
        }
        if stats { Ok(()) } else { self.pz_note(c, pv, joueurs.len() > 1) }
    }

    /// « Pas un percentile », dans le coin bas à gauche, libre
    fn pz_note(&mut self, parent: i64, pv: i64, duel: bool) -> Result<()> {
        let seul = [self.p.tx("Pas un", "Not a"), self.p.tx("percentile", "percentile")];
        let titre = self.p.tx("Pas un percentile :", "Not a percentile:");
        let qui = if duel { self.p.tx("un joueur sans classement", "a player is not ranked") } else { self.p.tx("joueur sans classement", "player not ranked") };
        let zone = |x| px(&self.p.o, pv, x);
        let (large, haut) = (zone("width")?, zone("height")?.ok_or_else(|| absent("zone fixe de la pizza"))?);
        let (haut, taille, lignes) = match large.unwrap_or(0.0) as i32 {
            808 => (488.0, 15.0, vec![titre, qui, self.p.tx("dans son championnat", "in his league")]),
            608 => (452.0, 11.0, vec![titre, qui]),
            376 => (288.0, 11.0, seul.to_vec()),
            // infobulle, rapports, entraînement : la zone déborde du cadre à gauche -> une ligne au milieu, sous les chiffres
            _ => (haut - 12.0, 10.0, vec![seul.join(" ")]),
        };
        let mut css = css! { "position" => "absolute", "left" => 0, "top" => haut, "flex-direction" => "column" };
        if lignes.len() == 1 {
            css = fus(css, css! { "right" => 0, "align-items" => "center" });
        }
        let v = self.sa_vis(parent, (MANQUE, OP_EGAL, 1), css, &nom("note"))?;
        for x in lignes {
            self.p.texte_fixe(&x, v, &["body-sm", GRIS_CLASSE], css! { "font-size" => taille, "flex-shrink" => 0 })?;
        }
        self.pz_sans_souris(v);
        Ok(())
    }

    /// un classement de `stat` ; rien d'autre que la ligne du joueur ne dessine. `duel` : Comparaison, l'étape de son joueur
    fn pz_hote(&mut self, parent: i64, stat: &str, genre: i64, css: Css, joueur: &str, autre: &str, duel: bool) -> Result<i64> {
        let n = if [GROS, TRES_GROS, MOYEN].contains(&genre) { chez_fm(stat) } else { classement(stat).map(|n| SUPPORT + (n << 16)) };
        let n = n.ok_or_else(|| absent(format!("classement de {stat}")))?;
        let mut vars = vec![ent("type", n), ent(GENRE, genre), suivante()];
        let h = if duel {
            let droite = usize::from(joueur == DUEL[1]);
            let [stage, sien] = [droite, 1 - droite].map(|i| format!("{V}stage{i}"));
            vars.extend([ent("stage", ATTENTE), ent(ETAPE_AUTRE, ATTENTE), ent(UN, 1)]);
            self.reglage(parent, vars, vec![si_var(&stage, &stage, "stage", UN, OP_EGAL, UN), si_var(&sien, &sien, ETAPE_AUTRE, UN, OP_EGAL, UN)])?
        } else {
            let h = self.variables(parent, &[])?;
            mettre(self.t(), h, "ValueVariables", Value::List(vars));
            h
        };
        nommer(self.t(), h, &nom("hote"));
        self.regle(h, css)?;
        let c = self.f_renvoi(h, (AUTRE, autre, TYPE_PERSONNE))?;
        self.regle(c, css! { "flex-shrink" => 0 })?;
        self.pz_classement(c, joueur, LIGNE.1)?;
        Ok(h)
    }

    /// nos éléments prennent la place de `enfants`, gardés : montrés si la condition est vraie
    fn pz_envelopper(&mut self, enfants: &[i64], condition: (&str, i32, i64), css: Css) -> Result<()> {
        let quoi = || absent("élément à envelopper");
        let parent = enfants.first().and_then(|&r| self.t().parent_de(r)).ok_or_else(quoi)?;
        let i = index_de(self.t(), parent, enfants[0]);
        let v = self.sa_vis(parent, condition, css, &nom("enveloppe"))?;
        self.t().deplacer(v, parent, Some(i))?;
        for &r in enfants {
            self.t().deplacer(r, v, None)?;
        }
        Ok(())
    }

    fn pz_part(&mut self, x: &Part) -> Result<()> {
        const SANS_CLASSEMENT: (&str, i32, i64) = (MANQUE, OP_EGAL, 1);
        // toute la zone, part centrée : calée sur la part, l'enveloppe gardait son ancienne taille et la part tombait plus bas (vu en jeu)
        let zone = || fus(partout(), css! { "justify-content" => "center", "align-items" => "center" });
        self.pz_envelopper(&[x.clip], SANS_CLASSEMENT, zone())?;
        self.pz_envelopper(&[x.bout], SANS_CLASSEMENT, zone())?;
        let h = self.pz_hote(x.calque, &x.stat, PART, vec![], x.joueur, x.joueur, false)?;
        let css = css! { "position" => "absolute", "left" => pct(50.0), "top" => pct(50.0), "width" => 0, "height" => 0 };
        moneyball::regle_tournee(&mut self.p.o, h, &css, x.angle, x.d / D)
    }

    /// le P d'une ligne de la vue Stats, entre le libellé et les points
    fn pz_p_stats(&mut self, texte: i64, stat: &str, joueur: &str) -> Result<()> {
        let quoi = || absent("ligne de la vue Stats");
        let boite = self.t().parent_de(texte).ok_or_else(quoi)?;
        let ligne = self.t().parent_de(boite).ok_or_else(quoi)?;
        let t = self.t();
        let fleche = t.enfants(ligne).iter().any(|&k| t.classes(k).iter().any(|c| c == FLECHE));
        let h = self.pz_hote(ligne, stat, RANG.0, fiche::case_stats(CASE), joueur, joueur, false)?;
        fiche::caler(self, h)?;
        self.t().deplacer(h, ligne, Some(if fleche { 3 } else { 1 }))
    }

    /// les chiffres d'une pizza : ceux de la saison choisie et leur P
    fn pz_chiffres(&mut self, pv: i64, joueur: &str, saisons: bool) -> Result<()> {
        for (x, stat) in textes_de(self.t(), pv) {
            let quoi = || absent("chiffre d'une part");
            let boite = self.t().parent_de(x).ok_or_else(quoi)?;
            let a_droite = prop(&self.p.o, boite, css_id("align-items"))?.is_some_and(|v| v.as_str() == Some("flex-end"));
            let taille = px(&self.p.o, x, "font-size")?;
            let i = index_de(self.t(), boite, x);
            let ligne = self.boite(boite, &nom("ligne-enveloppe"), css! { "flex-direction" => "row", "flex-shrink" => 0 })?;
            self.t().deplacer(ligne, boite, Some(i))?;
            self.t().deplacer(x, ligne, None)?;
            if saisons && chez_fm(&stat).is_some() {
                self.pz_envelopper(&[x], (SAISON, OP_EGAL, 0), css! { "flex-shrink" => 0 })?;
                let v = self.sa_vis(ligne, (SAISON, OP_SUP, 0), css! { "flex-shrink" => 0 }, &nom("valeur"))?;
                self.pz_hote(v, &stat, if taille.is_some() { TRES_GROS } else { GROS }, css! { "flex-shrink" => 0 }, joueur, joueur, false)?;
            }
            let (genre, _, haut) = if taille.is_some_and(|v| v >= 18.0) { RANG_REDUIT } else { RANG_PIZZA };
            let (cote, marge) = if a_droite { ("right", "margin-right") } else { ("left", "margin-left") };
            let css = css! { "flex-direction" => "row", "height" => haut, "position" => "absolute", "bottom" => 1 };
            self.pz_hote(ligne, &stat, genre, fus(css, vec![(cote, pct(100.0)), (marge, Value::from(5))]), joueur, joueur, false)?;
        }
        Ok(())
    }

    /// une pizza de l'app et ses 11 postes, dans le régleur `r` qui choisit le poste
    fn pz_brancher(&mut self, r: i64, parts: &[&Part], place: usize, saisons: bool) -> Result<()> {
        let joueur = parts.first().ok_or_else(|| absent("parts de la pizza"))?.joueur;
        if parts.iter().any(|x| x.joueur != joueur) {
            return Err(absent("joueur de la pizza"));
        }
        self.pz_etape(r, POSTE_MB, saisons)?;
        let t = self.t();
        let dedans = t.parcours(Some(r));
        let arcs: Vec<i64> = dedans.iter().copied().filter(|&x| a_var(t, x, VAR_ARC)).collect();
        let stats = dedans.iter().copied().find(|&x| t.nom(x) == STATS);
        if let Some(z) = stats {
            for (x, stat) in textes_de(self.t(), z) {
                self.pz_p_stats(x, &stat, joueur)?;
            }
        }
        for &pv in &arcs {
            self.pz_chiffres(pv, joueur, saisons)?;
        }
        for x in parts {
            self.pz_part(x)?;
        }
        for pv in arcs {
            self.pz_annoncer(pv, place, &[joueur], false)?;
        }
        if let Some(p) = stats.and_then(|z| self.t().parent_de(z)) {
            self.pz_annoncer(p, place, &[joueur], true)?;
        }
        Ok(())
    }

    fn pz_reglages(&mut self, zone: Option<i64>) -> Vec<i64> {
        let t = self.t();
        t.parcours(zone).into_iter().filter(|&r| typ(t, r) == "BindingSetter" && a_var(t, r, POSTE_MB)).collect()
    }

    fn pz_fiche(&mut self, parts: &[Part]) -> Result<()> {
        let mb = page_moneyball(self.t());
        let mut n = 0;
        let t = self.t();
        let zone = premier(t, None, |r| t.nom(r) == if mb { moneyball::NOM } else { "UIPickerStats90Pizza" }).ok_or_else(|| absent("pizza de la fiche"))?;
        if !mb {
            // les P de la vue Stats : meilleur poste, saison en cours
            let haut = premier(t, None, |r| t.nom(r) == "UIPickerStats90" && typ(t, r) == "BindingSetter").ok_or_else(|| absent("vues de la fiche"))?;
            let vue = premier(t, Some(haut), |r| t.nom(r) == STATS).ok_or_else(|| absent("vue Stats"))?;
            let textes = textes_de(t, vue);
            // la petite pizza du poste, à droite : pas de choix de saison
            let petites: Vec<&Part> = parts.iter().filter(|x| !ascendants(t, x.calque).contains(&zone)).collect();
            let arcs: Vec<i64> = t.parcours(Some(haut)).into_iter().filter(|&x| a_var(t, x, VAR_ARC) && !ascendants(t, x).contains(&zone)).collect();
            n = petites.len();
            self.pz_etape(haut, POSTE_S90, false)?;
            for (x, stat) in textes {
                self.pz_p_stats(x, &stat, "person")?;
            }
            // elle seule : ses voisins n'ont pas de place fixe
            let cadre = self.t().parent_de(vue).ok_or_else(|| absent("cadre de la vue Stats"))?;
            let seule = self.boite(cadre, &nom("stats-enveloppe"), partout())?;
            self.t().deplacer(vue, seule, None)?;
            self.pz_annoncer(seule, 0, &["person"], true)?;
            for &pv in &arcs {
                self.pz_chiffres(pv, "person", false)?;
            }
            for x in petites {
                self.pz_part(x)?;
            }
            for pv in arcs {
                self.pz_annoncer(pv, 0, &["person"], false)?;
            }
        }
        let reglages = self.pz_reglages(Some(zone));
        if reglages.len() != 3 {
            return Err(absent("les 3 tailles de la pizza"));
        }
        for (i, r) in reglages.into_iter().enumerate() {
            let t = self.t();
            let siennes: Vec<&Part> = parts.iter().filter(|x| ascendants(t, x.calque).contains(&r)).collect();
            // mode Moneyball : pas par-dessus sa vue Stats
            let vues = premier(t, Some(r), |x| typ(t, x) == "BindableSwitchElement" && t.liaison(x, "Binding").as_deref() == Some("uipickermbvue"));
            let cadre = if mb { vues.and_then(|v| t.enfants(v).first().copied()).ok_or_else(|| absent("vues de la fiche"))? } else { r };
            n += siennes.len();
            self.pz_brancher(r, &siennes, 0, true)?;
            self.pz_saisons(cadre, 10, if i == 2 { 46 } else { 8 }, &["person"], false)?; // Petit : sous la rangée des postes
        }
        if n != parts.len() {
            return Err(absent(format!("place de {} parts de la fiche", parts.len() - n)));
        }
        Ok(())
    }

    /// les autres écrans du mode Moneyball : même pizza, le joueur vient d'une autre variable
    fn pz_autre(&mut self, parts: &[Part]) -> Result<()> {
        let mut n = 0;
        for r in self.pz_reglages(None) {
            let t = self.t();
            let siennes: Vec<&Part> = parts.iter().filter(|x| ascendants(t, x.calque).contains(&r)).collect();
            let place = match siennes.first().map(|x| x.joueur) {
                Some(j) if j == DUEL[1] => 1,
                Some("player" | "SelectedPerson") => 2,
                _ => 0,
            };
            self.pz_brancher(r, &siennes, place, false)?;
            n += siennes.len();
        }
        if n != parts.len() { Err(absent("pizza d'un écran du mode Moneyball")) } else { Ok(()) }
    }

    // ---------- Comparaison
    /// mode Moneyball : le régleur commun aux 3 tailles. Pizza fixe, sans choix de poste : comparés à tout le championnat (demande du joueur)
    fn pz_commun(&mut self, pages: &[i64]) -> Result<i64> {
        let t = self.t();
        let haut = pages.first().and_then(|&r| ascendants(t, r).into_iter().find(|&r| typ(t, r) == "BindingSetter"));
        let haut = haut.filter(|h| pages.iter().all(|&r| ascendants(t, r).contains(h))).ok_or_else(|| absent("régleur de la Comparaison"))?;
        self.pz_ajouter(haut, vec![ent(POSTE_C, 0)], vec![])?;
        Ok(haut)
    }

    /// nombre de parts
    fn pz_comparaison(&mut self) -> Result<usize> {
        let (quoi, mut n) = (|| absent("pizza de la Comparaison"), 0);
        let t = self.t();
        let pages: Vec<i64> = t.parcours(None).into_iter().filter(|&r| t.nom(r).starts_with("UIPickerComparaison-v")).collect();
        let mb: Vec<i64> = pages.iter().copied().filter(|&r| t.nom(r).ends_with("-moneyball")).collect();
        let normaux: Vec<i64> = pages.iter().copied().filter(|&r| typ(t, r) == "BindingSetter" && a_var(t, r, POSTE_MB)).collect();
        let moneyball = !mb.is_empty();
        if (if moneyball { &mb } else { &normaux }).len() != 3 {
            return Err(quoi());
        }
        let reglages = if moneyball { vec![self.pz_commun(&mb)?] } else { normaux };
        for r in reglages {
            self.pz_etape(r, if moneyball { POSTE_C } else { POSTE_MB }, true)?;
            let t = self.t();
            let a_theme = |x: i64| vars_de(t, x).iter().any(|v| txt(v, "m_name").starts_with("uipickercomparaisontheme"));
            for pv in t.parcours(Some(r)).into_iter().filter(|&x| a_theme(x)).collect::<Vec<_>>() {
                let enfants = self.t().enfants(pv);
                for (i, &k) in enfants.iter().enumerate() {
                    let t = self.t();
                    if !t.parcours(Some(k)).into_iter().any(|x| stat_de(t, x).is_some()) {
                        continue;
                    }
                    let mut cadre = k;
                    while let [seul] = t.enfants(cadre)[..] {
                        cadre = seul;
                    }
                    let (_, stat) = t.parcours(Some(cadre)).into_iter().find_map(|x| stat_de(t, x)).ok_or_else(quoi)?;
                    let texte = *enfants.get(i + 1).ok_or_else(quoi)?;
                    let valeurs = *t.enfants(texte).get(1).ok_or_else(quoi)?;
                    let trait_ = *t.enfants(valeurs).get(2).ok_or_else(quoi)?;
                    let disques = t.enfants(cadre);
                    let connu = classement(&stat).is_some();
                    if !connu && !SANS.contains(&stat.as_str()) {
                        return Err(absent(format!("classement de {stat}")));
                    }
                    let raide = || css! { "flex-shrink" => 0 };
                    self.pz_envelopper(&disques, if connu { (MANQUE, OP_EGAL, 1) } else { (SAISON, OP_EGAL, 0) }, partout())?;
                    self.pz_envelopper(&[valeurs], (SAISON, OP_EGAL, 0), raide())?;
                    if !connu {
                        continue;
                    }
                    let milieu = || css! { "position" => "absolute", "left" => pct(50.0), "top" => pct(50.0), "width" => 0, "height" => 0 };
                    self.pz_hote(cadre, &stat, DROITE, milieu(), DUEL[1], DUEL[0], true)?;
                    self.pz_hote(cadre, &stat, DISQUES, milieu(), DUEL[0], DUEL[1], true)?;
                    n += 1;
                    if chez_fm(&stat).is_none() {
                        continue; // ancienne saison : la part, sans les valeurs
                    }
                    let css = css! { "flex-direction" => "row", "align-items" => "center", "flex-shrink" => 0 };
                    let v = self.sa_vis(texte, (SAISON, OP_SUP, 0), css, &nom("valeur"))?;
                    self.pz_hote(v, &stat, MOYEN, raide(), DUEL[0], DUEL[1], true)?;
                    self.t().cloner(trait_, v, None)?;
                    self.pz_hote(v, &stat, MOYEN, raide(), DUEL[1], DUEL[0], true)?;
                }
                self.pz_annoncer(pv, 0, &DUEL, false)?;
            }
            let t = self.t();
            if moneyball {
                let est = |x: i64| t.nom(x).strip_prefix("UIPickerComparaisonPizza").is_some_and(|c| c.len() == 1 && c.as_bytes()[0].is_ascii_digit());
                let cadres: Vec<i64> = t.parcours(Some(r)).into_iter().filter(|&x| est(x)).filter_map(|x| t.parent_de(x)).collect();
                for x in cadres {
                    self.pz_saisons(x, 0, 0, &DUEL, true)?;
                }
                continue;
            }
            let vue = premier(t, Some(r), |x| typ(t, x) == "BindableSwitchElement" && t.liaison(x, "Binding").as_deref() == Some(VUE));
            let parent = vue.and_then(|v| t.parent_de(v)).ok_or_else(quoi)?;
            let v = self.sa_vis(parent, (VUE, OP_INF_EGAL, 0), partout(), &nom("place"))?; // pas sur le polygone
            self.pz_saisons(v, 14, 50, &DUEL, false)?;
        }
        Ok(n)
    }

    // ---------- les choix
    /// la saison : règle aussi l'étape de chaque poste. Saisons gardées pour le championnat d'un des `joueurs`
    fn pz_saisons(&mut self, cadre: i64, gauche: i32, haut: i32, joueurs: &[&str], tous: bool) -> Result<()> {
        let chemins: Vec<Vec<(&str, &str, i64)>> = joueurs
            .iter()
            .map(|j| vec![("player", *j, TYPE_PERSONNE), ("comp", "player.Division", T_COMPETITION), saison::DE_LA_COMPETITION])
            .collect();
        let b = self.sa_bouton(cadre, css! { "left" => gauche, "top" => haut, "width" => 190 }, &nom("bouton"))?;
        for n in 0..saison::NOMBRE {
            let v = self.sa_vis(b, (SAISON, OP_EGAL, n), css! { "flex-shrink" => 0 }, "")?;
            self.sa_date(v, n, &chemins, vec![], true)?;
        }
        self.sa_fleche(b, "Ouvrir", &[("const.One", LISTE)])?;
        let place = css! { "left" => gauche, "top" => haut + saison::HAUTEUR + 4, "width" => 270 };
        let p = self.sa_liste(cadre, LISTE, place, &nom("liste"), "Fermer")?;
        for n in 0..saison::NOMBRE {
            let c = self.sa_choix(p, (SAISON, OP_EGAL, n), vec![])?;
            self.sa_date(c, n, &chemins, css! { "height" => saison::HAUTEUR, "padding-left" => 12, "justify-content" => "center" }, false)?;
            let mut paires = vec![(format!("{V}s{n}"), SAISON.to_string()), ("const.Zero".to_string(), LISTE.to_string())];
            paires.extend((0..POSTES).map(|q| (format!("{V}c{q}x{n}"), format!("{V}e{q}"))));
            let paires: Vec<(&str, &str)> = paires.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
            self.sa_clic(c, &format!("Saison{n}"), &paires)?;
        }
        let qui = if tous { self.p.tx("Comparés à tous les joueurs", "Compared with all players") } else { self.p.tx("Comparé aux joueurs du poste choisi,", "Compared with players in the chosen position,") };
        let aide = [qui, self.p.tx("dans leur championnat.", "in their league.")];
        self.sa_aide(p, &aide)
    }
}

// ------------------------------------------------------------------------------------------------- retrait
/// vrai si quelque chose a été enlevé
fn defaire(o: &mut Ouvert) -> Result<bool> {
    let t = &mut o.t;
    let nos: Vec<i64> = t.parcours(None).into_iter().filter(|&r| t.nom(r).starts_with(NOS)).collect();
    let tailles: Vec<Vec<usize>> = nos.iter().flat_map(|&r| t.classes(r)).filter_map(|c| lire_tailles(&c, MARQUE)).collect();
    let finis = |t: &Modele, fin: &str| -> Vec<i64> { nos.iter().copied().filter(|&r| t.nom(r).ends_with(fin)).collect() };
    for v in finis(t, "-enveloppe") {
        let Some(p) = t.parent_de(v) else { continue };
        let i = index_de(t, p, v);
        for (k, r) in t.enfants(v).into_iter().enumerate() {
            t.deplacer(r, p, Some(i + k))?;
        }
    }
    for v in finis(t, "-portee") {
        let Some(p) = t.parent_de(v) else { continue };
        let dedans = premier(t, Some(v), |r| t.nom(r).ends_with("-dedans")).ok_or_else(|| absent("contenu de la pizza"))?;
        for r in t.enfants(dedans) {
            t.deplacer(r, p, None)?; // il n'y avait rien d'autre
        }
    }
    for &v in &nos {
        if existe(t, v) {
            t.retirer(v);
        }
    }
    let mut change = !nos.is_empty();
    for r in t.parcours(None) {
        if !vars_de(t, r).iter().any(|x| txt(x, "m_name").starts_with(V)) {
            continue;
        }
        change = true;
        let Some(sd) = t.sd_mut(r) else { continue };
        if let Some(l) = sd.get_mut("ValueVariables").and_then(Value::as_list_mut) {
            l.retain(|x| !txt(x, "m_name").starts_with(V) && txt(x, "m_name") != "stage");
        }
        if let Some(l) = sd.get_mut("BindFunction").and_then(Value::as_list_mut) {
            l.retain(|f| !va(f, &["m_inputs", "m_variable", "m_argumentBytes"]).and_then(octets).is_some_and(|b| contient(&b, V)));
        }
    }
    for l in tailles {
        rendre_feuille(o, &l);
    }
    Ok(change)
}

// ------------------------------------------------------------------------------------------------- pose
fn dessiner(c: &Contexte, src: &Sources, o: Ouvert, faire: impl FnOnce(&mut Dessin) -> Result<()>) -> Result<Vec<Ecrit>> {
    let avant = tailles_feuille(&o, MARQUE);
    let mut d = Dessin::new(c, src, o);
    d.p.prefixe = NOS;
    faire(&mut d)?;
    let t = d.t();
    let r = premier(t, None, |r| t.nom(r).starts_with(NOS)).ok_or_else(|| absent("pizza au percentile"))?;
    ajouter_classes(t, r, &[&avant]);
    ecrire(d.p.o, None)
}

/// la fiche (avec ou sans le mod), la Comparaison et les écrans du mode Moneyball ; `base` None : tout est retiré
pub(super) fn installer(c: &Contexte, base: Option<&Sources>) -> Result<Partie> {
    let (mut msgs, mut ecrits) = (Vec::new(), Vec::new());
    let ouvrir = |m: &str| -> Result<Option<(Ouvert, bool)>> {
        let Some(mut o) = c.l.ouvrir(m, false)? else { return Ok(None) };
        let sale = defaire(&mut o)?;
        Ok(Some((o, sale)))
    };
    // relu : mêmes numéros d'éléments
    let encore = |m: &str| -> Result<Rc<Ouvert>> { Ok(Rc::new(ouvrir(m)?.ok_or_else(|| absent(m))?.0)) };
    let (la_fiche, sale) = ouvrir(FICHE)?.ok_or_else(|| absent(FICHE))?;
    let mb = page_moneyball(&la_fiche.t);
    let mut autres = vec![(COMPARAISON, ouvrir(COMPARAISON)?)];
    for m in AUTRES {
        autres.push((m, ouvrir(m)?));
    }
    let src = base.filter(|_| c.mod_stats);
    let parts = parts_de(&la_fiche)?;
    let mut m = Morceaux { part: None, disques: None };
    let mut compare = false;
    if src.is_some() {
        if let Some(x) = parts.first() {
            m.part = Some((encore(FICHE)?, x.clip, x.bout));
        }
        if let Some((o, _)) = &autres[0].1 {
            compare = a_prefixe(&o.t, "UIPickerComparaison-v");
            if compare {
                let clip = |j: &str| -> Result<i64> {
                    for r in o.t.parcours(None) {
                        if stat_de(&o.t, r).is_some_and(|x| x.0 == j) && px(o, r, "max-width")? == Some(D_C) {
                            return Ok(r);
                        }
                    }
                    Err(absent("disque de la Comparaison"))
                };
                m.disques = Some((encore(COMPARAISON)?, [clip(DUEL[0])?, clip(DUEL[1])?]));
            }
        }
    }
    match src.filter(|_| !parts.is_empty()) {
        Some(src) => {
            let n = parts.len();
            let (mut o, mut x) = (la_fiche, fiche::gabarits(c)?);
            fiche::defaire(&mut o.t);
            ecrits.append(&mut x.1);
            ecrits.extend(dessiner(c, src, o, |d| d.pz_fiche(&parts))?);
            msgs.push(format!("{FICHE} : pizza au percentile, {n} parts"));
        }
        None => {
            // pas de mod, ou pizza classique : le rang (P à côté des chiffres avec le mod)
            let (x, y) = match base {
                Some(src) => fiche::installer(c, src, la_fiche, sale)?,
                None => fiche::retirer(c, la_fiche, sale)?,
            };
            msgs.extend(x);
            ecrits.extend(y);
        }
    }
    for (nom_m, o) in autres {
        let Some((o, sale)) = o else { continue };
        let Some(src) = src.filter(|_| if nom_m == COMPARAISON { compare } else { mb }) else {
            if sale {
                ecrits.extend(ecrire(o, None)?);
                msgs.push(format!("{nom_m} : pizza au percentile retirée"));
            }
            continue;
        };
        let mut n = 0;
        if nom_m == COMPARAISON {
            ecrits.extend(dessiner(c, src, o, |d| {
                n = d.pz_comparaison()?;
                Ok(())
            })?);
        } else {
            let siennes = parts_de(&o)?;
            if siennes.is_empty() {
                if sale {
                    ecrits.extend(ecrire(o, None)?);
                }
                continue;
            }
            n = siennes.len();
            ecrits.extend(dessiner(c, src, o, |d| d.pz_autre(&siennes))?);
        }
        msgs.push(format!("{nom_m} : pizza au percentile, {n} parts"));
    }
    if let Some(src) = src.filter(|_| m.part.is_some() || m.disques.is_some()) {
        for (nom_m, seconde) in [(LIGNE.0, false), (SECONDE.0, true)] {
            let mut d = Dessin::new(c, src, c.original(nom_m, &a_nous)?);
            if seconde { d.pz_seconde(&m)? } else { d.pz_ligne(&m)? }
            ecrits.extend(ecrire(d.p.o, None)?);
        }
    } else {
        let (_, x, y) = c.remettre(&[LIGNE.0, SECONDE.0], &a_nous)?;
        msgs.extend(x);
        ecrits.extend(y);
    }
    Ok((msgs, ecrits))
}
