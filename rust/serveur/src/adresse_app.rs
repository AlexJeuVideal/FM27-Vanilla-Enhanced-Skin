//! `fm27skin://` : l'adresse qu'ouvre « Quitter et mettre à jour » au menu principal de FM (`popup_maj`), rendue à l'app
//! par Windows (registre de l'utilisateur, HKCU). Posée tant que la fonction est activée, ôtée avec elle ; le Setup
//! l'ôte aussi en désinstallant l'app (`Setup.cs`).

use crate::Serveur;

/// Par l'explorateur : l'app n'est pas un enfant de FM, sinon Steam croirait FM encore ouvert. L'adresse reçue n'est
/// jamais transmise (pas de %1) : une page web ne peut rien faire de plus qu'ouvrir l'app.
#[cfg(any(windows, test))]
fn commande(windows: &str, exe: &str) -> String {
    format!("\"{windows}\\explorer.exe\" \"{exe}\"")
}

#[cfg(windows)]
fn reg(args: &[&str]) -> Option<String> {
    let o = crate::systeme::commande("reg").args(args).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

#[cfg(windows)]
fn accorder(cle: &str, voulue: &str, poser: bool) {
    let ouvrir = format!("{cle}\\shell\\open\\command");
    // cherchée par reg lui-même : sa sortie abîme les accents
    let la = reg(&["query", &ouvrir, "/f", voulue, "/d", "/e"]).is_some();
    if poser && !la {
        reg(&["add", cle, "/ve", "/d", "URL:FM27 Vanilla Enhanced Skin", "/f"]);
        reg(&["add", cle, "/v", "URL Protocol", "/d", "", "/f"]);
        reg(&["add", &ouvrir, "/ve", "/d", voulue, "/f"]);
    } else if !poser && la {
        reg(&["delete", cle, "/f"]); // la nôtre seulement : une autre installation du skin garde la sienne
    }
}

impl Serveur {
    /// Adresse d'accord avec la fonction. Jamais au banc (`--jeu`) ni sans l'app installée.
    pub(crate) fn adresse_app(&self) {
        #[cfg(windows)]
        {
            let exe = self.skin.join("outils").join("app").join(crate::maj::NOM_APP);
            let Ok(windows) = std::env::var("SystemRoot") else { return };
            if self.jeu.is_some() || !exe.is_file() {
                return;
            }
            let cle = format!("HKCU\\Software\\Classes\\{}", fm27_core::popup_maj::SCHEMA);
            accorder(&cle, &commande(&windows, &exe.to_string_lossy()), self.actif(fm27_core::popup_maj::NOM));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Registre de l'utilisateur, sous un nom de banc effacé à la fin.
    #[cfg(windows)]
    #[test]
    fn posee_puis_otee() {
        let cle = "HKCU\\Software\\Classes\\fm27skin-banc";
        let ouvrir = format!("{cle}\\shell\\open\\command");
        let (nous, autre) = (commande("C:\\Windows", "D:\\Jérôme\\le skin\\app.exe"), commande("C:\\Windows", "D:\\autre\\app.exe"));
        accorder(cle, &nous, true);
        assert!(reg(&["query", &ouvrir, "/f", &nous, "/d", "/e"]).is_some());
        assert!(reg(&["query", &ouvrir, "/f", &autre, "/d", "/e"]).is_none());
        assert!(reg(&["query", cle, "/v", "URL Protocol"]).is_some());
        accorder(cle, &autre, false);
        assert!(reg(&["query", cle]).is_some(), "celle d'une autre installation reste");
        accorder(cle, &nous, false);
        assert!(reg(&["query", cle]).is_none());
    }
}
