//! Atelier : un bundle ouvert, ses objets nommés, les modèles lus et réécrits, la sauvegarde.
//!
//! Port du socle de `notes_au_lieu_des_libelles.py` (`env_of`, `_ecrits`, objets et modèles) sur le chargeur
//! natif : on lit un objet, on le modifie en `Value`, on l'enregistre, puis on sauve le bundle.

use std::collections::HashMap;
use std::path::Path;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use crate::bundle::Bundle;
use crate::typetree::{Cfg, Error, Result, peek_name, write_value};
use crate::typetree::Reader;
use crate::value::Value;

/// Identifiants de classes Unity utiles (les outils cherchent surtout `MonoBehaviour` et `TextAsset`).
pub fn classe(id: i32) -> &'static str {
    match id {
        1 => "GameObject",
        21 => "Material",
        28 => "Texture2D",
        49 => "TextAsset",
        114 => "MonoBehaviour",
        128 => "Font",
        142 => "AssetBundle",
        213 => "Sprite",
        _ => "?",
    }
}

/// Bundle lu pendant une tâche : relu tel quel, il est repris sans le décompresser ni l'analyser de nouveau.
struct Lu {
    brut: Vec<u8>,
    bundle: Bundle,
    index: HashMap<i64, (usize, usize)>,
    noms: Arc<OnceLock<Vec<(i64, String)>>>,
}

/// `None` : pas de tâche en cours, rien n'est gardé.
static LUS: Mutex<Option<HashMap<PathBuf, Lu>>> = Mutex::new(None);

/// Plus gros fichier gardé (les fonds d'écran font 30 à 60 Mo et ne servent qu'au thème).
const LU_MAX: usize = 25 << 20;

/// Garde les bundles lus en mémoire jusqu'à la fin de la tâche.
pub struct GardeLus(());

pub fn garder_lus() -> GardeLus {
    *LUS.lock().unwrap_or_else(|e| e.into_inner()) = Some(HashMap::new());
    GardeLus(())
}

impl Drop for GardeLus {
    fn drop(&mut self) {
        *LUS.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

pub struct Atelier {
    pub bundle: Bundle,
    /// modèles modifiés, pas encore écrits dans le bundle
    ecrits: HashMap<i64, Value>,
    index: HashMap<i64, (usize, usize)>,
    noms_cache: Arc<OnceLock<Vec<(i64, String)>>>,
    /// vrai dès qu'un objet a été posé depuis la lecture
    pub modifie: bool,
}

impl Atelier {
    pub fn ouvrir(chemin: &Path) -> Result<Atelier> {
        let brut = std::fs::read(chemin)
            .map_err(|e| Error(format!("bundle illisible {} : {e}", chemin.display())))?;
        // le fichier est toujours relu et comparé en entier : jamais une ancienne version
        if let Some(lu) = LUS.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|l| l.get(chemin)) {
            if lu.brut == brut {
                return Ok(Atelier {
                    bundle: lu.bundle.clone(),
                    ecrits: HashMap::new(),
                    index: lu.index.clone(),
                    noms_cache: lu.noms.clone(),
                    modifie: false,
                });
            }
        }
        let a = Atelier::depuis_bytes(&brut)?;
        if brut.len() <= LU_MAX {
            if let Some(l) = LUS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                let lu = Lu { brut, bundle: a.bundle.clone(), index: a.index.clone(), noms: a.noms_cache.clone() };
                l.insert(chemin.to_path_buf(), lu);
            }
        }
        Ok(a)
    }

    pub fn depuis_bytes(brut: &[u8]) -> Result<Atelier> {
        let bundle = Bundle::parse(brut)?;
        let mut index = HashMap::new();
        for (ni, n) in bundle.nodes.iter().enumerate() {
            if let Some(sf) = &n.sf {
                for (oi, o) in sf.objects.iter().enumerate() {
                    index.insert(o.path_id, (ni, oi));
                }
            }
        }
        Ok(Atelier { bundle, ecrits: HashMap::new(), index, noms_cache: Arc::default(), modifie: false })
    }

    pub fn paths(&self) -> Vec<i64> {
        let mut v: Vec<i64> = self.index.keys().copied().collect();
        v.sort_unstable();
        v
    }

    /// Objets dans l'ordre des fichiers sérialisés (ordre de `env.objects` d'UnityPy).
    pub fn paths_ordre(&self) -> Vec<i64> {
        let mut v = Vec::with_capacity(self.index.len());
        for n in &self.bundle.nodes {
            if let Some(sf) = &n.sf {
                v.extend(sf.objects.iter().map(|o| o.path_id));
            }
        }
        v
    }

    /// Octets bruts d'un objet tels que lus (sans les modifications en attente).
    pub fn brut(&self, path_id: i64) -> Option<&[u8]> {
        let (ni, oi) = *self.index.get(&path_id)?;
        self.bundle.nodes[ni].sf.as_ref()?.octets(oi)
    }

