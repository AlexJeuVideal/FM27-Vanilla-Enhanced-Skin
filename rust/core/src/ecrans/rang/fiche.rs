//! La fiche : le rang du joueur dans son championnat, à côté de chaque stat (vue Stats) et de chaque chiffre des pizzas.
//! - Sa place vient de `comp.PlayerStats` (variables `type` = n° de stat, `stage` = -1, sinon la liste est vide).
//! - ETIQUETTE est incluse à chaque stat : la liste, une RANGEE par joueur ; seule la sienne construit quelque chose.
//! - « 100+ » (gris) : liste pleine, joueur absent, sa valeur pas à 0. Écrit SOUS la liste, dans une fenêtre d'une étiquette de
//!   haut : sa ligne, quand elle existe, le pousse dehors.
//!
//! shortcut: joueur sans match de championnat mais avec des stats ailleurs = « 100+ » aussi, à trier si FM donne ses matchs du championnat.

use super::*;
use crate::hierarchie::index_de;
use crate::moneyball::comparaison::DECIMAUX;

const VERSION: i64 = 12;
const MODELE: &str = "PlayerAttributesLargeBlock";
const ETIQUETTE: (&str, &str) = ("ColourComponent", "ddab69742d2095f4794d2e701b24944c");
/// cité nulle part dans FM
const RANGEE: (&str, &str) = ("TransferActivityDetailsOptionsDropdownRow", "73af5e03418942546b3ea30382335691");
pub(super) const STATS: &str = "UIPickerStatsPlus";
const ZONES: [&str; 3] = [STATS, "UIPickerStats90Pizza", "UIPickerPizzaPoste"];
/// largeur d'un rang (« 100/100 ») dans la vue Stats
const CASE: f64 = 38.0;
const PREF: &str = "UIPickerRangFiche";
const LIGNE: &str = "UIPickerRangFicheLigne";
pub(super) const PLACE: &str = "uipickerplace";
pub(super) const TOTAL: &str = "uipickerrangtotal";
pub(super) const POUR_CENT: &str = "uipickerpercentile";
const VALEUR: &str = "uipickervaleur";
pub(super) const JOUEURS: &str = "playerstatslist.Players";
pub(super) const T_COMPETITION: i64 = 1145176089;
pub(super) const T_LISTE: i64 = 1668313964;
pub(super) const T_LIGNE: i64 = 879638394;
const FN_TEXTE: &str = "aeb3536b8c3b6e64b8690d740a14587c";
const A_TEXTE: &[u8] = b"SI.VisualScripting.StringVisualArg";
const A_ARGS: &[u8] = b"SI.VisualScripting.StructListVisualArg`1[SI.Bindable.TranslationArg]";
pub(super) const FLECHE: &str = "game-concepts-sort-arrow-down_small";

/// (donnée de FM, n° de stat du classement). Absentes : moins c'est mieux ou simple volume, le sens du classement n'est pas connu.
const CLASSEMENTS: &[(&str, i64)] = &[
    ("GoalsPer90", 72), ("AssistsPer90", 73), ("ExpectedGoalsPer90", 74), ("ExpectedAssistsPer90", 75), ("ShotsPer90", 76),
    ("ShotsOnTargetPer90", 77), ("NonPenaltyExpectedGoalsPer90", 110), ("ShotsOnTargetPercentage", 16), ("GoalsPerShotPercentage", 55),
    ("ExpectedGoalsPerShot", 78), ("ExpectedGoalsOverperformance", 107), ("DribblesMadePer90", 15), ("PassAttemptsPer90", 80),
    ("PassCompletedPer90", 124), ("PassCompletionPercentage", 13), ("KeyPassesPer90", 81), ("OpenPlayKeyPassesPer90", 133),
    ("ProgressivePassesPer90", 134), ("ChancesCreatedPer90", 113), ("CrossAttemptsPer90", 83), ("CrossesCompletedPer90", 123),
    ("CrossCompletionPercentage", 22), ("OpenPlayCrossesCompletedPer90", 137), ("TacklesCompletedPer90", 14),
    ("TackleCompletionPercentage", 91), ("KeyTacklesPer90", 125), ("InterceptionsPer90", 92), ("ClearancesPer90", 96), ("BlocksPer90", 94),
    ("ShotsBlockedDefendingPer90", 121), ("HeadersCompletedPer90", 95), ("HeaderAttemptsPer90", 97), ("HeaderCompletionPercentage", 30),
    ("KeyHeadersPer90", 112), ("PossessionWonPer90", 93), ("DistanceRanPer90", 18), ("SprintsPer90", 132), ("TotalSavesPer90", 100),
    ("TotalSavePercentage", 71), ("ExpectedGoalsPreventedPer90", 118), ("ExpectedGoalsPrevented", 106), ("CleanSheetsPer90", 119),
    ("CleanSheets", 20),
];

