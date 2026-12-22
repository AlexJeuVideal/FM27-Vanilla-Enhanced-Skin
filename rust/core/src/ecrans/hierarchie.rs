//! Effectif > Dynamique de groupe > Hiérarchie, version moderne : la pyramide de `hierarchie` réhabillée (cartes de verre,
//! survol, reclic = désélectionner) et le panneau de droite en tuiles (équipe / entraîneur / joueur), zone qui défile.
//! Modèles : ceux de la pyramide, SquadHierarchySelectionBlock, EditSessionClubRow (modèle de FM cité par rien : la
//! photo d'un joueur préoccupé, qui choisit ce joueur).

use super::*;
use crate::hierarchie::{self as hp, Habit, Options, Rgba, GROUPE, GROUPES, OP_SUP, RELATION, SEUIL_CONTRE, SEUIL_POUR};

pub const VERSION: i64 = 8;
/// largeur de l'étage (%) -> couleur : or, argent, bronze, bleu ; entraîneur
const BANDEAUX: [(f64, [f64; 3]); 5] = [
    (40.0, [0.95, 0.77, 0.25]),
    (60.0, [0.78, 0.81, 0.86]),
    (80.0, [0.88, 0.55, 0.26]),
    (100.0, [0.30, 0.56, 0.95]),
    (25.0, [0.70, 0.74, 0.82]),
];
/// opacités : fond, trait du bas, reflet
const BANDEAU: (f64, f64, f64) = (0.14, 0.80, 0.05);
const CHOISI_CADRE: [f64; 4] = [1.0, 0.82, 0.30, 1.0];
const CHOISI_FOND: [f64; 4] = [1.0, 0.82, 0.30, 0.14];
const POUR: [f64; 3] = [0.25, 0.82, 0.45];
const CONTRE: [f64; 3] = [0.95, 0.32, 0.32];
const TEINTE: f64 = 0.20;

pub const PHOTO: &str = "EditSessionClubRow";
const PHOTO_GUID: &str = "431c5ce4c963db647b2b3e7fc69d7113";
pub const MODELES: [&str; 4] = [hp::MODELE, hp::CARTE, PANNEAU, PHOTO];
pub(crate) const ECRANS: [(&str, &str, &str); 4] = [
    ("problemes", "SquadHappinessTile_4x4", "236ce198f4ade4a4ea0f33b6fa94937c"),
    ("cercles", "SquadSocialGroupsTile_4x4", "f0783a3c26287104a9d968eb2f2f43ae"),
    ("ensemble", "SquadAtmosphereTile_8x4", "7d9c93953e66d3d468a7acd301e08618"),
    ("contrat", "RecruitmentPlayerHeader", "c189a411fa71fde46b2950f12e96a2e8"),
];
const PREFIXE: &str = "UIPickerDynamique";
const NUL: &str = "const.NullRef";
const TYPE_CONTRAT: i64 = 1668247156;
/// ManagerialSupportFeedback / MatchCohesionFeedback / ClubAtmosphereFeedback
pub(crate) const TYPE_RETOUR: i64 = 1752330355;
const ATMOSPHERE: &str = "SquadAtmosphereTile_8x4";
const GRIS: [&str; 2] = ["body-sm", "global-text-secondary"];

// ------------------------------------------------------------------------------------------------- la carte
fn teinte(o: &mut Ouvert, src: &Sources, parent: i64, nom: &str, rvb: [f64; 3]) -> Result<()> {
    let css = css! { "background-color" => voile(rvb, TEINTE), "border-color" => voile(rvb, 0.95), "border-bottom-width" => 3 };
    calque(o, src, parent, nom, css, &[])?;
    Ok(())
}

