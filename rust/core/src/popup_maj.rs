//! `popup_maj` (Rust seulement) : au menu principal de FM, fenêtre « une nouvelle version du skin est disponible »,
//! sans mod. Port de l'essai `essai_popup_maj.py` v6 (validé en jeu le 2026-12-24).
//!
//! FM ne sait pas comparer deux versions : c'est l'ADRESSE qui porte la version installée. `aa/catalog.bin` reçoit une
//! entrée en plus, une image rangée dans `<ADRESSE>/<système>/<version installée>.bundle`, mise en ligne seulement quand
//! une version plus récente est publiée (`notes_claude\popup_maj.py`). Pas de fichier (skin à jour, pas d'internet) =
//! pas d'image ; la fenêtre prend la taille de l'image (débordement caché) : taille 0, ni vue ni cliquable.
//!
//! - Menu (`MainMenu`) : seul écrivain de ce bundle, toujours refait depuis l'original.
//! - Catalogue : ajouts en FIN de fichier + adresse de la table des clés (octets 8 à 11) ; les emplacements de FM ne
//!   bougent pas (`catalogue_crc` les retrouve). FINAL, tout au bout, dit comment les enlever : aucun suivi à côté.

use crate::hierarchie::{pct, plein};
use crate::modele::{Modele, octets};
use crate::notes::Atelier;
use crate::pouces::liste_octets;
use crate::styles::Feuille;
use crate::typetree::{Error, Result};
use crate::value::Value;

pub const NOM: &str = "popup_maj";
pub const BUNDLE: &str = "ui-visualtreeassets_assets_introvisualtreeassetpreload.bundle";
const DEPOT: &str = "AlexJeuVideal/FM27-Vanilla-Enhanced-Skin";
/// Branche remplie par `.github/workflows/popup.yml` quand une release est publiée. « 1 » : +1 si l'image change de
/// forme (FM garde en cache le fichier d'une adresse déjà vue).
const DOSSIER: &str = "popup-maj/1";
/// md5(« uipicker-popup-maj ») : une référence d'image de FM doit avoir la forme d'un GUID
const CLE: &str = "0c3d8962253ca223c9da727d5993000e";
const CLASSE: &str = "uipicker-popup-maj-v7";
/// Adresse que Windows rend à l'app (`serveur/src/adresse_app.rs`)
pub const SCHEMA: &str = "fm27skin";

/// Image distante, et place des deux numéros dedans : les mêmes que `notes_claude\popup_maj.py`.
const LARGEUR: f64 = 1200.0;
const HAUTEUR: f64 = 560.0;
const NUM_L: f64 = 280.0;
const NUM_H: f64 = 30.0;
const COLONNE: f64 = 110.0;
/// rogné sur chaque bord : la petite image que FM met à la place d'une absente donne une fenêtre de taille 0
const MARGE: f64 = 16.0;
/// classe de FM : le voile sombre derrière ses fenêtres
const VOILE: &str = "shuffle-draft-background-overlay-65";
const VUE: &str = "uipickermajvue";
const ADR: &str = "uipickermajadresse";

const FENETRE: &str = "QuitWithoutSavingDialog";
const ACTIONS: &str = "notifications-modal-dialog-actions-default";
const PRINCIPAL: &str = "button-primary-label";
const DEMO: &str = "EndOfDemoDialog";
/// Option de menu QuitGameAndExitDemo (12). Au menu principal, le moteur ne demande confirmation que pour ExitGame (3) ;
/// la démo finit par la même fermeture normale, sans question. Ne pas mettre 6 dans QuitGameEvent : menu rechargé.
const QUITTER_DIRECT: [u8; 6] = [31, 233, 107, 64, 1, 12];
/// OpenURLEvent de FM
const OUVRIR: [u8; 5] = [61, 91, 66, 85, 1];
const COPIER: [u8; 5] = [217, 15, 225, 87, 1];

pub struct Textes {
    pub titre: String,
    pub phrase: String,
    pub installee: String,
    pub disponible: String,
    pub continuer: String,
    pub quitter: String,
}

impl Textes {
    pub fn nouveau(tx: &dyn Fn(&str, &str) -> String) -> Textes {
        Textes {
            titre: tx("Mise à jour du skin", "Skin update"),
            phrase: tx("Une nouvelle version du skin est disponible.", "A new version of the skin is available."),
            installee: tx("Installée", "Installed"),
            disponible: tx("Disponible", "Available"),
            continuer: tx("Continuer sans la mise à jour", "Continue without updating"),
            quitter: tx("Quitter et mettre à jour", "Quit and update"),
        }
    }
}

