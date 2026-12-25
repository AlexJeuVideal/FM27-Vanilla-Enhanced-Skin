//! Effectif > Dynamique de groupe > État d'esprit, version moderne (essai Python v5). Gauche : joueurs préoccupés en photos
//! (clic = sa fiche à droite), puis la liste triable d'etat_esprit_fm24 dans une tuile, cases bord à bord. Droite : la fiche
//! de FM en tuiles et les cases Entraînement / Traitement / Club / Gestion (survol = la phrase de FM).
//! Modèles : SquadHappinessPlayerTableBlock, SquadHappinessSelectedPlayerBlock, PlayerPortraitRow (modèle de FM cité par
//! rien = la photo d'un préoccupé), et les 5 cases d'etat_esprit_fm24 (« classique » = ses cases à lui).

use super::*;
use crate::etat_esprit as ee;

const VERSION: i64 = 7;
/// px, bords des tuiles de gauche
const ECART: f64 = 4.0;
/// px d'une photo de préoccupé à la suivante (FM : 32, photos l'une sur l'autre)
const PAS_PHOTO: f64 = 46.0;
/// px, case colorée de la fiche
const CASE_HAUT: f64 = 40.0;
const CASE_LARGE: f64 = 110.0;

const FICHE: &str = "SquadHappinessSelectedPlayerBlock";
const PORTRAIT: &str = "PlayerPortraitRow";
const PORTRAIT_GUID: &str = "4c1e90fa9aa923b4eb2ceaee40303349";
const ATMOSPHERE: &str = "SquadAtmosphereTile_8x4";
const PREFIXE: &str = "UIPickerEtatEsprit";
const CHOIX: &str = "selected-player";
/// (n° du titre de FM, donnée, case)
const SUJETS: [(i32, &str, &str); 4] = [
    (1378, "HappinessTraining", "training"),
    (3153, "HappinessTreatment", "categorie"),
    (3193, "HappinessClub", "categorie"),
    (13319, "HappinessManagement", "categorie"),
];
const GRIS: [&str; 2] = ["body-sm", "global-text-secondary"];

fn etire() -> Css {
    css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-height" => 0, "min-width" => 0 }
}