/// vert / rouge : avis sur l'entraîneur choisi, ou même cercle que le joueur choisi (conditions de la pyramide)
fn couleurs(o: &mut Ouvert, src: &Sources, carte: i64, nom: &str) -> Result<()> {
    let choix = visible_direct(o, src, carte, SELECTION, false, &format!("{nom}-Choix"))?;
    etendu(o, choix)?;
    let joueur = format!("{SELECTION}.IsPlayer");
    let ce = visible_direct(o, src, choix, &joueur, true, &format!("{nom}-ChoixEntraineur"))?;
    etendu(o, ce)?;
    for (op, seuil, rvb, s) in [(OP_SUP, SEUIL_POUR, POUR, "Pour"), (OP_INF_EGAL, SEUIL_CONTRE, CONTRE, "Contre")] {
        let v = visible_entier(o, src, ce, RELATION, op, seuil, &format!("{nom}-{s}"))?;
        etendu(o, v)?;
        teinte(o, src, v, &format!("{nom}-{s}Fond"), rvb)?;
    }
    let cj = visible_direct(o, src, choix, &joueur, false, &format!("{nom}-ChoixJoueur"))?;
    etendu(o, cj)?;
    for k in GROUPES {
        let g = visible_entier(o, src, cj, &format!("{SELECTION}.{GROUPE}"), OP_EGAL, k, &format!("{nom}-Groupe{k}"))?;
        etendu(o, g)?;
        let h = visible_entier(o, src, g, &format!("binding.{GROUPE}"), OP_EGAL, k, &format!("{nom}-MemeGroupe{k}"))?;
        etendu(o, h)?;
        teinte(o, src, h, &format!("{nom}-Groupe{k}Fond"), POUR)?;
    }
    Ok(())
}

/// la carte de la pyramide, réhabillée : ses morceaux (photo, nom, brassard) sont repris tels quels
fn remplir_carte(
    o: &mut Ouvert, parent: i64, src: &Sources, nom: &str, tailles: (f64, f64, f64, f64), kw: &Options,
) -> Result<i64> {
    let (largeur, _, _, ecart) = tailles;
    let kw2 = Options { perso: kw.perso, info: kw.info, brassard: kw.brassard, selection: true, entraineur: kw.entraineur, ..Default::default() };
    let vieille = hp::remplir_carte(o, parent, src, nom, tailles, &kw2)?;
    let c = vide(o, src, parent, nom)?;
    fixer_classes(&mut o.t, c, &["align-items-center", &classe("carte"), FOND_TUILE]);
    let css = css! {
        "width" => largeur, "flex-direction" => "column", "flex-shrink" => 0, "padding" => ecart + 1.0,
        "border-radius" => CARTE_ARRONDI, "border-width" => 1, "border-color" => CARTE_LISERE,
    };
    o.f.styler(&mut o.t, c, &fus(css, marges(ecart)))?;
    if !kw.entraineur {
        couleurs(o, src, c, nom)?;
    }
    let choix = format!("{nom}-Choix");
    let morceaux: Vec<i64> = o.t.enfants(vieille).into_iter().filter(|k| !o.t.nom(*k).starts_with(&choix)).collect();
    let nom_bouton = morceaux.iter().copied().find(|k| o.t.nom(*k) == format!("{nom}-Nom")).ok_or_else(|| absent("nom de la carte"))?;
    let photo = morceaux[0];
    o.t.set_classes(photo, vec![classe("photo")]);
    o.t.deplacer(photo, c, None)?;
    // par-dessus la photo : survol, choisir, puis (carte choisie) cadre + désélectionner
    calque(o, src, c, &format!("{nom}-Survol"), css_survol(), &[&classe("voile")])?;
    let ev = o.t.sd(nom_bouton).and_then(|d| d.get("Events")).cloned().unwrap_or(Value::None);
    bouton_plein(o, src, c, &format!("{nom}-Choisir"), copie_ev(&ev, "binding", SELECTION))?;
    let v = visible_direct(o, src, c, SELECTION, false, &format!("{nom}-Choisie"))?;
    etendu(o, v)?;
    let v = visible_identique(o, src, v, "binding.UniqueId", &format!("{SELECTION}.UniqueId"), &format!("{nom}-EstChoisie"))?;
    etendu(o, v)?;
    let css = css! { "background-color" => CHOISI_FOND, "border-width" => 2, "border-color" => CHOISI_CADRE };
    calque(o, src, v, &format!("{nom}-Cadre"), css, &[])?;
    bouton_plein(o, src, v, &format!("{nom}-Deselectionner"), copie_ev(&ev, NUL, SELECTION))?;
    // nom (bouton -> fiche), personnalité, brassards : devant ; seul le nom prend la souris
    for &k in &morceaux[1..] {
        o.t.deplacer(k, c, None)?;
        if k != nom_bouton {
            for r in o.t.parcours(Some(k)) {
                sans_clic(&mut o.t, r);
            }
        }
    }
    o.t.retirer(vieille);
    Ok(c)
}