/// Fichier demandé par FM. `mac` : bundles de FM pour Mac (Linux passe par Proton : ceux de Windows).
pub fn adresse(version: &str, mac: bool) -> String {
    format!("https://raw.githubusercontent.com/{DEPOT}/{DOSSIER}/{}/{version}.bundle", if mac { "mac" } else { "win" })
}

/// Ce qu'ouvre « Quitter et mettre à jour » : l'app sous Windows, la page des versions ailleurs (pas d'adresse d'app
/// possible depuis Proton ; sur Mac il faudrait une vraie .app).
fn cible() -> String {
    if cfg!(windows) { format!("{SCHEMA}://maj") } else { format!("https://github.com/{DEPOT}/releases/latest") }
}

fn erreur<T>(m: impl Into<String>) -> Result<T> {
    Err(Error(m.into()))
}

// ------------------------------------------------------------------------------------------------- catalogue
const RIEN: u32 = 0xFFFF_FFFF;
/// puis, sur 4 octets chacun : adresse de la table des clés de FM, taille du catalogue de FM
const FINAL: &[u8; 16] = b"uipicker-maj-1\0\0";

struct Catalogue {
    b: Vec<u8>,
}

type Mots = [u32; 7];

impl Catalogue {
    fn ouvrir(b: Vec<u8>) -> Result<Catalogue> {
        let c = Catalogue { b };
        if c.u(0)? != 0x0DE3_8942 || c.u(4)? != 2 {
            return erreur("catalog.bin : format inconnu (mise à jour de FM ?), rien enregistré");
        }
        Ok(c)
    }

    fn u(&self, o: u32) -> Result<u32> {
        let o = o as usize;
        match o.checked_add(4).and_then(|f| self.b.get(o..f)) {
            Some(x) => Ok(u32::from_le_bytes([x[0], x[1], x[2], x[3]])),
            None => erreur("catalog.bin : adresse hors du fichier, rien enregistré"),
        }
    }

    /// taille écrite juste avant un bloc
    fn taille(&self, o: u32) -> Result<u32> {
        self.u(o.wrapping_sub(4))
    }

    fn mettre(&mut self, o: usize, v: u32) {
        self.b[o..o + 4].copy_from_slice(&v.to_le_bytes());
    }

    /// texte simple ; composé ou unicode : `None`, jamais le cas des noms cherchés ici
    fn texte(&self, o: u32) -> Option<&[u8]> {
        if o == RIEN || o & 0xC000_0000 != 0 {
            return None;
        }
        let n = self.taille(o).ok()? as usize;
        self.b.get(o as usize..(o as usize).checked_add(n)?)
    }

    /// données précédées de leur taille, en fin de fichier ; renvoie leur adresse
    fn bloc(&mut self, data: &[u8]) -> u32 {
        while self.b.len() % 4 != 0 {
            self.b.push(0);
        }
        self.b.extend((data.len() as u32).to_le_bytes());
        let o = self.b.len() as u32;
        self.b.extend(data);
        o
    }

    fn mots(&mut self, v: &[u32]) -> u32 {
        let d: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
        self.bloc(&d)
    }

    /// (clé, les 7 mots de l'emplacement) du premier emplacement qui convient
    fn chercher(&self, ok: impl Fn(&Mots) -> bool) -> Result<Option<(u32, Mots)>> {
        let o = self.u(8)?;
        for i in 0..self.taille(o)? / 8 {
            let (cle, liste) = (self.u(o + 8 * i)?, self.u(o + 8 * i + 4)?);
            for j in 0..self.taille(liste)? / 4 {
                let e = self.u(liste + 4 * j)?;
                let mut m = [0; 7];
                for (k, x) in m.iter_mut().enumerate() {
                    *x = self.u(e + 4 * k as u32)?;
                }
                if ok(&m) {
                    return Ok(Some((cle, m)));
                }
            }
        }
        Ok(None)
    }

    /// nom de classe d'un type (texte composé : dernière partie d'abord)
    fn est_image(&self, m: &Mots) -> bool {
        let Ok(mut o) = m[6].checked_add(4).map_or(Ok(RIEN), |o| self.u(o)) else { return false };
        if o != RIEN && o & 0x4000_0000 != 0 {
            let Ok(x) = self.u(o & 0x3FFF_FFFF) else { return false };
            o = x;
        }
        self.texte(o).is_some_and(|t| t.ends_with(b"Texture2D"))
    }