impl P<'_> {
    fn e_nommer(&mut self, r: i64, nom: &str) {
        sd_set(&mut self.o.t, r, "name", Value::from(nom));
        sd_set(&mut self.o.t, r, "name_UxmlAttributeFlags", Value::Int(1));
    }

    fn e_racine(&self) -> Result<i64> {
        self.o.t.racine().and_then(|r| self.o.t.enfants(r).first().copied()).ok_or_else(|| absent("racine"))
    }

    /// photo d'un joueur préoccupé ; clic = il est choisi
    fn e_portrait(&mut self, nom: &str) -> Result<()> {
        let racine = self.o.t.racine().ok_or_else(|| absent(PORTRAIT))?;
        vider(&mut self.o.t, racine);
        let e = self.copier("PlayerPortraitCell", "paramètre person", racine, vec![], |t, r| typ(t, r) == "BindingExpect")?;
        self.e_nommer(e, nom);
        ajouter_classes(&mut self.o.t, e, &[&classe("carte")]);
        self.style(e, css! { "margin-right" => 6 })?;
        let css = css! { "background-color" => VOILE_SURVOL, "border-width" => 2, "border-color" => LISERE_SURVOL, "border-radius" => 20 };
        calque(&mut self.o, self.src, e, "", css, &[&classe("voile")])?;
        let ev = copie_ev(&self.p_fiche_joueur(), "person", CHOIX);
        bouton_plein(&mut self.o, self.src, e, &format!("{PREFIXE}Choisir"), ev)?;
        regles_effets(&mut self.o, e, "")
    }

    fn e_liste(&mut self, nom: &str) -> Result<()> {
        let &[table] = ee::tableaux_bloc(&self.o.t).as_slice() else { return Err(absent(format!("{} : tableau", ee::BLOC))) };
        if let Some(sd) = self.o.t.sd_mut(table) {
            crate::colonnes_reglables::deverrouiller(sd);
            // le premier joueur ouvert d'office : la fiche n'est jamais vide
            sd.set("DefaultSelectFirstElement", Value::Int(1));
            sd.set("DefaultSelectFirstElement_UxmlAttributeFlags", Value::Int(1));
        }
        let hote = self.o.t.parent_de(table).ok_or_else(|| absent("tableau"))?;
        let page = self.boite(hote, fus(etire(), css! { "flex-direction" => "column" }), &[])?;
        self.e_nommer(page, nom);

        // préoccupés : nombre + photos (morceau de FM, caché s'il n'y en a pas)
        let css = css! { "width" => pct(100.0), "flex-shrink" => 0 };
        let n = self.copier(ATMOSPHERE, "joueurs préoccupés", page, css, |t, r| typ(t, r) == "SIVisible")?;
        self.sans_traits(n);
        let contenu = self.o.t.enfants(n);
        let tu = self.tuile(n, css! { "margin-left" => ECART, "margin-right" => ECART })?;
        for k in contenu {
            self.o.t.deplacer(k, tu, None)?;
        }
        let icone = self.cherche(Some(tu), "joueurs préoccupés : icône", |t, r| typ(t, r) == "SIImage")?;
        let p = self.o.t.parent_de(icone).unwrap_or(tu);
        self.style(p, css! { "margin-left" => 10 })?; // l'écart venait du trait retiré
        let l = self.cherche(Some(tu), "joueurs préoccupés : liste", |t, r| typ(t, r) == "StreamedObjectList")?;
        if let Some(sd) = self.o.t.sd_mut(l) {
            poser(sd, &["RowTemplate", "m_AssetGUID"], Value::from(PORTRAIT_GUID));
            sd.set("FixedElementSize", Value::Float(PAS_PHOTO));
            sd.set("FixedElementSize_UxmlAttributeFlags", Value::Int(1));
        }

        // le tableau, tel quel, dans une tuile
        let css = fus(etire(), css! { "margin-left" => ECART, "margin-right" => ECART, "margin-bottom" => 0 });
        let tu = self.tuile(page, css)?;
        self.o.t.deplacer(table, tu, None)?;
        let racine = self.e_racine()?;
        regles_effets(&mut self.o, racine, "")
    }

    fn e_fiche(&mut self, nom: &str) -> Result<()> {
        let inattendue = |quoi: &str| absent(format!("{FICHE} : {quoi}"));
        let sw = self.cherche(None, "aiguillage de la fiche", |t, r| typ(t, r) == "BindableSwitchElement")?;
        let vue = *self.o.t.enfants(sw).first().ok_or_else(|| inattendue("aiguillage"))?;
        let trait_ = |t: &Modele, k: i64| t.template_alias(k).starts_with("layout-divider");
        let (traits, morceaux): (Vec<i64>, Vec<i64>) = self.o.t.enfants(vue).into_iter().partition(|k| trait_(&self.o.t, *k));
        let &[entete, infos, listes, parler] = morceaux.as_slice() else { return Err(inattendue("4 parties")) };
        let defile = self.cherche(Some(listes), "positifs / négatifs", |t, r| typ(t, r) == "SIScrollView")?;
        let parties = self.o.t.enfants(defile);
        if parties.len() != 4 {
            return Err(inattendue("positifs / négatifs"));
        }
        for k in traits {
            self.o.t.retirer(k);
        }
        let racine = self.e_racine()?;
        regles_effets(&mut self.o, racine, "")?;
        let mut r = sw; // toute la hauteur : c'est la zone du milieu qui défile
        while self.o.t.nom(r) != "custom-contents" {
            self.style(r, css! { "flex-grow" => 1, "flex-shrink" => 1, "min-height" => 0, "align-self" => "stretch" })?;
            r = self.o.t.parent_de(r).ok_or_else(|| inattendue("#custom-contents"))?;
        }
        self.style(vue, css! { "min-height" => 0, "flex-shrink" => 1 })?;

        // en-tête : « i » | photo + nom, clic = fiche du joueur
        let tu = self.tuile(vue, vec![])?;
        self.o.t.deplacer(tu, vue, Some(0))?;
        let css = css! { "align-self" => "stretch", "flex-direction" => "row", "align-items" => "center" };
        let rm = self.remap(tu, &[("binding", CHOIX, TYPE_PERSONNE)], css)?;
        self.p_info(rm)?;
        let css = css! { "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0 };
        let zone = self.boite(rm, css, &[&classe("carte")])?;
        self.o.t.deplacer(entete, zone, None)?;
        calque(&mut self.o, self.src, zone, "", css! { "background-color" => VOILE_SURVOL }, &[&classe("voile")])?;
        let ev = self.p_fiche_joueur();
        bouton_plein(&mut self.o, self.src, zone, &format!("{PREFIXE}Fiche"), ev)?;

        let z = self.defile(vue, Some(1))?;
        self.style(z, css! { "align-self" => "stretch" })?;
        self.o.t.deplacer(infos, z, None)?;
        self.habiller(infos, vec![])?;

        // ce qu'il pense de chaque sujet : les cases de la liste (survol = la phrase de FM)
        let v = self.si(z, "team.IsClub", false)?;
        self.style(v, css! { "align-self" => "stretch" })?;
        let tu = self.tuile(v, vec![])?;
        for (i, (titre, donnee, sorte)) in SUJETS.into_iter().enumerate() {
            let bas = if i + 1 < SUJETS.len() { 4 } else { 0 };
            let lg = self.rangee(tu, css! { "align-items" => "center", "justify-content" => "space-between", "margin-bottom" => bas })?;
            self.texte_id(FICHE, "Morale", titre, lg, &GRIS, vec![])?;
            let (_, modele, guid, _) = ee::CELLULES.iter().find(|c| c.0 == sorte).ok_or_else(|| absent(sorte))?;
            let (niveau, phrase) = (format!("{CHOIX}.{donnee}.Severity"), format!("{CHOIX}.{donnee}.Description"));
            let css = css! { "width" => CASE_LARGE, "height" => CASE_HAUT, "border-radius" => CARTE_ARRONDI, "overflow" => "hidden" };
            let c = self.cellule(lg, modele, guid, &[("level", &niveau, 0), ("player", CHOIX, TYPE_PERSONNE), ("texte", &phrase, 0)], css)?;
            for k in self.o.t.enfants(c) {
                // plus haute que la fiche : centrée
                let css = css! {
                    "height" => ee::CASE_HAUTEUR, "flex-shrink" => 0, "align-self" => "stretch",
                    "margin-top" => (CASE_HAUT - ee::CASE_HAUTEUR) / 2.0,
                };
                self.style(k, css)?;
            }
        }
        for paire in parties.chunks(2) {
            let tu = self.tuile(z, vec![])?;
            for k in paire {
                self.o.t.deplacer(*k, tu, None)?;
            }
        }
        self.o.t.retirer(listes);
        self.style(parler, css! { "flex-grow" => 0, "flex-shrink" => 0, "align-self" => "stretch" })?;
        self.e_nommer(vue, nom);
        Ok(())
    }
}