fn bandeau(o: &mut Ouvert, tier: i64, frame: i64, header: i64, largeur: f64, couleur: Rgba) -> Result<()> {
    hp::bandeau(o, tier, frame, header, largeur, couleur)?;
    let rvb = BANDEAUX.iter().find(|b| b.0 == largeur).ok_or_else(|| absent("couleur de l'étage"))?.1;
    let css = css! {
        "background-color" => voile(rvb, BANDEAU.0), "border-color" => voile(rvb, BANDEAU.1), "border-bottom-width" => 2,
        "border-radius" => CARTE_ARRONDI, "padding" => 3,
    };
    o.f.styler(&mut o.t, header, &css)?;
    let m = premier(&o.t, Some(header), |r| r != header && typ(&o.t, r) == "VisualElement").ok_or_else(|| absent("bandeau de la hiérarchie"))?;
    let reflet = o.t.cloner_simple(m, header, Some(0))?;
    fixer_classes(&mut o.t, reflet, &[]);
    sd_set(&mut o.t, reflet, "name", Value::from(format!("{}-Reflet", hp::PREFIXE)));
    sans_clic(&mut o.t, reflet);
    let css = css! {
        "position" => "absolute", "left" => 0, "right" => 0, "top" => 0, "height" => pct(50.0),
        "background-color" => [1.0, 1.0, 1.0, BANDEAU.2], "border-radius" => CARTE_ARRONDI,
    };
    o.f.styler(&mut o.t, reflet, &css)
}