    /// clé = [type texte, [adresse du texte, séparateur 0]]
    fn cle(&mut self, type_texte: u32, o: u32) -> u32 {
        let t = self.mots(&[o, 0]);
        self.mots(&[type_texte, t])
    }

    fn ajouter(&mut self, adresse: &str) -> Result<()> {
        let du_menu = |m: &Mots| {
            self.texte(m[1]).and_then(|t| t.strip_suffix(BUNDLE.as_bytes())).is_some_and(|t| matches!(t.last(), Some(b'\\' | b'/')))
        };
        let Some((cle_b, mb)) = self.chercher(du_menu)? else {
            return erreur(format!("{BUNDLE} absent du catalogue, rien enregistré"));
        };
        let Some((_, mi)) = self.chercher(|m| self.est_image(m))? else {
            return erreur("aucune image dans le catalogue, rien enregistré");
        };
        // options d'un bundle : [empreinte 128 bits, nom, CRC, taille, réglages communs]
        let options = self.u(mb[5].wrapping_add(4))?;
        let (type_options, commun, type_texte) = (self.u(mb[5])?, self.u(options.wrapping_add(16))?, self.u(cle_b)?);
        // empreinte propre à l'adresse : sinon FM reprendrait dans son cache l'image d'une ancienne version
        let md5 = md5(adresse.as_bytes());
        let nom = format!("uipicker_maj_{}.bundle", md5.iter().map(|x| format!("{x:02x}")).collect::<String>());
        let empreinte = self.bloc(&md5);
        let (o_nom, o_adr, o_cle) = (self.bloc(nom.as_bytes()), self.bloc(adresse.as_bytes()), self.bloc(CLE.as_bytes()));
        let opts = self.mots(&[empreinte, o_nom, 0, 0, commun]);
        let extra = self.mots(&[type_options, opts]);
        let emp_b = self.mots(&[o_nom, o_adr, mb[2], RIEN, 0, extra, mb[6]]);
        let dep = self.mots(&[emp_b]);
        let emp_i = self.mots(&[o_cle, o_cle, mi[2], dep, 0, RIEN, mi[6]]);
        let o = self.u(8)? as usize;
        let mut table = self.b[o..o + self.taille(o as u32)? as usize].to_vec();
        for (cle, e) in [(o_nom, emp_b), (o_cle, emp_i)] {
            let c = self.cle(type_texte, cle);
            let l = self.mots(&[e]);
            table.extend(c.to_le_bytes());
            table.extend(l.to_le_bytes());
        }
        let t = self.bloc(&table);
        self.mettre(8, t);
        Ok(())
    }
}

/// Catalogue avec l'entrée de la popup (remplacée si elle y est déjà).
pub fn catalogue_poser(cat: &[u8], adresse: &str) -> Result<Vec<u8>> {
    let fm = catalogue_retirer(cat).unwrap_or_else(|| cat.to_vec());
    if fm.windows(CLE.len()).any(|w| w == CLE.as_bytes()) {
        return erreur("le catalogue contient déjà l'essai de la popup : retire-le d'abord (124), rien enregistré");
    }
    let taille = fm.len() as u32;
    let mut c = Catalogue::ouvrir(fm)?;
    let table = c.u(8)?;
    c.ajouter(adresse)?;
    c.b.extend(FINAL);
    c.b.extend(table.to_le_bytes());
    c.b.extend(taille.to_le_bytes());
    Ok(c.b)
}

