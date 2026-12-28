//! Page « BepInEx + mod » : installe BepInEx (zip téléchargé par le joueur, jamais redistribué) et notre mod
//! StatsSaisons, puis repose `rang_stats` (percentile avec le mod, rang sans lui).
//!
//! Un BepInEx déjà dans le jeu n'est jamais écrasé ; on ne retire que ce que l'app a posé.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::{Value, json};
use fm27_core::ecrans::MOD_STATS_ACTIF;
use sha2::{Digest, Sha256};

use crate::taches::Sortie;
use crate::{Serveur, noms_reels, systeme};

/// fichiers du zip officiel « BepInEx-Unity.IL2CPP-win-x64-6.0.0-be.788 » : « sha256  chemin », rien d'autre n'est copié
const MANIFESTE: &str = include_str!("bepinex_788.txt");
const MOD: &str = "StatsSaisons.dll";
/// écrit dans BepInEx quand c'est l'app qui l'a installé : elle peut alors aussi le retirer
const MARQUE: &str = "installe_par_le_skin.txt";
const COEUR: &str = "BepInEx.Unity.IL2CPP.dll";
/// le journal grossit tant que FM tourne ; nos lignes sont écrites au démarrage
const JOURNAL_LU: u64 = 512 * 1024;

/// zip choisi à la main (sinon : trouvé dans Téléchargements / Bureau)
static ZIP: Mutex<Option<PathBuf>> = Mutex::new(None);

fn manifeste() -> impl Iterator<Item = (&'static str, &'static str)> {
    MANIFESTE.lines().filter_map(|l| l.split_once("  "))
}

fn sha(octets: &[u8]) -> String {
    Sha256::digest(octets).iter().map(|x| format!("{x:02x}")).collect()
}

fn dll(jeu: &Path) -> PathBuf {
    jeu.join("BepInEx").join("plugins").join(MOD)
}

/// Activé depuis l'app. Une dll posée à la main ne compte pas : le skin garde le rang et l'app n'y touche pas.
fn actif(jeu: &Path) -> bool {
    dll(jeu).is_file() && jeu.join("BepInEx").join(MOD_STATS_ACTIF).is_file()
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Chargeur {
    Absent,
    /// BepInEx 6 IL2CPP ; vrai = la version essayée avec le mod
    Present(bool),
    /// autre édition de BepInEx, ou autre programme qui se charge par winhttp.dll
    Etranger,
}

fn chargeur(jeu: &Path) -> Chargeur {
    let coeur = jeu.join("BepInEx").join("core");
    let entree = jeu.join("winhttp.dll").is_file();
    match std::fs::read(coeur.join(COEUR)) {
        Ok(o) if entree => {
            let attendu = manifeste().find(|(_, c)| c.ends_with(COEUR)).map(|(h, _)| h);
            Chargeur::Present(attendu == Some(sha(&o).as_str()))
        }
        Ok(_) => Chargeur::Absent, // winhttp.dll effacé : à remettre
        Err(_) if entree || coeur.is_dir() => Chargeur::Etranger,
        Err(_) => Chargeur::Absent,
    }
}

/// zips de BepInEx dans Téléchargements et Bureau, puis celui choisi à la main en premier
fn zips() -> Vec<PathBuf> {
    let mut l: Vec<PathBuf> = ZIP.lock().unwrap().clone().into_iter().filter(|p| p.is_file()).collect();
    // tests : jamais les vrais Téléchargements
    if !cfg!(test) {
        for d in noms_reels::dossiers_recherche() {
            for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
                let n = e.file_name().to_string_lossy().to_lowercase();
                if n.starts_with("bepinex") && n.ends_with(".zip") {
                    l.push(e.path());
                }
            }
        }
    }
    l
}

/// Tous les fichiers attendus, contrôlés un par un ; `None` : pas la bonne version, incomplet ou modifié.
fn lire_zip(zip: &Path) -> Option<Vec<(&'static str, Vec<u8>)>> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(zip).ok()?).ok()?;
    let mut out = Vec::new();
    for (h, chemin) in manifeste() {
        let mut o = Vec::new();
        z.by_name(chemin).ok()?.read_to_end(&mut o).ok()?;
        if sha(&o) != h {
            return None;
        }
        out.push((chemin, o));
    }
    Some(out)
}