fn marque(t: &Modele) -> bool {
    a_prefixe(t, PREFIXE)
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let nom = |q: &str| c.version(&format!("{PREFIXE}{q}"), VERSION);
    let noms = [(PORTRAIT, nom("Portrait")), (ee::BLOC, nom("Ecran")), (FICHE, nom("Fiche"))];
    let (ok, mut msgs, mut ecrits) = ee::cases(c.l.ateliers, c.l.originaux, true)?;
    if !ok {
        return Err(Error(msgs.join(" ; ")));
    }
    let mut pose = true;
    for (m, n) in &noms {
        pose &= a_nom(&c.actuel(m)?.t, n);
    }
    if pose {
        msgs.push("écran État d'esprit moderne : déjà posé".into());
        return Ok((true, msgs, ecrits));
    }
    let src = c.sources()?;
    for (m, n) in &noms {
        let mut p = P { remap_de: Some(super::prets::RAPPORT), ..P::new(c.original(m, &marque)?, &src, c, PREFIXE) };
        match *m {
            PORTRAIT => p.e_portrait(n)?,
            FICHE => p.e_fiche(n)?,
            _ => p.e_liste(n)?,
        }
        ecrits.extend(ecrire(p.o, Some(&src))?);
    }
    msgs.push("écran État d'esprit moderne : posé".into());
    Ok((true, msgs, ecrits))
}

/// classique : la liste et les cases d'etat_esprit_fm24 ; sinon tout est de FM
pub fn retirer(c: &Contexte, classique: bool) -> Result<Pose> {
    let (_, mut msgs, mut ecrits) = c.remettre(&[FICHE, PORTRAIT], &marque)?;
    if marque(&c.actuel(ee::BLOC)?.t) {
        let mut o = c.original(ee::BLOC, &marque)?;
        for r in if classique { ee::tableaux_bloc(&o.t) } else { vec![] } {
            if let Some(sd) = o.t.sd_mut(r) {
                crate::colonnes_reglables::deverrouiller(sd);
            }
        }
        ecrits.extend(ecrire(o, None)?);
        msgs.push("liste d'État d'esprit remise".into());
    }
    let fondues = |t: &Modele| a_nom(t, &ee::nom_case(true));
    if fondues(&c.actuel(ee::CELLULES[0].1)?.t) {
        if classique {
            let (ok, m, e) = ee::cases(c.l.ateliers, c.l.originaux, false)?;
            if !ok {
                return Err(Error(m.join(" ; ")));
            }
            msgs.extend(m);
            ecrits.extend(e);
        } else {
            let (_, m, e) = c.remettre(&ee::CELLULES.map(|x| x.1), &fondues)?;
            msgs.extend(m);
            ecrits.extend(e);
        }
    }
    Ok((true, msgs, ecrits))
}