/// Version que porte l'adresse posée.
fn version_posee(cat: &[u8]) -> Option<(u32, u32)> {
    let debut = cat.windows(DOSSIER.len()).position(|w| w == DOSSIER.as_bytes())? + DOSSIER.len();
    let suite = &cat[debut..cat.len().min(debut + 32)];
    let fin = suite.windows(7).position(|w| w == b".bundle")?;
    let (a, b) = std::str::from_utf8(&suite[..fin]).ok()?.rsplit('/').next()?.split_once('.')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

/// App mise à jour sans réinstaller le skin : l'adresse passe à sa version, sinon FM annonce une mise à jour déjà faite.
/// Jamais vers le bas (vieille copie de l'app rouverte). `None` : rien à changer.
pub fn catalogue_a_niveau(cat: &[u8], (a, b): (u32, u32), mac: bool) -> Result<Option<Vec<u8>>> {
    if version_posee(cat).is_none_or(|v| v >= (a, b)) {
        return Ok(None);
    }
    catalogue_poser(cat, &adresse(&format!("{a}.{b}"), mac)).map(Some)
}

/// Catalogue sans la popup (`None` : elle n'y est pas). Les empreintes changées entre-temps par l'app sont gardées.
pub fn catalogue_retirer(cat: &[u8]) -> Option<Vec<u8>> {
    let fin = cat.len().checked_sub(FINAL.len() + 8)?;
    let (marque, reste) = cat[fin..].split_at(FINAL.len());
    let taille = u32::from_le_bytes(reste[4..].try_into().ok()?) as usize;
    if marque != FINAL || !(12..=fin).contains(&taille) {
        return None;
    }
    let mut b = cat[..taille].to_vec();
    b[8..12].copy_from_slice(&reste[..4]);
    Some(b)
}

/// MD5 (RFC 1321) : la forme d'empreinte des bundles de FM ; ne protège rien ici.
fn md5(data: &[u8]) -> [u8; 16] {
    const R: [u32; 16] = [7, 12, 17, 22, 5, 9, 14, 20, 4, 11, 16, 23, 6, 10, 15, 21];
    let mut h: [u32; 4] = [0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476];
    let mut m = data.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend((data.len() as u64 * 8).to_le_bytes());
    for bloc in m.chunks(64) {
        let [mut a, mut b, mut c, mut d] = h;
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), 5 * i + 1),
                2 => (b ^ c ^ d, 3 * i + 5),
                _ => (c ^ (b | !d), 7 * i),
            };
            let g = g % 16 * 4;
            let k = (((i + 1) as f64).sin().abs() * 4_294_967_296.0) as u32;
            let x = u32::from_le_bytes([bloc[g], bloc[g + 1], bloc[g + 2], bloc[g + 3]]);
            let s = a.wrapping_add(f).wrapping_add(k).wrapping_add(x);
            (a, d, c, b) = (d, c, b, b.wrapping_add(s.rotate_left(R[i / 16 * 4 + i % 4])));
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d]) {
            *x = x.wrapping_add(y);
        }
    }
    let mut r = [0; 16];
    r.chunks_mut(4).zip(h).for_each(|(o, x)| o.copy_from_slice(&x.to_le_bytes()));
    r
}

// ------------------------------------------------------------------------------------------------- menu principal
/// La popup est-elle dans ce menu ?
pub fn posee(menu: &Atelier) -> bool {
    menu.bundle.data.windows(CLE.len()).any(|w| w == CLE.as_bytes())
}

fn bloc(b: &[u8]) -> Vec<u8> {
    [&(b.len() as u32).to_le_bytes(), b].concat()
}

fn chemin(s: &str) -> Vec<u8> {
    bloc(&[&[1, 1, s.len() as u8], s.as_bytes()].concat())
}

fn evenements(corps: &[Vec<u8>]) -> Value {
    let mut b = vec![1, 1, 1, corps.len() as u8];
    for c in corps {
        b.push(1);
        b.extend(bloc(c));
    }
    Value::Map(vec![("m_bytes".into(), liste_octets(&b))])
}

/// Modèle d'écran de FM, dans un des deux bundles de modèles (originaux).
fn modele_de<'a>(sources: &'a [Atelier], nom: &str) -> Result<(&'a Atelier, Modele)> {
    for a in sources {
        for (pid, _) in a.noms_lus().iter().filter(|(_, n)| n == nom) {
            let v = a.lire(*pid)?;
            if v.get("m_VisualTree").is_some() {
                return Ok((a, Modele::depuis(v)?));
            }
        }
    }
    erreur(format!("{nom} introuvable, rien enregistré"))
}

fn premier(t: &Modele, depuis: Option<i64>, quoi: &str, ok: impl Fn(i64) -> bool) -> Result<i64> {
    t.parcours(depuis).into_iter().find(|r| ok(*r)).ok_or_else(|| Error(format!("{quoi} introuvable, rien enregistré")))
}