    /// Octets qu'aurait l'objet avec cette valeur (même arbre de types, mêmes types référencés).
    pub fn octets_pour(&self, path_id: i64, valeur: &Value) -> Result<Vec<u8>> {
        let (ni, oi) = *self
            .index
            .get(&path_id)
            .ok_or_else(|| Error(format!("objet {path_id} absent")))?;
        let sf = self.bundle.nodes[ni]
            .sf
            .as_ref()
            .ok_or_else(|| Error("nœud sans fichier sérialisé".into()))?;
        let noeud = sf
            .node_de(oi)
            .ok_or_else(|| Error("pas d'arbre de types".into()))?;
        let refs = sf.refs();
        let mut cfg = Cfg { refs: &refs, has_registry: false };
        let mut w = Vec::new();
        write_value(valeur, noeud, &mut w, &mut cfg)?;
        Ok(w)
    }

    pub fn objets(&self) -> usize {
        self.index.len()
    }

    pub fn classe_de(&self, path_id: i64) -> Option<i32> {
        let (ni, oi) = *self.index.get(&path_id)?;
        Some(self.bundle.nodes[ni].sf.as_ref()?.objects[oi].class_id)
    }

    /// Lit un objet, ou rend la version modifiée en attente.
    pub fn lire(&self, path_id: i64) -> Result<Value> {
        if let Some(v) = self.ecrits.get(&path_id) {
            return Ok(v.clone());
        }
        let (ni, oi) = *self
            .index
            .get(&path_id)
            .ok_or_else(|| Error(format!("objet {path_id} absent du bundle")))?;
        self.bundle.nodes[ni]
            .sf
            .as_ref()
            .ok_or_else(|| Error("nœud sans fichier sérialisé".into()))?
            .lire(oi)
    }

    /// Copie les types référencés (`ref_types`) utilisés dans `tt` et absents du fichier sérialisé de `path_id`,
    /// depuis les bundles `donneurs` (`elements.types_ref_manquants`).
    pub fn types_ref_manquants(&mut self, path_id: i64, tt: &Value, donneurs: &[&Atelier]) -> Vec<String> {
        let Some(&(ni, _)) = self.index.get(&path_id) else { return vec![] };
        let Some(sf) = self.bundle.nodes[ni].sf.as_mut() else { return vec![] };
        let mut connus: std::collections::HashSet<(String, String, String)> = sf
            .ref_types
            .iter()
            .filter_map(|r| r.ref_names.clone())
            .collect();
        let mut ajoutes = Vec::new();
        for ref_ in tt
            .get("references")
            .and_then(|r| r.get("RefIds"))
            .and_then(Value::as_list)
            .unwrap_or(&[])
        {
            let Some(ty) = ref_.get("type") else { continue };
            let c = ty.get("class").and_then(Value::as_str).unwrap_or("");
            let ns = ty.get("ns").and_then(Value::as_str).unwrap_or("");
            let asm = ty.get("asm").and_then(Value::as_str).unwrap_or("");
            if c.is_empty() {
                continue;
            }
            let cle = (c.to_string(), ns.to_string(), asm.to_string());
            if connus.contains(&cle) {
                continue;
            }
            let mut donneur = None;
            for d in donneurs {
                for n in &d.bundle.nodes {
                    if let Some(dsf) = &n.sf {
                        for r in &dsf.ref_types {
                            if r.ref_names.as_ref() == Some(&cle) {
                                donneur = Some(r.clone());
                            }
                        }
                    }
                }
            }
            if let Some(d) = donneur {
                sf.ref_types.push(d);
                connus.insert(cle);
                ajoutes.push(c.to_string());
            }
        }
        if !ajoutes.is_empty() {
            self.modifie = true;
        }
        ajoutes
    }

    /// Garde une version modifiée (écrite seulement au `enregistrer`).
    pub fn poser(&mut self, path_id: i64, valeur: Value) {
        self.ecrits.insert(path_id, valeur);
        self.modifie = true;
    }

    /// Nouvel objet, à remplir par `poser`, dans le fichier de l'objet `voisin` ; `ty` = type d'un objet pareil du jeu.
    pub fn ajouter(&mut self, path_id: i64, voisin: i64, ty: &crate::bundle::SType) -> Result<()> {
        let absent = || Error(format!("objet {voisin} absent"));
        let ni = self.index.get(&voisin).ok_or_else(absent)?.0;
        let sf = self.bundle.nodes[ni].sf.as_mut().ok_or_else(absent)?;
        let type_id = sf.types.iter().position(|t| t.class_id == ty.class_id).unwrap_or_else(|| {
            sf.types.push(ty.clone());
            sf.types.len() - 1
        });
        sf.objects.push(crate::bundle::Objet { path_id, start: 0, size: 0, type_id: type_id as i32, class_id: ty.class_id });
        self.index.insert(path_id, (ni, sf.objects.len() - 1));
        self.noms_cache = Arc::default(); // celui d'avant est partagé avec les bundles gardés en mémoire
        self.modifie = true;
        Ok(())
    }