// ------------------------------------------------------------------------------------------------- le panneau
impl P<'_> {
    fn h_titre(&mut self, parent: i64, modele: &str, debug: &str, css: Css) -> Result<i64> {
        self.texte_de(modele, debug, parent, &["body-sm-strong", "global-text-secondary"], fus(css! { "margin-bottom" => 6 }, css))
    }

    /// Cohésion, Ambiance, Soutien : visage + niveau coloré + flèche
    fn h_jauges(&mut self, parent: i64, choisir_entraineur: bool) -> Result<()> {
        let rg = self.rangee(parent, css! { "margin-bottom" => TUILE_ECART })?;
        for (k, (modele, debug, chemin, clic)) in [
            (ATMOSPHERE, "Team Cohesion", "Team.MatchCohesionFeedback", "cohesion"),
            (ATMOSPHERE, "Dressing Room", "Team.ClubAtmosphereFeedback", "vestiaire"),
            (PANNEAU, "Managerial Support", "Team.ManagerialSupportFeedback", "soutien"),
        ]
        .into_iter()
        .enumerate()
        {
            let css = css! {
                "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0,
                "margin-right" => if k < 2 { TUILE_ECART } else { 0.0 },
            };
            let rm = self.remap(rg, &[("data", chemin, TYPE_RETOUR)], css)?;
            let tu = self.tuile(rm, css! { "margin-bottom" => 0, "flex-grow" => 1, "padding" => 8 })?;
            self.style(tu, css! { "align-items" => "center" })?;
            self.h_titre(tu, modele, debug, centre())?;
            self.visage(tu, css! { "margin-bottom" => 4 })?;
            let bas = self.rangee(tu, css! { "align-self" => "center", "align-items" => "center", "max-width" => pct(100.0) })?;
            let css = css! { "flex-shrink" => 1, "white-space" => "normal", "text-align" => "middle-center" };
            self.texte_de(PANNEAU, "Great", bas, &["body-sm-strong", &classe("niveau")], css)?;
            self.fleches(bas, css! { "flex-shrink" => 0 })?;
            let ev = self.ecran("ensemble")?;
            if clic == "soutien" && choisir_entraineur {
                self.cliquable_entraineur(tu, clic, ev)?;
            } else {
                self.cliquable(tu, clic, ev)?;
            }
        }
        Ok(())
    }

    /// joueurs préoccupés : nombre + portraits
    fn h_soucis(&mut self, parent: i64) -> Result<()> {
        let n = self.copier(ATMOSPHERE, "joueurs préoccupés", parent, vec![], |t, r| typ(t, r) == "SIVisible")?;
        for k in self.o.t.parcours(Some(n)) {
            if self.o.t.template_alias(k).contains("layout-divider") {
                self.o.t.retirer(k);
            }
        }
        self.style(n, css! { "width" => pct(100.0), "flex-shrink" => 0 })?;
        let image = self.cherche(Some(n), "joueurs préoccupés", |t, r| typ(t, r) == "SIImage")?;
        let p = self.o.t.parent_de(image).unwrap_or(n);
        self.style(p, css! { "margin-left" => 10 })?; // l'écart venait du trait retiré
        let enfants = self.o.t.enfants(n);
        let tu = self.tuile(n, vec![])?;
        for k in enfants {
            self.o.t.deplacer(k, tu, None)?;
        }
        let liste = self.cherche(Some(tu), "portraits des joueurs préoccupés", |t, r| typ(t, r) == "StreamedObjectList")?;
        if let Some(sd) = self.o.t.sd_mut(liste) {
            poser(sd, &["RowTemplate", "m_AssetGUID"], Value::from(PHOTO_GUID));
        }
        let ev = self.ecran("problemes")?;
        self.cliquable_dessous(tu, "problemes", ev)
    }

    fn h_cercles(&mut self, parent: i64) -> Result<()> {
        let tu = self.tuile(parent, vec![])?;
        self.h_titre(tu, PANNEAU, "Social Group", vec![])?;
        for nom in ["CoreGroupVisible", "SecondaryGroupAVisible", "SecondaryGroupBVisible", "OthersGroupVisible"] {
            self.nomme("SquadSocialGroupTileContent", nom, tu, css! { "align-self" => "stretch", "margin-bottom" => 2 })?;
        }
        let ev = self.ecran("cercles")?;
        self.cliquable(tu, "cercles", ev)
    }

    /// barres « te soutiennent / sans avis / s'opposent » de FM, en tuile
    fn h_soutien(&mut self, parent: i64) -> Result<()> {
        let (s, r) = self.trouver(PANNEAU, "Support", |t, r| {
            typ(t, r) == "SIText" && t.sd(r).is_some_and(|d| txt(d, "DebugDisplay") == "Support")
        })?;
        let r = s.t.parent_de(r).ok_or_else(|| absent("Support"))?;
        let n = self.greffer(&s, r, parent, vec![])?;
        self.habiller(n, bords())?;
        self.barres(n)?;
        let ev = self.ecran("ensemble")?;
        self.cliquable_entraineur(n, "barres", ev)
    }

    /// ce que veulent dire les couleurs des cartes
    fn h_legende(&mut self, parent: i64, entrees: &[([f64; 3], String)]) -> Result<()> {
        let rg = self.rangee(parent, css! { "flex-wrap" => "wrap", "align-items" => "center", "margin-bottom" => TUILE_ECART })?;
        for (rvb, texte) in entrees {
            let css = css! {
                "width" => 14, "height" => 4, "border-radius" => 2, "background-color" => voile(*rvb, 0.95),
                "margin-right" => 5, "flex-shrink" => 0,
            };
            self.boite(rg, css, &[])?;
            self.texte_fixe(texte, rg, &GRIS, css! { "margin-right" => 12 })?;
        }
        Ok(())
    }

    /// parent affiché seulement si la donnée existe
    fn h_si(&mut self, parent: i64, chemin: &str, inverse: bool) -> Result<i64> {
        let v = self.si(parent, chemin, inverse)?;
        self.style(v, css! { "align-self" => "stretch", "flex-shrink" => 0 })?;
        Ok(v)
    }

    /// « libellé … » (texte de FM) ; rend la rangée, la valeur se pose à droite
    fn libelle(&mut self, parent: i64, modele: &str, debug: &str) -> Result<i64> {
        let rg = self.rangee(parent, css! { "justify-content" => "space-between", "align-items" => "center", "min-height" => 22 })?;
        self.texte_de(modele, debug, rg, &GRIS, css! { "flex-shrink" => 0, "margin-right" => 10 })?;
        Ok(rg)
    }

    /// « libellé … valeur », même texte et même hauteur partout
    pub(crate) fn ligne(&mut self, parent: i64, modele: &str, debug: &str, chemin: &str) -> Result<i64> {
        let rg = self.libelle(parent, modele, debug)?;
        self.texte_lie(chemin, rg, &["body-sm", "global-text-primary"], css_valeur())
    }

    fn h_bloc_joueur(&mut self, parent: i64) -> Result<()> {
        let tu = self.tuile(parent, vec![])?;
        self.h_titre(tu, "IndividualTrainingTile_2x4", "Player", vec![])?;
        self.ligne(tu, "PersonSearchTableTopSection", "Position", "Person.PositionCombinedString")?;
        self.ligne(tu, PANNEAU, "Agreed Playing Time", "person.ContextTeamContract.AgreedPlayingTime.DisplayValue")?;
        let rm = self.remap(tu, &[("contract", "person.ContextTeamContract", TYPE_CONTRAT)], css! { "align-self" => "stretch" })?;
        self.ligne(rm, "PlayingTimeBlock", "Actual Playing Time", "contract.ActualPlayingTime.DisplayValue")?;
        let v = self.h_si(tu, "person.IsVirtual", true)?;
        self.ligne(v, PANNEAU, "Personality", "person.Personality")?;
        let v = self.h_si(tu, "person.IsVirtual", true)?;
        self.ligne(v, "NonPlayerReportPersonalBlock", "Media Handling Style", "person.MediaHandling")?;
        Ok(())
    }

    fn h_bloc_contrat(&mut self, parent: i64) -> Result<()> {
        let tu = self.tuile(parent, vec![])?;
        self.h_titre(tu, "PlayerContractTile_4x2", "Contract", vec![])?;
        let v = self.h_si(tu, "person.FullContract.HasEndDate", false)?;
        self.ligne(v, "NonPlayerReportTile_8x4", "Contract Expires", "Person.FullContract.EndDateDescription")?;
        let v = self.h_si(tu, "Person.FullContract.HasWage", false)?;
        self.ligne(v, "NonPlayerReportTile_8x4", "Wage", "Person.FullContract.Wage.DisplayValue")?;
        self.ligne(tu, "AgentOffersPlayerOfferStats", "Transfer Value", "person.transfervaluerange.TransferValueRangeString")?;
        let rm = self.remap(tu, &[("contract", "person.FullContract", TYPE_CONTRAT)], css! { "align-self" => "stretch" })?;
        let v = self.h_si(rm, "contract.IsValid", false)?;
        self.ligne(v, "ContractTabView", "Contract Type", "contract.ContractStatusWithType.DisplayValue")?;
        let v = self.h_si(rm, "contract.HasStartDate", false)?;
        let rg = self.libelle(v, "PlayerContractTile_4x4", "Start Date")?;
        self.texte_octets("PlayerContractTile_4x4", "contract.StartDate", rg, &["body-sm", "global-text-primary"], css_valeur())?;
        let ev = self.ecran("contrat")?;
        self.cliquable(tu, "contrat", ev)
    }

    /// « i » de FM (aperçu du joueur) tout à gauche du nom
    fn h_info_joueur(&mut self, entete: i64) -> Result<()> {
        let nom = self.cherche(Some(entete), "nom du joueur choisi", |t, r| renvoie(t, r, None, Some("Person.Name")))?;
        let ligne = self.o.t.parent_de(nom).unwrap_or(entete);
        self.style(ligne, css! { "align-items" => "center" })?;
        let css = css! { "flex-shrink" => 0, "margin-right" => 4, "align-self" => "center" };
        let rm = self.remap_en(ligne, &[("binding", "person", TYPE_PERSONNE)], css, Some(0))?;
        let patron = self.cherche(Some(entete), "gabarit de l'en-tête", |t, r| !t.template_alias(r).is_empty())?;
        let i = self.o.t.cloner_simple(patron, rm, None)?;
        self.gabarit(i, INFO_JOUEUR.0, INFO_JOUEUR.1);
        Ok(())
    }

    fn h_vue_equipe(&mut self) -> Result<()> {
        let vue = self.du_nom(None, "SquadOverview")?;
        let &[_, pc] = self.o.t.enfants(vue).as_slice() else { return Err(absent("vue de l'équipe (forme inattendue)")) };
        self.style(vue, css! { "margin-bottom" => 0 })?;
        self.etirer(vue)?;
        let z = self.defile(vue, None)?;
        self.h_jauges(z, true)?;
        self.habiller(pc, css! { "flex-grow" => 0 })?;
        self.o.t.deplacer(pc, z, None)?;
        self.h_soucis(z)?;
        self.h_soutien(z)?;
        self.h_cercles(z)?;
        let texte = self.tx("Clique une carte : ses infos ; reclique : retour à l'équipe", "Click a card: their info; click again: back to the team");
        self.h_legende(vue, &[([0.75, 0.78, 0.85], texte)])
    }

    fn h_vue_entraineur(&mut self, rm: i64) -> Result<()> {
        let corps = *self.o.t.enfants(rm).first().ok_or_else(|| absent("vue de l'entraîneur"))?;
        self.etirer(rm)?;
        self.etirer(corps)?;
        self.sans_traits(corps);
        let &[entete, retour, pc, barres, parler] = self.o.t.enfants(corps).as_slice() else {
            return Err(absent("vue de l'entraîneur (forme inattendue)"));
        };
        self.habiller(entete, vec![])?;
        let z = self.defile(corps, Some(1))?;
        let l = [(POUR, self.tx("te soutient", "supports you")), (CONTRE, self.tx("s'oppose à toi", "opposes you"))];
        self.h_legende(z, &l)?;
        let jauge = self.cherche(Some(retour), "jauge du soutien", |t, r| typ(t, r) == "SIRadialGauge")?;
        let cadre = self.o.t.parent_de(jauge).unwrap_or(retour);
        self.o.t.retirer(jauge);
        self.style(cadre, css! { "flex-grow" => 0, "flex-shrink" => 0 })?;
        self.visage(cadre, vec![])?;
        self.h_jauges(z, false)?;
        for r in [retour, pc, barres] {
            self.o.t.deplacer(r, z, None)?;
            self.habiller(r, bords())?;
        }
        self.barres(barres)?;
        let ev = self.ecran("ensemble")?;
        self.cliquable(retour, "soutien", ev.clone())?;
        self.cliquable(barres, "barres", ev)?;
        self.h_soucis(z)?;
        // principes de l'entraîneur (icônes de FM), s'il en a choisi
        let v = self.si_entier(z, "Team.Manager.HumanManagerPrinciplesBitset", OP_SUP, 0)?;
        self.style(v, css! { "width" => pct(100.0), "flex-shrink" => 0 })?;
        let tu = self.tuile(v, vec![])?;
        self.h_titre(tu, "FMCDynamicsIntroductionBlock_8x8", "Principles", vec![])?;
        let css = css! { "height" => 64, "align-self" => "stretch" };
        let lst = self.copier("DynamicsManagerPrinciplesTile_2x2", "principes", tu, css, |t, r| typ(t, r) == "StreamedObjectList")?;
        if let Some(b) = self.o.t.sd_mut(lst).and_then(|d| d.get_mut("Binding")) {
            lier(b, "Team.Manager.HumanManagerPrinciples"); // FM : 2 puis 1 ; ici les trois à la suite
        }
        self.style(parler, css! { "flex-grow" => 0, "flex-shrink" => 0 })
    }

    fn h_vue_joueur(&mut self, vue: i64) -> Result<()> {
        self.etirer(vue)?;
        self.sans_traits(vue);
        let &[entete, influence, accords, groupe, parler] = self.o.t.enfants(vue).as_slice() else {
            return Err(absent("vue du joueur (forme inattendue)"));
        };
        self.habiller(entete, vec![])?;
        self.h_info_joueur(entete)?;
        let z = self.defile(vue, Some(1))?;
        let l = [(POUR, self.tx("même cercle que lui", "same group as them")), ([1.0, 0.82, 0.30], self.tx("choisi", "selected"))];
        self.h_legende(z, &l)?;

        let rg = self.rangee(z, css! { "margin-bottom" => TUILE_ECART })?;
        let css = css! {
            "flex-grow" => 1, "flex-shrink" => 1, "flex-basis" => 0, "min-width" => 0, "padding" => 8, "margin-bottom" => 0,
            "align-items" => "center", "margin-right" => 0,
        };
        let col = self.tuile(rg, css)?;
        self.h_titre(col, "LoanReportBlock_ReportHappiness", "Morale", centre())?;
        let css = css! { "margin-bottom" => 4, "justify-content" => "center" };
        let n = self.copier("PlayerReportTile_8x4", "moral", col, css, |t, r| renvoie(t, r, None, Some("Person.Morale")))?;
        for k in self.o.t.parcours(Some(n)) {
            // marge de FM à droite (8 px) : le visage était 4 px trop à gauche
            garder_classes(&mut self.o.t, k, |c| c != "margin-right-global-gap-regular");
        }
        self.texte_lie("Person.MoraleString", col, &["body-sm-strong", "global-text-primary"], centre())?;

        self.o.t.deplacer(influence, z, None)?;
        self.habiller(influence, vec![])?;

        // relation avec toi (lue sur « person », comme les cartes de la pyramide)
        let tu = self.tuile(z, vec![])?;
        self.h_titre(tu, "NonPlayerReportPersonalBlock", "Relationship", vec![])?;
        self.texte_octets(
            "NonPlayerReportTile_8x4", "Person.RelationshipWithHuman.RelationshipString", tu, &["body-md-strong"],
            css! { "white-space" => "normal", "margin-bottom" => 4 },
        )?;
        self.texte_lie("person.RelationshipWithHuman.OpinionOfHuman", tu, &GRIS, css! { "white-space" => "normal" })?;

        self.o.t.retirer(accords);
        self.h_bloc_joueur(z)?;
        self.h_bloc_contrat(z)?;

        // cercle, satisfaction, leadership, travail d'équipe (FM) + ce qu'est son cercle
        self.o.t.deplacer(groupe, z, None)?;
        self.habiller(groupe, vec![])?;
        self.texte_lie("person.SocialGroupDetails.Description", groupe, &GRIS, css! { "white-space" => "normal", "margin-top" => 8 })?;
        let ev = self.ecran("cercles")?;
        self.cliquable(groupe, "cercle_joueur", ev)?;
        self.style(parler, css! { "flex-grow" => 0, "flex-shrink" => 0 })
    }

    fn h_panneau(&mut self, nom: &str) -> Result<()> {
        let racine = self.du_nom(None, "Block")?;
        sd_set(&mut self.o.t, racine, "name", Value::from(nom));
        regles_effets(&mut self.o, racine, "")?;
        regle_niveau(&mut self.o)?;
        for n in ["binding-expect", "custom-contents", "HasSelectionSwitchElement"] {
            let r = self.du_nom(None, n)?;
            self.etirer(r)?;
        }
        let rm = self.cherche(None, "personne choisie", |t, r| renvoie(t, r, Some("person"), Some(SELECTION)))?;
        self.etirer(rm)?;
        let k = *self.o.t.enfants(rm).first().ok_or_else(|| absent("personne choisie"))?;
        self.etirer(k)?;
        let (entraineur, joueur) = (self.du_nom(None, "ManagerRemapper")?, self.du_nom(None, "PlayerElement")?);
        self.h_vue_joueur(joueur)?;
        self.h_vue_entraineur(entraineur)?;
        self.h_vue_equipe()
    }

    /// ligne de la liste des préoccupés : la photo de FM + un bouton qui choisit le joueur, comme les cartes
    fn h_photo(&mut self, nom: &str) -> Result<()> {
        let racine = self.o.t.racine().ok_or_else(|| absent(PHOTO))?;
        vider(&mut self.o.t, racine);
        let e = self.copier("PlayerPortraitCell", "BindingExpect", racine, vec![], |t, r| typ(t, r) == "BindingExpect")?;
        sd_set(&mut self.o.t, e, "name", Value::from(nom));
        sd_set(&mut self.o.t, e, "name_UxmlAttributeFlags", Value::Int(1));
        ajouter_classes(&mut self.o.t, e, &[&(classe("carte") + "-photo")]);
        let css = css! { "background-color" => VOILE_SURVOL, "border-width" => 2, "border-color" => CHOISI_CADRE, "border-radius" => 20 };
        calque(&mut self.o, self.src, e, "", css, &[&(classe("voile") + "-photo")])?;
        let ev = copie_ev(&self.ecran("ensemble")?, "person", SELECTION);
        let b = bouton_plein(&mut self.o, self.src, e, &format!("{PREFIXE}-Choisir"), ev)?;
        for k in std::iter::once(b).chain(self.o.t.enfants(b)) {
            let c = self.o.t.classes(k).into_iter().map(|c| c + "-photo").collect();
            self.o.t.set_classes(k, c);
        }
        regles_effets(&mut self.o, e, "-photo")
    }
}