/// L'événement du bouton « quitter » de la fin de démo de FM, recopié.
fn fermeture_directe(sources: &[Atelier]) -> Result<Vec<u8>> {
    let (_, t) = modele_de(sources, DEMO)?;
    for r in t.tous_rids() {
        let Some(b) = t.elem(r).and_then(|d| d.get("Events")).and_then(|e| e.get("m_bytes")).and_then(octets) else { continue };
        // 4 octets d'en-tête, puis 1 + taille sur 4
        if b.get(9..).is_some_and(|x| x.starts_with(&QUITTER_DIRECT)) {
            let n = u32::from_le_bytes([b[5], b[6], b[7], b[8]]) as usize;
            if let Some(e) = b.get(9..9 + n) {
                return Ok(e.to_vec());
            }
        }
    }
    erreur(format!("{DEMO} : bouton quitter introuvable, rien enregistré"))
}

fn mettre(v: Option<&mut Value>, champs: Vec<(&str, Value)>) {
    if let Some(v) = v {
        for (k, x) in champs {
            v.set(k, x);
        }
    }
}

fn simple(t: &mut Modele, f: &mut Feuille, parent: i64, classes: &[&str], nom: &str, css: &[(&str, Value)]) -> Result<i64> {
    let r = t.creer_element_simple(parent, None, classes, nom)?;
    f.styler(t, r, css)?;
    Ok(r)
}

/// Nouvel élément copié d'un autre, sans ses classes ni ses styles.
fn copie(t: &mut Modele, r: i64, parent: i64, nom: &str, classes: &[&str]) -> Result<i64> {
    let n = t.cloner_simple(r, parent, None)?;
    mettre(t.sd_mut(n), vec![("name", nom.into())]);
    t.set_classes(n, classes.iter().map(|c| c.to_string()).collect());
    mettre(t.elem_mut(n), vec![("m_RuleIndex", Value::Int(-1))]);
    Ok(n)
}

fn texte(sd: Option<&mut Value>, contenu: &str) {
    if let Some(sd) = sd {
        crate::ecrans::fixer_texte(sd, contenu);
    }
}

fn centre() -> Vec<(&'static str, Value)> {
    vec![("align-items", "center".into()), ("justify-content", "center".into())]
}