/// n° de la stat dans les classements de FM
pub(super) fn numero(stat: &str) -> Option<i64> {
    CLASSEMENTS.iter().find(|x| x.0 == stat).map(|x| x.1)
}

/// (joueur, stat) lus par une liaison : « person.GoalsPer90.PropertyValue »
pub(super) fn lue(b: &[u8]) -> Option<(&'static str, String)> {
    const FIN: &[u8] = b".PropertyValue";
    const SUJETS: [&str; 6] = ["footednessperson", "selectedleftplayer", "selectedrightplayer", "SelectedPerson", "person", "player"];
    (0..b.len().saturating_sub(FIN.len() - 1)).filter(|&i| b[i..].starts_with(FIN)).find_map(|i| {
        let debut = (0..i).rev().take_while(|&k| b[k].is_ascii_alphanumeric() || b[k] == b'_').last()?;
        let avant = b[..debut].strip_suffix(b".")?;
        let sujet = SUJETS.into_iter().find(|s| avant.ends_with(s.as_bytes()))?;
        Some((sujet, String::from_utf8_lossy(&b[debut..i]).into_owned()))
    })
}

/// la stat du joueur écrite par ce texte
pub(super) fn donnee(t: &Modele, r: i64) -> Option<String> {
    if typ(t, r) != "SIText" {
        return None;
    }
    let b = t.sd(r)?.get("TextBinding")?;
    if b.get("m_kind").and_then(Value::as_i64).unwrap_or(0) == 0 {
        return None;
    }
    let direct = va(b, &["m_direct", "Path", "m_path"]).and_then(Value::as_str).unwrap_or("");
    lue(direct.as_bytes()).or_else(|| lue(&args_liaison(b))).map(|x| x.1)
}

/// la case d'un rang dans la vue Stats, de largeur fixe : à la mesure du texte, FM passait les plus courts (« P9 ») à la ligne, donc cachés.
/// Plus de place : elle rétrécit la première et le texte entier passe à la ligne, jamais coupé
pub(super) fn case_stats(large: f64) -> Css {
    css! {
        "flex-direction" => "row", "height" => HAUT, "width" => large, "flex-wrap" => "wrap", "overflow" => "hidden", "flex-shrink" => 10000,
        "min-width" => 0, "margin-left" => 4, "justify-content" => "flex-end",
    }
}

/// le petit rien devant le texte d'une `case_stats` : lui seul reste sur la 1re ligne quand la place manque
pub(super) fn caler(d: &mut Dessin, h: i64) -> Result<()> {
    let b = d.boite(h, "", css! { "width" => 1, "height" => HAUT, "flex-shrink" => 0 })?;
    d.t().deplacer(b, h, Some(0))
}

fn hote() -> String {
    format!("{PREF}-v{VERSION}")
}

fn contenu() -> String {
    format!("{PREF}Contenu-v{VERSION}")
}

fn a_nous(t: &Modele) -> bool {
    a_prefixe(t, PREF)
}

/// (texte de la valeur, donnée de FM, n° de stat, dans la vue Stats) de nos vues
fn valeurs(t: &Modele) -> Vec<(i64, &'static str, i64, bool)> {
    let mut l = Vec::new();
    for z in t.parcours(None).into_iter().filter(|&r| ZONES.contains(&t.nom(r).as_str())) {
        for r in t.parcours(Some(z)).into_iter().filter(|&r| typ(t, r) == "SIText") {
            let Some(b) = t.sd(r).and_then(|d| d.get("TextBinding")) else { continue };
            if b.get("m_kind").and_then(Value::as_i64).unwrap_or(0) == 0 {
                continue;
            }
            let direct = va(b, &["m_direct", "Path", "m_path"]).and_then(Value::as_str).unwrap_or("").to_string();
            let args = args_liaison(b);
            let lit = |s: &str| {
                let chemin = format!("person.{s}.PropertyValue");
                direct.contains(&chemin) || contient(&args, &chemin)
            };
            if let Some((s, n)) = CLASSEMENTS.iter().find(|(s, _)| lit(s)) {
                l.push((r, *s, *n, t.nom(z) == STATS));
            }
        }
    }
    l
}