    /// Enlève un objet ajouté par `ajouter`, et son type s'il ne sert plus.
    pub fn enlever(&mut self, path_id: i64) {
        let Some((ni, oi)) = self.index.remove(&path_id) else { return };
        self.ecrits.remove(&path_id);
        let Some(sf) = self.bundle.nodes[ni].sf.as_mut() else { return };
        let o = sf.objects.remove(oi);
        sf.edits = std::mem::take(&mut sf.edits).into_iter().filter(|e| e.0 != oi).map(|(i, v)| (i - usize::from(i > oi), v)).collect();
        if o.type_id as usize == sf.types.len() - 1 && sf.objects.iter().all(|x| x.type_id != o.type_id) {
            sf.types.pop();
        }
        self.index.values_mut().filter(|x| x.0 == ni && x.1 > oi).for_each(|x| x.1 -= 1);
        self.noms_cache = Arc::default();
        self.modifie = true;
    }

    /// Type du premier objet de la classe Unity `class_id`, et cet objet.
    pub fn exemple(&self, class_id: i32) -> Option<(&crate::bundle::SType, i64)> {
        self.bundle.nodes.iter().filter_map(|n| n.sf.as_ref()).find_map(|sf| {
            let o = sf.objects.iter().find(|o| o.class_id == class_id)?;
            Some((sf.types.get(o.type_id as usize)?, o.path_id))
        })
    }

    /// Nom des objets (`m_Name` / `name`), sans lire tout l'objet.
    pub fn noms(&self) -> Vec<(i64, String)> {
        self.noms_lus().to_vec()
    }

    /// `noms` sans copie (recherche d'un modèle).
    pub fn noms_lus(&self) -> &[(i64, String)] {
        self.noms_cache
            .get_or_init(|| {
                let mut out = Vec::with_capacity(self.index.len());
                let refs_par_noeud: Vec<Option<_>> = self.bundle.nodes.iter().map(|n| n.sf.as_ref().map(|sf| sf.refs())).collect();
                for (path_id, (ni, oi)) in &self.index {
                    let (Some(sf), Some(refs)) = (self.bundle.nodes[*ni].sf.as_ref(), refs_par_noeud[*ni].as_ref()) else {
                        continue;
                    };
                    let (Some(noeud), Some(brut)) = (sf.node_de(*oi), sf.octets(*oi)) else {
                        continue;
                    };
                    let mut cfg = Cfg { refs, has_registry: false };
                    let mut r = Reader::new(brut);
                    let nom = match peek_name(&mut r, noeud, &mut cfg) {
                        Ok(Some(v)) => v.as_str().unwrap_or("").to_string(),
                        _ => String::new(),
                    };
                    out.push((*path_id, nom));
                }
                out.sort_by_key(|(p, _)| *p);
                out
            })
    }

    pub fn par_nom(&self, nom: &str) -> Option<i64> {
        self.noms_lus().iter().find(|(_, n)| n == nom).map(|(p, _)| *p)
    }

    /// Modèles d'écran (objets qui portent un document `references` + `m_VisualTree`).
    pub fn modeles(&self) -> Vec<(i64, String)> {
        let mut out = Vec::new();
        for (path_id, nom) in self.noms() {
            if self
                .lire(path_id)
                .map(|v| v.get("references").is_some() && v.get("m_VisualTree").is_some())
                .unwrap_or(false)
            {
                out.push((path_id, nom));
            }
        }
        out
    }

    /// Écrit les objets modifiés dans leur fichier sérialisé (sans sauver le bundle).
    pub fn enregistrer(&mut self) -> Result<usize> {
        let mut n = 0;
        for (path_id, valeur) in &self.ecrits {
            let (ni, oi) = *self
                .index
                .get(path_id)
                .ok_or_else(|| Error(format!("objet {path_id} absent")))?;
            let sf = self.bundle.nodes[ni]
                .sf
                .as_mut()
                .ok_or_else(|| Error("nœud sans fichier sérialisé".into()))?;
            let noeud = sf
                .node_de(oi)
                .ok_or_else(|| Error("pas d'arbre de types".into()))?
                .clone();
            let refs = sf.refs();
            let mut cfg = Cfg { refs: &refs, has_registry: false };
            let mut w = Vec::new();
            write_value(valeur, &noeud, &mut w, &mut cfg)?;
            sf.editer(oi, w);
            n += 1;
        }
        self.ecrits.clear();
        Ok(n)
    }

    pub fn sauver(&self, data_flag: u32, block_flag: u32) -> Result<Vec<u8>> {
        self.bundle.save(data_flag, block_flag)
    }

    /// Enregistre les objets modifiés puis écrit le bundle via le gardien (original sauvegardé).
    pub fn sauver_dans(&mut self, chemin: &std::path::Path, gardien: &crate::gardien::Gardien) -> Result<bool> {
        if !self.modifie {
            return Ok(false);
        }
        self.enregistrer()?;
        let octets = self.sauver(self.bundle.dataflags, self.bundle.block_flags)?;
        gardien.write_bundle(chemin, &octets)?;
        self.modifie = false;
        Ok(true)
    }
}