fn centre() -> Css {
    css! { "text-align" => "middle-center", "white-space" => "normal", "max-width" => pct(100.0) }
}

fn css_valeur() -> Css {
    css! { "flex-shrink" => 1, "white-space" => "normal", "text-align" => "middle-right" }
}

fn bords() -> Css {
    css! { "border-top-width" => 1, "border-bottom-width" => 1, "border-left-width" => 1, "border-right-width" => 1 }
}

// ------------------------------------------------------------------------------------------------- commandes
fn marque(t: &Modele) -> bool {
    t.parcours(None).into_iter().map(|r| t.nom(r)).any(|n| {
        n.starts_with(hp::PREFIXE) || n.starts_with("UIPickerCarte") || n.starts_with(PREFIXE)
    })
}

fn moderne(t: &Modele) -> bool {
    t.parcours(None).into_iter().map(|r| t.nom(r)).any(|n| n.contains("-moderne-") || n.starts_with(PREFIXE))
}

fn noms(c: &Contexte) -> [String; 4] {
    [
        c.version(&format!("{}-moderne", hp::PREFIXE), VERSION),
        c.version("UIPickerCarte-moderne", VERSION),
        c.version(PREFIXE, VERSION),
        c.version(&format!("{PREFIXE}Photo"), VERSION),
    ]
}