fn copier_chargeur(jeu: &Path, fichiers: &[(&str, Vec<u8>)]) -> std::io::Result<()> {
    // winhttp.dll (1er de la liste) en dernier : sans lui rien ne se charge, une copie coupée ne gêne pas FM
    for (chemin, o) in fichiers.iter().rev() {
        let p = jeu.join(chemin);
        std::fs::create_dir_all(p.parent().unwrap_or(jeu))?;
        std::fs::write(p, o)?;
    }
    std::fs::write(jeu.join("BepInEx").join(MARQUE), "BepInEx 6.0.0-be.788\n")
}

/// BepInEx posé par l'app et plus aucun autre mod : on le retire aussi (fichiers inchangés + ceux qu'il a fabriqués).
fn retirer_chargeur(jeu: &Path) -> std::io::Result<bool> {
    let b = jeu.join("BepInEx");
    let autres = ["plugins", "patchers"].iter().any(|d| std::fs::read_dir(b.join(d)).is_ok_and(|mut l| l.next().is_some()));
    if !b.join(MARQUE).is_file() || autres {
        return Ok(false);
    }
    for (h, chemin) in manifeste() {
        let p = jeu.join(chemin);
        if std::fs::read(&p).is_ok_and(|o| sha(&o) == h) {
            std::fs::remove_file(&p)?;
        }
    }
    for d in ["interop", "unity-libs", "cache"] {
        if b.join(d).is_dir() {
            std::fs::remove_dir_all(b.join(d))?;
        }
    }
    std::fs::remove_file(b.join(MARQUE))?;
    for d in ["core", "plugins", "patchers"] {
        let _ = std::fs::remove_dir(b.join(d)); // seulement s'ils sont vides
    }
    let _ = std::fs::remove_dir(jeu.join("dotnet"));
    Ok(true)
}

/// Ce que le mod a écrit au dernier lancement de FM : "ok", "version" (FM trop récent pour lui) ou "pas_lance".
fn dernier_lancement(jeu: &Path) -> &'static str {
    let journal = jeu.join("BepInEx").join("LogOutput.log");
    let date = |p: &Path| p.metadata().and_then(|m| m.modified()).ok();
    if date(&journal) < date(&dll(jeu)) {
        return "pas_lance";
    }
    let mut o = Vec::new();
    if let Ok(f) = std::fs::File::open(&journal) {
        let _ = f.take(JOURNAL_LU).read_to_end(&mut o);
    }
    let t = String::from_utf8_lossy(&o);
    if t.contains("limite de 100 lev") {
        "ok"
    } else if t.contains("Version de FM non reconnue") || t.contains("pas celui attendu") {
        "version"
    } else {
        "pas_lance"
    }
}

impl Serveur {
    fn mod_livre(&self) -> Option<Vec<u8>> {
        std::fs::read(self.skin.join("outils").join("mod_stats").join(MOD)).ok()
    }

    /// `bepinex` de `/api/etat` ; nul : pas possible ici (Mac : le mod lit la mémoire du FM de Windows)
    pub(crate) fn etat_bepinex(&self) -> Value {
        let Some(jeu) = self.racine_jeu().filter(|_| !crate::chemin_jeu::MAC) else { return Value::Null };
        let pose = if actif(&jeu) { std::fs::read(dll(&jeu)).ok() } else { None };
        json!({
            "linux": cfg!(target_os = "linux"),
            "chargeur": match chargeur(&jeu) {
                Chargeur::Absent => "absent",
                Chargeur::Present(true) => "ok",
                Chargeur::Present(false) => "autre_version",
                Chargeur::Etranger => "etranger",
            },
            "zip": zips().first().map(|p| p.file_name().unwrap_or_default().to_string_lossy().into_owned()),
            "mod": match &pose { None => "absent", Some(o) if Some(o) == self.mod_livre().as_ref() => "ok", _ => "ancien" },
            "lancement": pose.is_some().then(|| dernier_lancement(&jeu)),
        })
    }

