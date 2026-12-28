//! Fiche joueur : le polygone d'attributs dessiné comme celui de la Comparaison (`o_toile`), à la couleur de l'en-tête
//! de la fiche (joueur en prêt compris ; blanc sans club). FM ne sait pas brancher la couleur de son graphique : le sien ne garde que ses noms et ses chiffres,
//! le nôtre est posé par-dessus, au même centre et au même rayon.
//! Posé après tout ce qui écrit le modèle ; se défait sur place. Mode Moneyball : graphique masqué, rien de posé.

use super::comparaison::{centre, carre, Outils, AXES, BLANC_FM, FN_SI_EXISTE, V_BLANC, V_CLUB};
use super::*;
use crate::ecrans::{ajouter_classes, absent, css, garder_classes, regle_de, selecteur, Contexte, Ecran, Pose, P};
use crate::hierarchie::plein;

const VERSION_PC: i64 = 5;
const PREFIXE_PC: &str = "UIPickerPolygoneClub";
const CLASSE: &str = "uipicker-polygone-club";
/// + n° de la règle d'avant, quand la hauteur est fixée
const REGLE_AVANT: &str = "uipicker-polygone-club-r";
const JOUEUR: &str = "player";
const V_REPLI: &str = "uipickerclubrepli";
/// nos images dans le bundle
const IMAGES: [i64; 2] = [crate::triangle::IMAGE_FICHE, crate::triangle::IMAGE_CONTOUR];
/// hauteur mini de FM pour ce graphique ; fixée quand il n'en a pas : son rayon en dépend
const HAUTEUR_FM: f64 = 360.0;
/// échelle posée par la feuille de FM sur ce graphique
const ECHELLE_FM: f64 = 0.85;
/// couleurs de FM effacées : son polygone et sa toile
const EFFACES: [&str; 7] = [
    "--series-1-fill-colour", "--series-1-stroke-colour", "--series-1-chartpoint-colour", "--chart-outline-colour",
    "--chart-inner-ring-colour", "--chart-axis-colour", "--chart-fill-colour",
];

fn graphiques(t: &Modele) -> Vec<i64> {
    t.parcours(None).into_iter().filter(|&r| typ(t, r).ends_with("FMSpiderChart")).collect()
}

fn defaire(o: &mut Ouvert) -> bool {
    let calques: Vec<i64> = o.t.parcours(None).into_iter().filter(|&r| o.t.nom(r).starts_with(PREFIXE_PC)).collect();
    for r in &calques {
        o.t.retirer(*r);
    }
    let mut change = !calques.is_empty();
    for r in graphiques(&o.t) {
        let classes = o.t.classes(r);
        if !classes.iter().any(|c| c.starts_with(CLASSE)) {
            continue;
        }
        change = true;
        let avant = classes.iter().find_map(|c| c.strip_prefix(REGLE_AVANT)?.parse::<i64>().ok());
        if let (Some(i), Some(e)) = (avant, o.t.elem_mut(r)) {
            e.set("m_RuleIndex", Value::Int(i));
        }
        garder_classes(&mut o.t, r, |c| !c.starts_with(CLASSE));
    }
    change
}

fn nombre(v: &Value) -> Option<f64> {
    v.get("value").unwrap_or(v).as_f64()
}

