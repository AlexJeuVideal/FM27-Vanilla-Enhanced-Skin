//! Réinstaller sans rien avoir changé : l'app reconnaît sa dernière installation complète et ne refait rien.
//!
//! `backups/derniere_installation.txt` = empreinte de TOUT ce qui décide du résultat (app, scripts et données du skin,
//! fonctions cochées, options, langue, couleurs, version de FM) et des fichiers du jeu tels qu'on les a laissés. Au
//! moindre doute (fichier illisible, absent, différent) : installation normale.

use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::Serveur;

const FICHIER: &str = "derniere_installation.txt";

/// Fichiers de `backups` qui changent sans rien changer à la pose. Tout autre fichier compte.
const SANS_EFFET: [&str; 8] = [
    FICHIER,
    "jeton.txt",
    "tache_en_cours.txt",
    "essai_ecriture.tmp",
    "versions_posees.json",
    "crc_catalogue.json",
    "jeu_mis_a_jour.txt",
    "autre_maj_acceptee.txt",
];

fn ajouter(h: &mut Sha256, nom: &str, contenu: &[u8]) {
    h.update((nom.len() as u64).to_le_bytes());
    h.update(nom);
    h.update((contenu.len() as u64).to_le_bytes());
    h.update(contenu);
}

fn liste(dossier: &Path) -> std::io::Result<Vec<(String, PathBuf)>> {
    let mut l = std::fs::read_dir(dossier)?
        .map(|e| e.map(|e| (e.file_name().to_string_lossy().into_owned(), e.path())))
        .collect::<std::io::Result<Vec<_>>>()?;
    l.sort();
    Ok(l)
}

/// Fichiers du skin (sans `outils/app` : la page et les exécutables ; celui qui tourne est compté à part).
fn dossier(h: &mut Sha256, d: &Path, rel: &str) -> std::io::Result<()> {
    for (nom, p) in liste(d)? {
        let rel = format!("{rel}/{nom}");
        if rel == "/app" || nom == "__pycache__" {
            continue;
        }
        if p.is_dir() {
            dossier(h, &p, &rel)?;
        } else {
            ajouter(h, &rel, &std::fs::read(&p)?);
        }
    }
    Ok(())
}

fn empreinte(skin: &Path, backups: &Path, aa: &Path, exe: &Path) -> std::io::Result<String> {
    let mut h = Sha256::new();
    ajouter(&mut h, "exe", &std::fs::read(exe)?);
    dossier(&mut h, &skin.join("outils"), "")?;
    for (nom, p) in liste(backups)? {
        if p.is_dir() || SANS_EFFET.contains(&nom.as_str()) {
            continue;
        }
        if nom.ends_with(".bundle") || nom.ends_with(".original") {
            // originaux : contenu déjà contrôlé par la sauvegarde, juste avant
            ajouter(&mut h, &nom, &std::fs::metadata(&p)?.len().to_le_bytes());
        } else {
            ajouter(&mut h, &nom, &std::fs::read(&p)?);
        }
    }
    let mut env: Vec<String> = std::env::vars_os()
        .map(|(k, v)| format!("{}={}", k.to_string_lossy(), v.to_string_lossy()))
        .filter(|l| l.starts_with("UIPICKER_") || l.starts_with("KINITO_"))
        .collect();
    env.sort();
    ajouter(&mut h, "env", env.join("\n").as_bytes());
    ajouter(&mut h, "jeu", aa.to_string_lossy().as_bytes());
    ajouter(&mut h, "version de FM", crate::installation::fm_version(aa).as_bytes());
    for nom in fm27_core::gardien::FICHIERS {
        ajouter(&mut h, nom, &std::fs::read(aa.join(nom))?);
    }
    // autres fichiers d'interface de FM, seulement lus par le skin
    for (nom, p) in liste(aa)?.into_iter().filter(|(n, _)| n.starts_with("ui-") && n.ends_with(".bundle")) {
        ajouter(&mut h, &nom, &std::fs::metadata(&p)?.len().to_le_bytes());
    }
    ajouter(&mut h, "mod des stats", &[u8::from(fm27_core::ecrans::mod_stats(aa))]);
    Ok(h.finalize().iter().map(|x| format!("{x:02x}")).collect())
}

impl Serveur {
    fn empreinte_installation(&self, aa: &Path) -> Option<String> {
        empreinte(&self.skin, &self.backups(), aa, &std::env::current_exe().ok()?).ok()
    }

    /// Le jeu est exactement comme l'a laissé la dernière installation complète, et rien n'a changé depuis.
    pub(crate) fn deja_pose(&self, aa: &Path) -> bool {
        let Ok(note) = std::fs::read_to_string(self.backups().join(FICHIER)) else { return false };
        self.empreinte_installation(aa).is_some_and(|e| e == note.trim())
    }

    /// Installation complète réussie : à reconnaître la prochaine fois.
    pub(crate) fn noter_pose(&self, aa: &Path) {
        if let Some(e) = self.empreinte_installation(aa) {
            let _ = std::fs::write(self.backups().join(FICHIER), e);
        }
    }

    pub(crate) fn oublier_pose(&self) {
        let _ = std::fs::remove_file(self.backups().join(FICHIER));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_entree_compte() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join(format!("deja-pose-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (skin, aa) = (base.join("skin"), base.join("aa/StandaloneWindows64"));
        let b = skin.join("backups");
        for d in [&skin.join("outils/commun"), &skin.join("outils/app"), &b, &aa] {
            std::fs::create_dir_all(d).unwrap();
        }
        let ecrire = |p: PathBuf, t: &str| std::fs::write(p, t).unwrap();
        let exe = base.join("exe");
        ecrire(exe.clone(), "app 1");
        ecrire(base.join("aa/catalog.hash"), "v1");
        ecrire(skin.join("outils/commun/x.py"), "1");
        ecrire(b.join("options.json"), "{}");
        ecrire(b.join("langue.txt"), "fr");
        for n in fm27_core::gardien::FICHIERS {
            ecrire(aa.join(n), "posé");
        }
        let cle = || empreinte(&skin, &b, &aa, &exe).ok();
        let mut avant = cle();
        assert!(avant.is_some());
        // sans effet sur la pose
        for p in [b.join("jeton.txt"), b.join("versions_posees.json"), b.join(FICHIER), skin.join("outils/app/page.html")] {
            ecrire(p, "autre");
            assert_eq!(cle(), avant);
        }
        // chaque changement donne une autre empreinte
        for (p, t) in [
            (exe.clone(), "app 2"),
            (base.join("aa/catalog.hash"), "v2"),
            (skin.join("outils/commun/x.py"), "2"),
            (b.join("options.json"), "{\"a\": 1}"),
            (b.join("langue.txt"), "en"),
            (b.join("moneyball.actif"), "{}"),
            (b.join("fichier_inconnu.txt"), "x"),
            (aa.join(fm27_core::gardien::FICHIERS[0]), "autre"),
            (aa.join("ui-autre.bundle"), "x"),
        ] {
            ecrire(p.clone(), t);
            let apres = cle();
            assert_ne!(apres, avant, "{}", p.display());
            avant = apres;
        }
        std::fs::remove_file(b.join("moneyball.actif")).unwrap();
        assert_ne!(cle(), avant);
        // fichier du jeu absent : pas d'empreinte, installation normale
        std::fs::remove_file(aa.join(fm27_core::gardien::FICHIERS[1])).unwrap();
        assert!(cle().is_none());
        std::fs::remove_dir_all(&base).ok();
    }
}