impl Dessin<'_> {
    /// petit texte recopié de celui du modèle de FM
    pub(super) fn f_texte(&mut self, parent: i64, texte: &str, couleur: Option<[f64; 3]>, taille: f64) -> Result<i64> {
        let x = self.copier(ETIQUETTE.0, "texte", parent, |t, r| typ(t, r) == "SIText")?;
        let mut classes = vec!["body-xs-regular", "content-no-wrap"];
        if couleur.is_none() {
            classes.push(GRIS_CLASSE);
        }
        poser_classes(self.t(), x, &classes);
        if let Some(sd) = self.t().sd_mut(x) {
            fixer_texte(sd, texte);
            poser(sd, &["TextBinding", "m_visualFunction"], vide_fonction());
        }
        let css = css! { "font-size" => taille, "flex-shrink" => 0 };
        self.regle(x, fus(css, couleur.map(|c| ("color", Value::from(voile(c, 1.0)))).into_iter().collect()))
    }

    /// « place/total », ou « P87 »
    pub(super) fn f_rang(&mut self, parent: i64, pour_cent: bool, couleur: Option<[f64; 3]>, taille: f64) -> Result<()> {
        let (texte, donnees): (&str, &[&str]) = if pour_cent { ("P[%number#1]", &[POUR_CENT]) } else { ("[%number#1]/[%number#2]", &[PLACE, TOTAL]) };
        let x = self.f_texte(parent, "", couleur, taille)?;
        self.f_nombres(x, texte, donnees);
        Ok(())
    }

    /// le texte `x` écrit « texte » avec ces entiers : [%number#1], [%number#2]
    pub(super) fn f_nombres(&mut self, x: i64, texte: &str, donnees: &[&str]) {
        let mut liste = vec![donnees.len() as u8];
        for (chemin, n) in donnees.iter().zip(["1", "2"]) {
            liste.extend([chemin_arg(chemin), chemin_arg(n), vec![1, 0, 0]].concat());
        }
        let f = fonction(FN_TEXTE, &[arg(A_TEXTE, &chemin_arg(texte)), arg(A_ARGS, &liste)]);
        if let Some(b) = self.t().sd_mut(x).and_then(|d| d.get_mut("TextBinding")) {
            b.set("m_kind", Value::Int(2));
            b.set("m_visualFunction", f);
        }
        sd_set(self.t(), x, "TextBinding_UxmlAttributeFlags", Value::Int(1));
    }

    pub(super) fn f_renvoi(&mut self, parent: i64, (de, vers, genre): (&str, &str, i64)) -> Result<i64> {
        let r = self.p.remap(parent, &[(de, vers, genre)], vec![])?;
        sans_clic(self.t(), r);
        Ok(r)
    }

    fn f_etiquette(&mut self) -> Result<()> {
        let css = css! { "height" => HAUT, "overflow" => "hidden", "flex-shrink" => 0 };
        let mut r = self.racine(&contenu(), &[("person", TYPE_PERSONNE, None)], css)?;
        for m in [("player", "person", TYPE_PERSONNE), ("comp", "player.Division", T_COMPETITION), ("playerstatslist", "comp.PlayerStats", T_LISTE)] {
            r = self.f_renvoi(r, m)?;
        }
        let r = self.regler(r, &[TOTAL], vec![calcul::nombre(JOUEURS, TOTAL, true)])?;
        self.liste(r, JOUEURS, RANGEE.1, css! { "flex-direction" => "column", "flex-wrap" => "nowrap", "flex-shrink" => 0 })?;
        let r = self.si(r, TOTAL, &[(OP_EGAL, calcul::PLAFOND)])?;
        let vis = crate::pastilles::visible_model_fn(self.p.c.l, DECIMAUX.0, DECIMAUX.1)?.ok_or_else(|| absent("condition décimale de FM"))?;
        let b = vis.0.sd(vis.1).and_then(|d| d.get("Binding")).cloned().unwrap_or(Value::None);
        let b = make_comparison_binding(&b, OP_DIFFERENT, &[VALEUR, "const.Zero"], None)?;
        let r = crate::etat_esprit::nouveau_visible(self.t(), &vis, r, None, "", b)?;
        regle_vide(self.t(), r);
        sans_clic(self.t(), r);
        self.f_texte(r, &format!("{}+", calcul::PLAFOND), None, 10.0)?;
        Ok(())
    }

    fn f_rangee(&mut self) -> Result<()> {
        let lu = [("ligne", T_LIGNE, None), ("person", TYPE_PERSONNE, None), (TOTAL, 0, Some("Int|0|")), ("playerstatslist", T_LISTE, None)];
        let e = self.racine(&contenu(), &lu, css! { "flex-shrink" => 0 })?;
        let [lui, autre] = self.egaux(e, "ligne.Player.UniqueId", "person.UniqueId")?;
        self.regle(autre, css! { "flex-shrink" => 0, "height" => 0 })?;
        // 3 étiquettes de vide dessous : « 100+ » sort de la fenêtre même si FM tasse la liste (essai v7 : écrit par-dessus)
        self.regle(lui, css! { "flex-shrink" => 0, "height" => 4.0 * HAUT, "padding-bottom" => 3.0 * HAUT })?;
        let r = self.regler(lui, &[PLACE], vec![calcul::place(JOUEURS, "ligne", PLACE)])?;
        let r = self.regler(r, &[POUR_CENT], vec![calcul::percentile(PLACE, TOTAL, POUR_CENT, false)])?;
        let r = self.si(r, PLACE, &[(OP_SUP, 0)])?;
        let r = self.si(r, TOTAL, &[(OP_SUP, 1)])?;
        let exact = self.si(r, TOTAL, &[(OP_DIFFERENT, calcul::PLAFOND)])?;
        let plein = self.si(r, TOTAL, &[(OP_EGAL, calcul::PLAFOND)])?;
        for (i, (conditions, couleur)) in calcul::bandes().into_iter().enumerate() {
            for (ou, pour_cent) in [Some((exact, self.p.c.mod_stats)), (i >= calcul::premiere_sure()).then_some((plein, false))].into_iter().flatten() {
                let v = self.si(ou, POUR_CENT, &conditions)?;
                self.f_rang(v, pour_cent, Some(couleur), 10.0)?;
            }
        }
        let v = self.si(plein, POUR_CENT, &[(OP_INF_EGAL, SUR - 1)])?;
        self.f_rang(v, false, None, 10.0)
    }

    /// l'étiquette d'une stat ; `cale` : dans une `case_stats`
    fn f_hote(&mut self, parent: i64, index: Option<usize>, (donnee, n): (&str, i64), css: Css, cale: bool) -> Result<()> {
        let vars = [("type", format!("Int|{n}|")), ("stage", "Int|-1|".into()), ("nextseason", "Bool|0|".into())];
        let h = self.variables(parent, &vars)?;
        nommer(self.t(), h, &hote());
        if index.is_some() {
            self.t().deplacer(h, parent, index)?;
        }
        self.regle(h, fus(css! { "flex-direction" => "row", "height" => HAUT }, css))?;
        if cale {
            caler(self, h)?;
        }
        let taille = || css! { "flex-shrink" => 0, "height" => HAUT };
        let v = self.f_renvoi(h, (VALEUR, &format!("person.{donnee}.PropertyValue"), 0))?;
        self.regle(v, taille())?;
        let e = self.copier("PlayerNameCell", "modèle inclus", v, |t, r| t.template_alias(r) == "text-cell-medium")?;
        self.p.gabarit(e, ETIQUETTE.0, ETIQUETTE.1);
        self.regle(e, taille())?;
        Ok(())
    }

    fn f_poser(&mut self) -> Result<usize> {
        let l = valeurs(&self.p.o.t);
        let n = l.len();
        for (r, donnee, numero, dans_stats) in l {
            let quoi = || absent("place d'une stat de la fiche");
            let boite = self.t().parent_de(r).ok_or_else(quoi)?;
            if dans_stats {
                let ligne = self.t().parent_de(boite).ok_or_else(quoi)?;
                let t = self.t();
                let fleche = t.enfants(ligne).iter().any(|&k| t.classes(k).iter().any(|c| c == FLECHE));
                self.f_hote(ligne, Some(if fleche { 3 } else { 1 }), (donnee, numero), case_stats(CASE), true)?;
                continue;
            }
            // hors de la mise en page : rien ne bouge ; étiquette calée à droite, le rang va à gauche du chiffre
            let sens = crate::styles::propriete("align-items").map(|x| x.0);
            let a_droite = regle_de(&self.p.o, boite)?.iter().any(|x| Some(x.0) == sens && x.2.first().and_then(|v| v.1.as_str()) == Some("flex-end"));
            let place = index_de(self.t(), boite, r);
            let ligne = self.boite(boite, LIGNE, css! { "flex-direction" => "row", "flex-shrink" => 0 })?;
            self.t().deplacer(ligne, boite, Some(place))?;
            self.t().deplacer(r, ligne, None)?;
            let (cote, marge) = if a_droite { ("right", "margin-right") } else { ("left", "margin-left") };
            let css = vec![("position", Value::from("absolute")), (cote, pct(100.0)), ("bottom", Value::from(2)), (marge, Value::from(4))];
            self.f_hote(ligne, None, (donnee, numero), css, false)?;
        }
        Ok(n)
    }
}

