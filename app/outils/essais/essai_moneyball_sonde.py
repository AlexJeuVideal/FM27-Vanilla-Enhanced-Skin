"""ESSAI (sonde du mode Moneyball).

v1 / v2 (2026-12-09) : radar par poste du rapport du préparateur (CoachReportBlock_*). v1 VUE : rien. Abandonné pour
la liste « Choisir visuels » de Prestation > Données de la prestation.
v3 VUE : « Cat : n / n » par catégorie (DataHubCheckBoxDropdownRow) -> nom traduit, VisualisationCategory vide.

v4 : sous CHAQUE radar de la liste (modèle d'élément DataHubPlayerCheckBoxGroupItemTemplate, paramètre
datahubvisualisation ; FM y remappe data = datahubvisualisation.ObservationData, pinDataName = data.GraphType),
une « échelle » de SIVisible « chemin == k » (BindIntToVisible d52cf0b2, op 2) qui n'affiche QUE le numéro k égal à
la valeur entière du champ :
  VC  datahubvisualisation.VisualisationCategory     0..15  (KeyFindingsRow : 3 = POLYGON / SPIDERCHART)
  SC  datahubvisualisation.VisualisationSubCategory  0..63
  AP  datahubvisualisation.AnalysisPointCategory     0..31
  GT  datahubvisualisation.ObservationData.GraphType 0..99  (texte = nom traduit du radar ; entier ou chaîne ?)
Un numéro par ligne = identifiant indépendant de la langue ; ligne vide = champ non entier ou hors plage.
Textes en français seulement (essai). v1 / v3 retirées au passage.
Menu Outils FM.bat (jeu fermé) : 124 ; retiré par 105 / choix 1.
Usage : essai_moneyball_sonde.py appliquer [--dry-run] | retirer [--dry-run]
"""
import copy
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "commun"))
import chemins  # noqa: E402,F401  (dossiers des catégories : les scripts s'importent entre eux)
import notes_au_lieu_des_libelles as nb  # noqa: E402
import feliciter_coches as fc  # noqa: E402  (ouvrir, enregistrer)
from elements import first, typ, src_tree, copy_usings  # noqa: E402
from notes_installations import visible_model, new_visible, equal_binding  # noqa: E402

ITEM = "DataHubPlayerCheckBoxGroupItemTemplate"
ANCIENS = ["CoachReportBlock_8x10", "CoachReportBlock_12x7", "CoachReportBlock_16x7", "CoachReportBlock_20x9",
           "DataHubCheckBoxDropdownRow"]          # v1 / v3
SOURCE = "CoachReportBlock_8x10"                   # texte + boîte modèles (même bundle)
VERSION = 4
NOM = "UIPickerEssaiMoneyball"
CLASSE = f"uipicker-essai-moneyball-v{VERSION}"
ECHELLES = [("VC", "datahubvisualisation.VisualisationCategory", 16),
            ("SC", "datahubvisualisation.VisualisationSubCategory", 64),
            ("AP", "datahubvisualisation.AnalysisPointCategory", 32),
            ("GT", "datahubvisualisation.ObservationData.GraphType", 100)]


def retirer_ecran(t):
    old = [r for r in t.walk() if t.name(r).startswith(NOM)]
    dedans = {k for r in old for k in t.walk(r) if k != r}
    for r in old:
        if r not in dedans:
            t.remove(r)
    return bool(old)


def texte(t, model, parent, s, libelle):
    tx = t.clone(model, parent, src=s)
    sd = t.sd(tx)
    sd["name"] = ""
    sd["TextBinding"] = copy.deepcopy(sd["TextBinding"])
    sd["TextBinding"]["m_kind"] = 0
    sd["TextBinding"]["m_direct"]["Path"]["m_path"] = ""
    sd["TextBinding_UxmlAttributeFlags"] = 1
    sd["text"], sd["text_UxmlAttributeFlags"] = libelle, 1
    sd["DebugDisplay"] = libelle
    t.elem(tx)["m_Classes"] = ["body-xs-regular"]
    return tx


def construire(t):
    if any(CLASSE in (t.elem(r).get("m_Classes") or []) for r in t.walk() if t.name(r).startswith(NOM)):
        return []
    retirer_ecran(t)
    inst = first(t, lambda r: t.elem(r).get("m_TemplateAlias") == "DataHubDynamicCheckBoxGroup")
    s = src_tree(SOURCE)
    model = s and first(s, lambda r: typ(s, r).endswith("SIText") and isinstance(s.sd(r).get("TextBinding"), dict)
                        and not s.children(r))
    boite_src = s and first(s, lambda r: typ(s, r) == "UnityEngine.UIElements.VisualElement"
                            and not s.elem(r).get("m_TemplateAlias") and not s.children(r)
                            and s.elem(r).get("m_SerializedData"))
    sv, vis = visible_model()
    if inst is None or model is None or boite_src is None or vis is None:
        return ["case à cocher, texte, boîte ou SIVisible modèle introuvable"]
    parent = t.parent[inst]
    boite = t.clone(boite_src, parent, t.children(parent).index(inst) + 1, src=s)
    t.sd(boite)["name"] = NOM
    t.elem(boite)["m_Classes"] = [CLASSE]
    for court, chemin, n in ECHELLES:
        ligne = t.clone(boite_src, boite, src=s)
        t.sd(ligne)["name"] = NOM + "Ligne"
        t.elem(ligne)["m_Classes"] = ["row-direction-normal"]
        texte(t, model, ligne, s, court + "=")
        for k in range(n):
            v = new_visible(t, sv, vis, ligne, len(t.children(ligne)), NOM + "Val",
                            equal_binding(sv.sd(vis)["Binding"], chemin, k))
            texte(t, model, v, s, f"{k} ")
    for r in t.walk(boite):
        t.elem(r)["m_RuleIndex"] = -1
    copy_usings(t, s, model)
    return [f"sonde v4 posée sous chaque radar ({sum(n for _, _, n in ECHELLES)} SIVisible)"]


def appliquer():
    out = []
    for modele in ANCIENS + [ITEM]:
        o = fc.ouvrir(modele)
        if o is None:
            out.append(f"{modele} introuvable")
            continue
        if modele == ITEM:
            m = construire(o[3])
        else:
            m = ["ancienne sonde retirée"] if retirer_ecran(o[3]) else []
        if m and not any("introuvable" in x for x in m):
            fc.enregistrer(*o)
        out += [f"{modele} : {x}" for x in m]
    if out:
        nb.save_all()
    return out


def retirer():
    out = []
    for modele in ANCIENS + [ITEM]:
        o = fc.ouvrir(modele)
        if o and retirer_ecran(o[3]):
            fc.enregistrer(*o)
            out.append(f"{modele} : sonde Moneyball retirée")
    if out:
        nb.save_all()
    return out


def main(argv):
    if "--dry-run" in argv:
        nb.DRY_RUN = True
    argv = [a for a in argv if a != "--dry-run"]
    fn = {"appliquer": appliquer, "retirer": retirer}.get(argv[0] if argv else "")
    if fn is None:
        sys.exit(__doc__)
    print("\n".join(fn()) or "rien à faire")


if __name__ == "__main__":
    main(sys.argv[1:])