/// Pose la popup dans le menu principal D'ORIGINE. `sources` : les deux bundles de modèles d'origine (`separateur::VTA`).
pub fn poser(menu: &mut Atelier, sources: &[Atelier], tx: &Textes) -> Result<()> {
    let quitter_fm = fermeture_directe(sources)?;
    let (af, fen_fm) = modele_de(sources, FENETRE)?;
    let (_, actions) = modele_de(sources, ACTIONS)?;
    let (_, principal) = modele_de(sources, PRINCIPAL)?;

    let pid = menu.par_nom("MainMenu").ok_or_else(|| Error("MainMenu introuvable, rien enregistré".into()))?;
    let tt = menu.lire(pid)?;
    let mut f = Feuille::lire(menu, &tt)?;
    let mut t = Modele::depuis(tt)?;
    let fin = |t: &Modele, r: i64, s: &str| t.type_name(r).ends_with(s);
    let racine = premier(&t, None, "MainMenu : racine", |r| fin(&t, r, "BindingRoot"))?;
    let variables = premier(&t, None, "MainMenu : variables", |r| fin(&t, r, "BindingVariables"))?;
    let vis = premier(&t, None, "MainMenu : affichage", |r| fin(&t, r, "SIVisible") && t.liaison(r, "Binding").is_some())?;
    let quitter = premier(&t, None, "MainMenu : bouton", |r| t.nom(r) == "quit_button" && t.template_alias(r) == "button-base-label")?;
    let image = premier(&t, None, "MainMenu : image", |r| fin(&t, r, "SIImage"))?;
    let zero = || ("flex-shrink", Value::Int(0));

    // dernier enfant : dessiné par-dessus le menu
    let cadre = copie(&mut t, variables, racine, "UIPickerPopupMaj", &[CLASSE])?;
    let variable = |nom: &str, v: String| {
        Value::Map(vec![
            ("m_name".into(), nom.into()),
            ("m_scopeValue".into(), Value::Map(vec![("m_serializedData".into(), v.into())])),
        ])
    };
    mettre(t.sd_mut(cadre), vec![
        ("pickingMode", Value::Int(1)),
        ("pickingMode_UxmlAttributeFlags", Value::Int(1)),
        ("ValueVariables", Value::List(vec![variable(VUE, "Bool|0|".into()), variable(ADR, format!("String|{}|", cible()))])),
        ("ValueVariables_UxmlAttributeFlags", Value::Int(1)),
    ]);
    f.styler(&mut t, cadre, &[plein(), centre()].concat())?;

    let v = t.creer_element_simple(cadre, None, &[], "UIPickerPopupMajVisible")?;
    t.vers_visible(v, vis, VUE, true, "UIPickerPopupMajVisible")?;
    if let Some(sd) = t.sd_mut(v) {
        for k in ["InvertDirectBinding_UxmlAttributeFlags", "Binding_UxmlAttributeFlags"] {
            if sd.get(k).is_some() {
                sd.set(k, Value::Int(1));
            }
        }
    }

    // boîte et cache à la taille de l'image ; textes et boutons posés dessus et coupés par le cache
    let boite = simple(&mut t, &mut f, v, &[], "UIPickerPopupMajBoite", &[zero()])?;
    // voile : 10 fenêtres de plus de chaque côté, en % de la boîte (boîte vide = pas de voile) ; bloque les clics du menu
    let loin = || pct(-1000.0);
    let voile = simple(&mut t, &mut f, boite, &[VOILE], "UIPickerPopupMajVoile", &[
        ("position", "absolute".into()), ("left", loin()), ("right", loin()), ("top", loin()), ("bottom", loin()),
    ])?;
    mettre(t.sd_mut(voile), vec![("pickingMode", Value::Int(0)), ("pickingMode_UxmlAttributeFlags", Value::Int(1))]);
    let cache = simple(&mut t, &mut f, boite, &[], "UIPickerPopupMajCache", &[("overflow", "hidden".into()), zero()])?;
    // cette image donne la taille, jamais vue
    let im = copie(&mut t, image, cache, "UIPickerPopupMajImage", &[])?;
    mettre(t.sd_mut(im), vec![
        ("StaticImage", Value::Map(vec![
            ("m_AssetGUID".into(), CLE.into()),
            ("m_SubObjectName".into(), "".into()),
            ("m_SubObjectType".into(), "".into()),
        ])),
        ("StaticImage_UxmlAttributeFlags", Value::Int(1)),
    ]);
    let rogne = || Value::Float(-MARGE);
    let im2_css = [
        ("position", "absolute".into()),
        ("left", Value::Int(0)),
        ("top", Value::Float((NUM_H - HAUTEUR / 2.0) / 2.0)),
        ("width", Value::Float(LARGEUR / 2.0)),
        ("height", Value::Float(HAUTEUR / 2.0)),
    ];
    f.styler(&mut t, im, &[
        ("margin-top", rogne()), ("margin-right", rogne()), ("margin-bottom", rogne()), ("margin-left", rogne()),
        zero(), ("opacity", Value::Int(0)),
    ])?;
    let dessus = simple(&mut t, &mut f, cache, &[], "UIPickerPopupMajCentre", &[plein(), centre()].concat())?;

    // fenêtre de FM, avec ses classes (donc les couleurs des thèmes) et ses styles
    let modele_f = premier(&fen_fm, None, FENETRE, |r| fen_fm.nom(r) == "notifications-modal-dialog-default-default")?;
    let fen = t.cloner_externe(&fen_fm, modele_f, dessus, None)?;
    f.copier_de(&Feuille::lire(af, fen_fm.document())?, &mut t, fen)?;
    let dedans = |t: &Modele, nom: &str| premier(t, Some(fen), nom, |r| t.nom(r) == nom && t.template_alias(r).is_empty());
    let titre = dedans(&t, "title-text")?;
    texte(t.sd_mut(titre), &tx.titre);
    let corps = dedans(&t, "body-text")?;
    texte(t.sd_mut(corps), &tx.phrase);
    f.styler(&mut t, corps, &[
        ("max-width", Value::Int(420)), ("white-space", "normal".into()), ("-unity-text-align", "middle-center".into()),
    ])?;
    let haut = t.parent_de(corps).ok_or_else(|| Error(format!("{FENETRE} : contenu introuvable")))?;
    let ligne = simple(&mut t, &mut f, haut, &[], "UIPickerPopupMajLigne", &[
        ("flex-direction", "row".into()), ("align-items", "center".into()), ("justify-content", "space-between".into()),
        ("width", Value::Float(NUM_L)), ("margin-top", Value::Int(16)), zero(),
    ])?;
    for (nom, contenu) in [("UIPickerPopupMajInstallee", &tx.installee), ("UIPickerPopupMajDisponible", &tx.disponible)] {
        let x = copie(&mut t, corps, ligne, nom, &["body-md", "secondary-text-colour"])?;
        texte(t.sd_mut(x), contenu);
        f.styler(&mut t, x, &[("width", Value::Float(COLONNE)), ("-unity-text-align", "middle-center".into())])?;
    }
    let numeros = simple(&mut t, &mut f, haut, &[], "UIPickerPopupMajNumeros", &[
        ("width", Value::Float(NUM_L)), ("height", Value::Float(NUM_H)), ("overflow", "hidden".into()), zero(),
    ])?;
    let im2 = copie(&mut t, im, numeros, "UIPickerPopupMajNumerosImage", &[])?;
    f.styler(&mut t, im2, &im2_css)?;

    // rangée inversée de FM : le premier posé est à droite, le bouton principal à gauche
    let vieux: Vec<i64> = t.parcours(Some(fen)).into_iter().filter(|r| !t.template_alias(*r).is_empty()).collect();
    let rangee = vieux.first().and_then(|r| t.parent_de(*r)).ok_or_else(|| Error(format!("{FENETRE} : boutons introuvables")))?;
    vieux.into_iter().for_each(|r| t.retirer(r));
    let masquer = [&COPIER[..], &chemin("const.True"), &chemin(VUE), &[1, 0]].concat();
    bouton(&mut t, quitter, rangee, "UIPickerPopupMajContinuer", &tx.continuer, &[masquer], None)?;
    let ouvrir = [&OUVRIR[..], &chemin(ADR)].concat();
    bouton(&mut t, quitter, rangee, "UIPickerPopupMajQuitter", &tx.quitter, &[ouvrir, quitter_fm], Some(&principal))?;
    if let Some(r) = actions.racine() {
        t.copier_usings(&actions, r); // déclare le bouton principal
    }

    t.finir();
    f.enregistrer(menu);
    let v = t.vers_value();
    menu.types_ref_manquants(pid, &v, &sources.iter().collect::<Vec<_>>());
    menu.poser(pid, v);
    Ok(())
}