impl P<'_> {
    /// diamètre du graphique de FM à l'écran ; sa hauteur est fixée si elle ne l'est pas
    fn pc_diametre(&mut self, r: i64) -> Result<f64> {
        let part = self.o.t.sd(r).and_then(|d| d.get("SpiderChartRadiusPercentage")).and_then(Value::as_f64).ok_or_else(|| absent("rayon du polygone"))?;
        let regle = regle_de(&self.o, r)?;
        let id = propriete("height").map(|x| x.0);
        let haut = regle.iter().find(|p| Some(p.0) == id).and_then(|p| p.2.first()).and_then(|(_, v)| nombre(v));
        if haut.is_none() {
            let avant = self.o.t.elem(r).and_then(|e| e.get("m_RuleIndex")).and_then(Value::as_i64).unwrap_or(-1);
            self.style(r, css! { "height" => HAUTEUR_FM, "min-height" => HAUTEUR_FM, "max-height" => HAUTEUR_FM, "flex-grow" => 0, "flex-shrink" => 0 })?;
            ajouter_classes(&mut self.o.t, r, &[&format!("{REGLE_AVANT}{avant}")]);
        }
        Ok(2.0 * ECHELLE_FM * part / 100.0 * haut.unwrap_or(HAUTEUR_FM))
    }

    fn pc_poser(&mut self, k: &Outils, r: i64, nom: &str) -> Result<()> {
        let parent = self.o.t.parent_de(r).ok_or_else(|| absent("place du polygone"))?;
        let d = self.pc_diametre(r)?;
        ajouter_classes(&mut self.o.t, r, &[CLASSE]);
        let haut = copie(&mut self.o.t, &k.mb.regleur, parent, None, false, false)?;
        sd_set(&mut self.o.t, haut, "name", Value::from(nom));
        let fonction = self.o_fonction(haut)?;
        // `team` = l'équipe de l'en-tête (grille de PlayerReport : team -> localteam), sinon le club où il joue ; ReportTeam d'un prêté = son club de prêt
        let (entete, club) = ("team", format!("{JOUEUR}.Team.Club"));
        let regler = vec![
            fonction(FN_SI_EXISTE, &[&club, &format!("{club}.PrimaryColor"), V_BLANC, V_REPLI], &[]),
            fonction(FN_SI_EXISTE, &[entete, &format!("{entete}.TeamContainer.TitlebarBackgroundColour"), V_REPLI, V_CLUB], &[]),
        ];
        self.o_variables(haut, [V_BLANC, V_REPLI, V_CLUB].map(|v| var(v, BLANC_FM)).to_vec(), regler);
        self.style(haut, centre())?;
        let sw = self.o_aiguillage(haut, &format!("{JOUEUR}.IsGoalkeeper"))?;
        self.style(sw, carre(d))?;
        let mut ordres = AXES;
        ordres[1].swap(6, 7); // gardien : les noms de FM ont Jeu aérien à gauche, puis Distribution
        for axes in &ordres {
            let b = self.boite(sw, plein(), &[])?;
            self.o_toile(k, b, d, axes, &[(JOUEUR, V_CLUB)], Some(crate::triangle::IMAGE_CONTOUR))?;
        }
        sans_souris(&mut self.o.t, haut);
        Ok(())
    }
}

fn appliquer(c: &Contexte) -> Result<Pose> {
    let nom = format!("{PREFIXE_PC}-v{VERSION_PC}");
    let mut o = c.actuel(MODELE)?;
    if premier(&o.t, None, |t, r| t.nom(r) == NOM).is_some() {
        return retirer_pc(c, false);
    }
    let charts = graphiques(&o.t);
    if charts.is_empty() {
        return Err(absent("polygone de la fiche joueur"));
    }
    let calques = o.t.parcours(None).into_iter().filter(|&r| o.t.nom(r) == nom).count();
    if calques == charts.len() {
        return Ok((true, vec![format!("{MODELE} : polygone à la couleur du club déjà posé")], vec![]));
    }
    defaire(&mut o);
    let src = c.sources()?;
    let k = Outils::lire(c.l, false, crate::triangle::IMAGE_FICHE)?;
    let mut p = P::new(o, &src, c, PREFIXE_PC);
    let mut props = EFFACES.map(|n| (-1, n.to_string(), vec![(4, rgba([0.0; 3], 0.0))])).to_vec();
    // épaisseur et opacité aussi : couleur effacée, FM peignait quand même son polygone (2e couleur sous la nôtre)
    for n in ["--series-1-chartpoint-radius", "--series-line-width", "--series-fill-alpha"] {
        props.push((-1, n.into(), vec![(2, fl(0.0))]));
    }
    let i = p.o.f.ajouter_regle(&props)?;
    selecteur(&mut p.o, i, 100, &[&[(CLASSE, 3)]]); // 100 : devant les classes de FM et les couleurs du thème
    let racine = p.hi_racine()?;
    crate::ecrans::brancher_feuille(&mut p.o, racine);
    for r in charts {
        p.pc_poser(&k, r, &nom)?;
    }
    let textures = c.autres.first().and_then(Option::as_ref).ok_or_else(|| absent(crate::triangle::MODELE))?;
    let mut ecrits = vec![];
    for i in IMAGES {
        ecrits.push((p.o.i, i, crate::triangle::valeur(textures, i)?));
    }
    ecrits.extend(crate::ecrans::ecrire(p.o, None)?);
    Ok((true, vec![format!("{MODELE} : polygone à la couleur du club posé")], ecrits))
}

fn retirer_pc(c: &Contexte, _classique: bool) -> Result<Pose> {
    let Some(mut o) = c.l.ouvrir(MODELE, false)? else { return Ok((true, vec![], vec![])) };
    // l'image part même si le modèle a déjà été remis par une autre fonction
    let mut ecrits = IMAGES.map(|i| (o.i, i, Value::None)).to_vec();
    let mut msgs = vec![];
    if defaire(&mut o) {
        ecrits.extend(crate::ecrans::ecrire(o, None)?);
        msgs.push(format!("{MODELE} : polygone de FM remis"));
    }
    Ok((true, msgs, ecrits))
}

pub const ECRAN: Ecran =
    Ecran { nom: "polygone_club", parent: None, appliquer, retirer: retirer_pc, bundles: &[crate::triangle::MODELE], autres: None };