pub fn appliquer(c: &Contexte) -> Result<Pose> {
    let noms = noms(c);
    let mut fait = true;
    for (m, n) in MODELES.iter().zip(&noms) {
        fait &= a_nom(&c.actuel(m)?.t, n);
    }
    if fait {
        return Ok((true, vec!["hiérarchie moderne : déjà posée".into()], vec![]));
    }
    let src = c.sources()?;
    let (mut bloc, mut carte) = (c.original(hp::MODELE, &marque)?, c.original(hp::CARTE, &marque)?);
    let (panneau, photo) = (c.original(PANNEAU, &marque)?, c.original(PHOTO, &marque)?);
    let h = Habit { racine: noms[0].clone(), carte: noms[1].clone(), remplir: Some(remplir_carte), bandeau };
    let mut msgs = hp::construire_carte(&mut carte, &src, &h)?;
    msgs.extend(hp::construire_bloc(&mut bloc, c.l, &src, &h)?);
    if msgs.iter().any(|m| m.contains("introuvable")) {
        return Ok((false, msgs, vec![]));
    }
    for o in [&mut carte, &mut bloc] {
        let r = o.t.racine().and_then(|r| o.t.enfants(r).first().copied()).ok_or_else(|| absent("racine"))?;
        regles_effets(o, r, "")?;
    }
    let mut p = P { cadre_fm: false, ecrans: &ECRANS, ..P::new(panneau, &src, c, PREFIXE) };
    p.h_panneau(&noms[2])?;
    let mut f = P { ecrans: &ECRANS, ..P::new(photo, &src, c, PREFIXE) };
    f.h_photo(&noms[3])?;
    let mut ecrits = Vec::new();
    for o in [carte, bloc, p.o, f.o] {
        ecrits.extend(ecrire(o, Some(&src))?);
    }
    Ok((true, vec!["hiérarchie moderne : cartes, bandeaux et panneau de droite posés".into()], ecrits))
}

/// classique : la pyramide du skin est reposée, le panneau et la photo reviennent à ceux de FM ; sinon tout est de FM
pub fn retirer(c: &Contexte, classique: bool) -> Result<Pose> {
    let (ok, mut msgs, mut ecrits) = c.remettre(&[PANNEAU, PHOTO], &moderne)?;
    if moderne(&c.actuel(hp::MODELE)?.t) || moderne(&c.actuel(hp::CARTE)?.t) {
        let (o, m, e) = if classique { hp::appliquer(c.l)? } else { c.remettre(&[hp::MODELE, hp::CARTE], &marque)? };
        if !o {
            return Ok((false, m, vec![]));
        }
        msgs.extend(m);
        ecrits.extend(e);
    }
    Ok((ok, msgs, ecrits))
}