    pub(crate) fn bepinex_choisir(&self) -> (u16, Value) {
        let depart = noms_reels::dossiers_recherche().first().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
        let p = systeme::parcourir_fichier(&self.tr_app("Zip de BepInEx (build 788)", "BepInEx zip (build 788)"), &depart, false);
        if !p.is_empty() {
            *ZIP.lock().unwrap() = Some(PathBuf::from(p));
        }
        (200, json!({"message": "ok"}))
    }

    /// percentile ou rang selon le mod : la fonction regarde elle-même s'il est là
    fn reposer_rang(&self, s: &Sortie) -> i32 {
        if !self.skin_installe() {
            if self.racine_jeu().is_some_and(|j| actif(&j)) {
                s.ligne(self.tr("Le skin n'est pas encore installé : installe-le pour voir le percentile.", "The skin is not installed yet: install it to see the percentile."));
            }
            return 0;
        }
        self.rafraichir(s);
        self.si_actif("rang_stats", s)
    }

    pub(crate) fn bepinex_installer(&self, s: &Sortie) -> i32 {
        let Some(jeu) = self.racine_jeu() else { return self.sans_jeu(s) };
        match chargeur(&jeu) {
            Chargeur::Present(_) => s.ligne(self.tr("BepInEx est déjà dans le jeu : gardé tel quel.", "BepInEx is already in the game: left as it is.")),
            Chargeur::Etranger => {
                s.ligne(self.tr(
                    "Le jeu contient déjà un autre BepInEx (pas la version 6 IL2CPP) ou un autre programme (winhttp.dll) : rien n'a été touché. Retire-le d'abord.",
                    "The game already contains another BepInEx (not version 6 IL2CPP) or another program (winhttp.dll): nothing was changed. Remove it first.",
                ));
                return 1;
            }
            Chargeur::Absent => {
                let Some(fichiers) = zips().iter().find_map(|z| lire_zip(z)) else {
                    s.ligne(self.tr(
                        "Le bon zip de BepInEx n'a pas été trouvé (build 788, Unity IL2CPP, Windows x64). Télécharge-le avec le bouton de la page, ou choisis-le à la main, sans l'ouvrir ni le modifier.",
                        "The right BepInEx zip was not found (build 788, Unity IL2CPP, Windows x64). Download it with the button on the page, or pick it by hand, without opening or changing it.",
                    ));
                    return 1;
                };
                if let Err(e) = copier_chargeur(&jeu, &fichiers) {
                    s.ligne(self.tr(&format!("BepInEx pas copié : {e}"), &format!("BepInEx not copied: {e}")));
                    return 1;
                }
                s.ligne(self.tr("BepInEx installé.", "BepInEx installed."));
            }
        }
        if !self.mod_copier(&jeu, s) {
            return 1;
        }
        if let Err(e) = std::fs::write(jeu.join("BepInEx").join(MOD_STATS_ACTIF), "") {
            s.ligne(self.tr(&format!("Mod pas activé : {e}"), &format!("Mod not enabled: {e}")));
            return 1;
        }
        self.reposer_rang(s)
    }

    fn mod_copier(&self, jeu: &Path, s: &Sortie) -> bool {
        let r = match self.mod_livre() {
            Some(o) => std::fs::create_dir_all(jeu.join("BepInEx").join("plugins")).and_then(|_| std::fs::write(dll(jeu), o)),
            None => Err(std::io::Error::new(std::io::ErrorKind::NotFound, format!("outils/mod_stats/{MOD}"))),
        };
        s.ligne(match &r {
            Ok(()) => self.tr("Mod Stats Saisons installé.", "Stats Saisons mod installed."),
            Err(e) => self.tr(&format!("Mod pas copié (antivirus ?) : {e}"), &format!("Mod not copied (antivirus?): {e}")),
        });
        r.is_ok()
    }