/// Copie du bouton « quitter » du menu. `gabarit` : autre modèle de bouton, mêmes surcharges, visées par les numéros de
/// CE modèle.
fn bouton(t: &mut Modele, modele: i64, rangee: i64, nom: &str, libelle: &str, evs: &[Vec<u8>], gabarit: Option<&Modele>) -> Result<()> {
    let b = t.cloner(modele, rangee, None)?;
    mettre(t.sd_mut(b), vec![("name", nom.into())]);
    t.set_classes(b, vec!["margin-right-global-gap-regular".into()]);
    if gabarit.is_some() {
        mettre(t.elem_mut(b), vec![("m_TemplateAlias", PRINCIPAL.into())]);
        mettre(t.sd_mut(b), vec![("templateId", PRINCIPAL.into())]);
    }
    let n = t.elem(b).and_then(|e| e.get("m_SerializedDataOverride")).and_then(Value::as_list).map_or(0, <[Value]>::len);
    let mut poses = 0;
    for i in 0..n {
        let o = t.elem(b).and_then(|e| e.get("m_SerializedDataOverride")).and_then(|l| l.index(i));
        let Some(r) = o.and_then(|o| o.get("m_SerializedData")).and_then(crate::modele::rid_de) else { continue };
        let classe = t.type_ref(r).unwrap_or("").split('/').next().unwrap_or("").to_string();
        if let Some(g) = gabarit {
            let vise = premier(g, None, PRINCIPAL, |x| g.type_name(x).ends_with(&classe))?;
            let id = g.elem(vise).and_then(|e| e.get("m_Id")).cloned().unwrap_or(Value::Int(0));
            let l = t.elem_mut(b).and_then(|e| e.get_mut("m_SerializedDataOverride")).and_then(Value::as_list_mut);
            mettre(l.and_then(|l| l.get_mut(i)), vec![("m_ElementId", id.clone()), ("m_ElementIdsPath", Value::List(vec![id.clone()]))]);
            mettre(t.elem_mut(r), vec![("uxmlAssetId", id)]);
        }
        match classe.as_str() {
            "SIButton" => mettre(t.elem_mut(r), vec![("Events", evenements(evs)), ("Events_UxmlAttributeFlags", Value::Int(1))]),
            "SIText" => texte(t.elem_mut(r), libelle),
            _ => continue,
        }
        poses += 1;
    }
    if poses != 2 {
        return erreur("MainMenu : bouton de FM changé, rien enregistré");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn md5_connu() {
        let h = |d: &[u8]| md5(d).iter().map(|x| format!("{x:02x}")).collect::<String>();
        assert_eq!(h(b"uipicker-popup-maj"), CLE);
        assert_eq!(h(b""), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(h(&[b'a'; 119]), "8a7bd0732ed6a28ce75f6dabc90e1613");
    }

    /// Petit catalogue de même forme : le menu et une image, une clé chacun.
    fn catalogue() -> Vec<u8> {
        let mut c = Catalogue { b: vec![0; 16] };
        c.mettre(0, 0x0DE3_8942);
        c.mettre(4, 2);
        let menu = c.bloc(format!("{{x}}\\{BUNDLE}").as_bytes());
        let texture = c.bloc(b"UnityEngine.Texture2D");
        let types = c.mots(&[RIEN, texture]);
        let commun = c.mots(&[7]);
        let opts = c.mots(&[RIEN, menu, 0x1234, 9, commun]);
        let extra = c.mots(&[5, opts]);
        let (a, b) = (c.mots(&[menu, menu, 3, RIEN, 0, extra, types]), c.mots(&[menu, commun, 4, RIEN, 0, RIEN, types]));
        let (la, lb, k) = (c.mots(&[a]), c.mots(&[b]), c.mots(&[77, 78]));
        let t = c.mots(&[k, la, k, lb]);
        c.mettre(8, t);
        c.b.push(1); // taille pas multiple de 4
        c.b
    }

    #[test]
    fn catalogue_pose_repose_retire() {
        let fm = catalogue();
        let un = catalogue_poser(&fm, &adresse("2.47", false)).unwrap();
        let deux = catalogue_poser(&un, &adresse("2.48", false)).unwrap();
        assert_eq!(deux, catalogue_poser(&fm, &adresse("2.48", false)).unwrap(), "la nouvelle remplace l'ancienne");
        assert_eq!(catalogue_retirer(&deux).unwrap(), fm);
        assert!(catalogue_retirer(&fm).is_none());
        // tout ce qui est à FM reste en place, sauf l'adresse de la table
        assert!(un[..8] == fm[..8] && un[12..fm.len()] == fm[12..]);
        let c = Catalogue::ouvrir(un).unwrap();
        let (_, m) = c.chercher(|m| c.texte(m[1]) == Some(adresse("2.47", false).as_bytes())).unwrap().unwrap();
        assert_eq!(m[2], 3);
        let (_, m) = c.chercher(|m| c.texte(m[0]) == Some(CLE.as_bytes())).unwrap().unwrap();
        assert!(c.est_image(&m));
        // empreinte remise à 0 par l'app entre-temps : gardée au retrait
        let mut b = c.b.clone();
        b[13] = 9;
        assert_eq!(catalogue_retirer(&b).unwrap()[13], 9);
    }

    #[test]
    fn app_a_jour_sans_reinstaller() {
        let fm = catalogue();
        for mac in [false, true] {
            let pose = |v: &str| catalogue_poser(&fm, &adresse(v, mac)).unwrap();
            // de la 2.47 à la 2.49, version sautée
            assert_eq!(catalogue_a_niveau(&pose("2.47"), (2, 49), mac).unwrap().unwrap(), pose("2.49"));
            assert!(catalogue_a_niveau(&pose("2.49"), (2, 49), mac).unwrap().is_none());
            assert!(catalogue_a_niveau(&pose("2.49"), (2, 47), mac).unwrap().is_none(), "vieille app rouverte");
            assert!(catalogue_a_niveau(&pose("2.99"), (3, 0), mac).unwrap().is_some());
        }
        assert!(catalogue_a_niveau(&fm, (2, 49), false).unwrap().is_none(), "sans popup");
    }

    #[test]
    fn catalogue_inconnu_ou_abime_refuse() {
        let mut fm = catalogue();
        assert!(catalogue_poser(&fm[..40], "x").is_err());
        fm[8..12].copy_from_slice(&0xFFFF_FFF0u32.to_le_bytes());
        assert!(catalogue_poser(&fm, "x").is_err());
        fm[0] = 0;
        assert!(catalogue_poser(&fm, "x").is_err());
        assert!(catalogue_poser(b"", "x").is_err());
    }
}