pub(super) fn defaire(t: &mut Modele) -> bool {
    let nos: Vec<i64> = t.parcours(None).into_iter().filter(|&r| t.nom(r).starts_with(PREF)).collect();
    for &r in &nos {
        if t.nom(r) != LIGNE {
            continue;
        }
        if let (Some(p), Some(&x)) = (t.parent_de(r), t.enfants(r).first()) {
            let i = index_de(t, p, r);
            let _ = t.deplacer(x, p, Some(i));
        }
    }
    for &r in &nos {
        if existe(t, r) {
            t.retirer(r);
        }
    }
    let us = t.document_mut().get_mut("m_Usings").and_then(Value::as_list_mut);
    let avant = us.as_ref().map_or(0, |l| l.len());
    let apres = us.map_or(0, |l| {
        l.retain(|u| txt(u, "alias") != ETIQUETTE.0);
        l.len()
    });
    !nos.is_empty() || avant != apres
}

/// `o` : la fiche, `sale` : déjà modifiée, à écrire
pub(super) fn installer(c: &Contexte, src: &Sources, mut o: Ouvert, sale: bool) -> Result<Partie> {
    let voulus = valeurs(&o.t).len();
    if voulus == 0 || a_nom(&o.t, crate::moneyball::NOM) {
        return retirer(c, o, sale);
    }
    let mut msgs = vec![format!("{MODELE} : rang à côté de {voulus} stats")];
    let mut ecrits = Vec::new();
    for modele in [ETIQUETTE.0, RANGEE.0] {
        let mut d = Dessin::new(c, src, c.original(modele, &a_nous)?);
        if modele == RANGEE.0 { d.f_rangee()? } else { d.f_etiquette()? }
        ecrits.extend(ecrire(d.p.o, None)?);
    }
    let nom = hote();
    if !sale && o.t.parcours(None).into_iter().filter(|&r| o.t.nom(r) == nom).count() == voulus {
        msgs[0].push_str(" (déjà posé)");
        return Ok((msgs, ecrits));
    }
    defaire(&mut o.t);
    let mut d = Dessin::new(c, src, o);
    d.f_poser()?;
    ecrits.extend(ecrire(d.p.o, None)?);
    Ok((msgs, ecrits))
}

/// ETIQUETTE et RANGEE rendues à FM
pub(super) fn gabarits(c: &Contexte) -> Result<Partie> {
    c.remettre(&[ETIQUETTE.0, RANGEE.0], &a_nous).map(|x| (x.1, x.2))
}

pub(super) fn retirer(c: &Contexte, mut o: Ouvert, sale: bool) -> Result<Partie> {
    let (mut msgs, mut ecrits) = gabarits(c)?;
    if defaire(&mut o.t) || sale {
        ecrits.extend(ecrire(o, None)?);
        msgs.push(format!("{MODELE} : rangs retirés"));
    }
    Ok((msgs, ecrits))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stat_lue() {
        let lu = |s: &str| lue(s.as_bytes()).map(|(j, s)| format!("{j}/{s}"));
        assert_eq!(lu("\u{1}5person.GoalsPer90.PropertyValue").as_deref(), Some("person/GoalsPer90"));
        assert_eq!(lu("Aselectedrightplayer.xG_1.PropertyValue").as_deref(), Some("selectedrightplayer/xG_1"));
        assert_eq!(lu("team.GoalsPer90.PropertyValue"), None);
        assert_eq!(lu(".PropertyValue"), None);
    }
}