    /// installation du skin : le mod déjà posé suit la version livrée avec l'app
    pub(crate) fn mod_a_jour(&self, s: &Sortie) {
        let Some(jeu) = self.racine_jeu() else { return };
        if actif(&jeu) && std::fs::read(dll(&jeu)).is_ok_and(|o| self.mod_livre().is_some_and(|l| l != o)) {
            self.mod_copier(&jeu, s);
        }
    }

    /// le mod, et BepInEx si c'est l'app qui l'a mis ; les stats déjà copiées restent
    pub(crate) fn mod_enlever(&self, s: &Sortie) -> i32 {
        let Some(jeu) = self.racine_jeu() else { return self.sans_jeu(s) };
        if !actif(&jeu) {
            return 0;
        }
        let retrait = std::fs::remove_file(dll(&jeu)).and_then(|_| std::fs::remove_file(jeu.join("BepInEx").join(MOD_STATS_ACTIF)));
        match retrait.and_then(|_| retirer_chargeur(&jeu)) {
            Ok(tout) => {
                s.ligne(self.tr("Mod Stats Saisons retiré.", "Stats Saisons mod removed."));
                if tout {
                    s.ligne(self.tr("BepInEx retiré aussi (posé par l'app, aucun autre mod).", "BepInEx removed too (installed by the app, no other mod)."));
                }
                0
            }
            Err(e) => {
                s.ligne(self.tr(&format!("Retrait incomplet : {e}"), &format!("Removal incomplete: {e}")));
                1
            }
        }
    }

    pub(crate) fn bepinex_retirer(&self, s: &Sortie) -> i32 {
        let code = self.mod_enlever(s);
        // FM mis à jour sans le skin : le mod s'enlève quand même, les fichiers du jeu ne sont pas touchés
        if code != 0 || self.autre_maj_bloque() { code } else { self.reposer_rang(s) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;

    fn sortie(f: impl FnOnce(&Sortie) -> i32) -> (i32, String) {
        let t = Mutex::new(crate::TacheEtat::default());
        let s = Sortie { tache: &t };
        let code = f(&s);
        (code, s.lignes().join("\n"))
    }

    fn banc(nom: &str) -> (PathBuf, Serveur) {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join(format!("bepinex-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (skin, jeu) = (base.join("skin"), base.join("jeu"));
        std::fs::create_dir_all(skin.join("outils/mod_stats")).unwrap();
        std::fs::create_dir_all(skin.join("backups")).unwrap();
        std::fs::create_dir_all(jeu.join(crate::chemin_jeu::donnees_jeu())).unwrap();
        std::fs::write(skin.join("outils/mod_stats").join(MOD), "mod 2").unwrap();
        let s = Serveur::nouveau(&skin, Some(jeu.clone()), "jeton");
        (jeu, s)
    }

    #[test]
    fn bepinex_deja_la_garde_les_autres_mods() {
        let (jeu, srv) = banc("present");
        let plugins = jeu.join("BepInEx/plugins");
        std::fs::create_dir_all(&plugins).unwrap();
        std::fs::create_dir_all(jeu.join("BepInEx/core")).unwrap();
        std::fs::write(jeu.join("BepInEx/core").join(COEUR), "à lui").unwrap();
        std::fs::write(jeu.join("winhttp.dll"), "à lui").unwrap();
        std::fs::write(plugins.join("Autre.dll"), "autre").unwrap();
        assert_eq!(chargeur(&jeu), Chargeur::Present(false));
        // dll mise à la main, pas activée dans l'app : rang, et l'app n'y touche pas
        let aa = srv.jeu_aa().unwrap();
        std::fs::write(plugins.join(MOD), "à la main").unwrap();
        assert!(!fm27_core::ecrans::mod_stats(&aa));
        assert_eq!(srv.etat_bepinex()["mod"], "absent");
        sortie(|s| { srv.mod_a_jour(s); srv.mod_enlever(s) });
        assert_eq!(std::fs::read(plugins.join(MOD)).unwrap(), "à la main".as_bytes());
        assert_eq!(sortie(|s| srv.bepinex_installer(s)).0, 0);
        assert_eq!(std::fs::read(plugins.join(MOD)).unwrap(), b"mod 2");
        assert_eq!(srv.etat_bepinex()["mod"], "ok");
        assert!(fm27_core::ecrans::mod_stats(&aa));
        // BepInEx coupé : le mod ne tourne pas, donc le rang
        std::fs::rename(jeu.join("winhttp.dll"), jeu.join("w")).unwrap();
        assert!(!fm27_core::ecrans::mod_stats(&aa));
        std::fs::rename(jeu.join("w"), jeu.join("winhttp.dll")).unwrap();
        // mise à jour du mod à l'installation du skin
        std::fs::write(plugins.join(MOD), "mod 1").unwrap();
        assert_eq!(srv.etat_bepinex()["mod"], "ancien");
        sortie(|s| { srv.mod_a_jour(s); 0 });
        assert_eq!(std::fs::read(plugins.join(MOD)).unwrap(), b"mod 2");
        // retrait : le nôtre seulement
        assert_eq!(sortie(|s| srv.bepinex_retirer(s)).0, 0);
        assert!(!plugins.join(MOD).exists() && plugins.join("Autre.dll").is_file());
        assert!(!fm27_core::ecrans::mod_stats(&aa) && !jeu.join("BepInEx").join(MOD_STATS_ACTIF).exists());
        assert_eq!(std::fs::read(jeu.join("winhttp.dll")).unwrap(), "à lui".as_bytes());
        // jamais posé : rien à mettre à jour
        sortie(|s| { srv.mod_a_jour(s); 0 });
        assert!(!plugins.join(MOD).exists());
        std::fs::remove_dir_all(jeu.parent().unwrap()).ok();
    }

    #[test]
    fn autre_chargeur_ou_mauvais_zip_rien_ecrit() {
        let (jeu, srv) = banc("refus");
        std::fs::write(jeu.join("winhttp.dll"), "autre programme").unwrap();
        assert_eq!(sortie(|s| srv.bepinex_installer(s)).0, 1);
        assert!(!jeu.join("BepInEx").exists());
        std::fs::remove_file(jeu.join("winhttp.dll")).unwrap();
        // zip au bon nom mais au contenu changé
        let faux = jeu.join("BepInEx-faux.zip");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&faux).unwrap());
        for (_, c) in manifeste() {
            z.start_file(c, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b"faux").unwrap();
        }
        z.finish().unwrap();
        assert!(lire_zip(&faux).is_none());
        assert_eq!(sortie(|s| srv.bepinex_installer(s)).0, 1);
        assert!(!jeu.join("BepInEx").exists());
        std::fs::remove_dir_all(jeu.parent().unwrap()).ok();
    }

    #[test]
    fn manifeste_sain() {
        assert_eq!(manifeste().next().unwrap().1, "winhttp.dll");
        assert!(manifeste().count() > 200);
        for (h, c) in manifeste() {
            assert!(h.len() == 64 && !c.contains("..") && !c.starts_with('/') && !c.contains('\\'), "{c}");
        }
    }

    #[test]
    fn retrait_du_chargeur_seulement_s_il_est_a_nous_et_seul() {
        let (jeu, _) = banc("retrait");
        let b = jeu.join("BepInEx");
        copier_chargeur(&jeu, &[("winhttp.dll", b"x".to_vec()), ("BepInEx/core/a.dll", b"x".to_vec())]).unwrap();
        std::fs::create_dir_all(b.join("plugins")).unwrap();
        std::fs::create_dir_all(b.join("interop")).unwrap();
        std::fs::create_dir_all(b.join("StatsSaisons")).unwrap();
        std::fs::write(b.join("plugins/Autre.dll"), "x").unwrap();
        assert!(!retirer_chargeur(&jeu).unwrap());
        std::fs::remove_file(b.join("plugins/Autre.dll")).unwrap();
        assert!(retirer_chargeur(&jeu).unwrap());
        // fichier changé depuis : pas à nous, gardé ; stats copiées gardées
        assert!(jeu.join("winhttp.dll").is_file() && b.join("StatsSaisons").is_dir() && !b.join("interop").exists());
        assert!(!retirer_chargeur(&jeu).unwrap());
        std::fs::remove_dir_all(jeu.parent().unwrap()).ok();
    }
}
