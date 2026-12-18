"""Entraînement : camembert de compréhension tactique par séance (2026-12-17, essai_comprehension_seances v11 validé).

Le camembert de compréhension tactique ACTUELLE de l'équipe (le même que l'écran Efficacité tactique, avec son
infobulle) au bout à droite de chaque séance tactique :
- liste des séances (onglet Compréhension tactique ; aussi dans la fenêtre du calendrier) : TrainingCategoryRadioButton ;
- blocs de Nouveau programme : Training_TrainingSession_Any_Flex_Edit_Custom ;
- option comprehension_seances_vue = oui (pas de base : chargement plus long) : cases de la Vue d'ensemble
  (Training_TrainingSession_Any_MaxRes / StandardRes / Flex, réécrites par Kinito echange_seances : SUIVANTS).
Donnée : relais `team` = human.team (BindingRemapper typé Team) > relais de la tuile TacticalEffectivenessTile_4x4
recopié > WrappedObjectList (copie de TrainingSessionDetails #tactical-focus-list) sur
effectiveness.TacticalUnderstanding.TacticalAreasKeyFactors ; cellule = modèle libre PlayerFitnessCell réécrit (copie
de TacticalEffectivenessKeyFactorCell) qui ne garde que le domaine de la séance (item.PropertyValue ou
event.SessionType == n, puis factor.Type == n + 13).

Usage (jeu fermé) : comprehension_seances.py appliquer [--dry-run] | retirer [--dry-run] | etat | si-actif
"""
import copy
import json
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "commun"))
import chemins  # noqa: E402,F401
import notes_au_lieu_des_libelles as nb  # noqa: E402
import sauvegarde_originaux as backup  # noqa: E402
import options  # noqa: E402
import feliciter_coches as fc  # noqa: E402
from arbre import Tree  # noqa: E402
from elements import copy_usings  # noqa: E402
import moteur_graphes as mg  # noqa: E402
from notes_installations import decode_args, encode_args, _enc_varint, \
    visible_model, new_visible, equal_binding  # noqa: E402

MODELE = "TrainingCategoryRadioButton"
SOURCE_RELAIS = "TacticalEffectivenessUnderstandingBreakdown"   # a un BindingRemapper typé Team
SOURCE_TUILE = "TacticalEffectivenessTile_4x4"   # tactic:team.Tactic:Tactic, effectiveness…
SOURCE_LISTE = "TrainingSessionDetails"         # WrappedObjectList #tactical-focus-list
CELLULE_LIBRE = "PlayerFitnessCell"   # modèle libre (cité par aucun bundle ni script, vérifié le 2026-12-17)
GUID_CELLULE = "b6f948e6e6a405b4aa10b011b821c0c4"   # son GUID (m_Container)
LISTE_DOMAINES = "effectiveness.TacticalUnderstanding.TacticalAreasKeyFactors"
MODELE_PLANNING = "Training_TrainingSession_Any_Flex_Edit_Custom"   # Nouveau programme
MODELES_VUE = ["Training_TrainingSession_Any_MaxRes", "Training_TrainingSession_Any_StandardRes",
               "Training_TrainingSession_Any_Flex"]   # Vue d'ensemble (option)
MODELES_ESSAI = ["Training_TrainingSession_Any_Flex_Edit_Session"]   # sondes v8 / v9 de l'essai
VERSION = 2   # v1 = essai v11 ; v2 : cases de la Vue d'ensemble sans relais `team` (elles reçoivent l'équipe affichée)
PREFIXE = "UIPickerComprehension"
PREFIXES = (PREFIXE, "UIPickerEssaiComprehension")   # essai : remplacé
NOM = f"{PREFIXE}-v{VERSION}"
CLASSE = f"uipicker-comprehension-v{VERSION}"
TYPE_EQUIPE = 1145176088
CATEGORIE_TACTIQUE = 0   # trainingsessioncategory de l'onglet Compréhension tactique
OPTION = "comprehension_seances_vue"
MARKER = os.path.join(backup.BACKUP_DIR, "comprehension_seances.actif")


def avec_vue():
    return options.get(OPTION) == "oui"


def nos_elements(t):
    return [r for r in t.walk() if t.name(r).startswith(PREFIXES)]


def hauts(t):
    return [r for r in nos_elements(t)
            if t.parent.get(r) is None or not t.name(t.parent[r]).startswith(PREFIXES)]


def texte_fm(t):
    """le SIText du nom de la séance (item.DisplayValue)"""
    return next((r for r in t.walk() if (t.elem(r).get("m_FullTypeName") or "").endswith("SIText")
                 and t.binding(r, "TextBinding") == "item.DisplayValue" and not t.name(r).startswith(PREFIXES)),
                None)


def marquer(t, r, nom, classes=()):
    t.sd(r)["name"] = nom
    t.elem(r)["m_Classes"] = [c for c in (t.elem(r).get("m_Classes") or []) if not c.startswith("uipicker-")] \
        + list(classes) + [CLASSE]


def relais_source():
    _, _, tt = nb.find_vta(SOURCE_RELAIS)
    if tt is None:
        return None, None
    s = Tree(tt)
    r = next((r for r in s.walk() if (s.elem(r).get("m_FullTypeName") or "").endswith("BindingRemapper")
              and any(m.get("type", {}).get("id") == TYPE_EQUIPE for m in s.sd(r).get("Mappings") or [])), None)
    return s, r


def relais(t, s, rs, parent, index, nom, de, vers, typ):
    r = t.clone(rs, parent, index, src=s)
    for c in list(t.children(r)):
        t.remove(c)
    m = dict(t.sd(r)["Mappings"][0])
    m.update({"from": de, "to": {"m_path": vers}, "type": {"id": typ}})
    t.sd(r)["Mappings"] = [m]
    t.elem(r)["m_Classes"] = []
    t.elem(r)["m_RuleIndex"] = -1
    marquer(t, r, nom, ["row-direction-normal"])
    return r


def mappings_tuile():
    _, _, tt = nb.find_vta(SOURCE_TUILE)
    if tt is None:
        return None
    for x in tt["references"]["RefIds"]:
        if (x.get("type") or {}).get("class", "").startswith("BindingRemapperComponent"):
            ms = (x.get("data") or {}).get("Mappings") or []
            if any(m["from"] == "tactic" for m in ms):
                return ms
    return None


def relais_tuile(t, s, rs, parent, nom, index=None):
    ms = mappings_tuile()
    if not ms:
        return None
    r = relais(t, s, rs, parent, index, nom, "x", "x", 0)
    t.sd(r)["Mappings"] = [dict(m) for m in ms]
    return r


def liste_camemberts(t, parent, nom):
    _, _, tt = nb.find_vta(SOURCE_LISTE)
    if tt is None:
        return None
    s = Tree(tt)
    rs = next((r for r in s.walk() if s.name(r) == "tactical-focus-list"), None)
    if rs is None:
        return None
    r = t.clone(rs, parent, None, src=s)
    for c in list(t.children(r)):
        t.remove(c)
    sd = t.sd(r)
    vf = copy.deepcopy(sd["VisualFuncBinding"])
    args = decode_args(vf["m_inputs"]["m_variable"]["m_argumentBytes"])
    for a in args:
        if a[0].startswith(b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]"):
            p = LISTE_DOMAINES.encode()
            a[1] = b"\x01" + _enc_varint(len(p)) + p
    vf["m_inputs"]["m_variable"]["m_argumentBytes"] = encode_args(args)
    sd["VisualFuncBinding"] = vf
    sd["ItemTemplate"] = dict(sd["ItemTemplate"], m_AssetGUID=GUID_CELLULE)
    sd["ItemParamName"] = "factor"
    t.elem(r)["m_RuleIndex"] = -1
    t.elem(r)["m_Classes"] = []
    marquer(t, r, nom, ["row-direction-normal"])
    return r


def cellule():
    """réécrit le modèle libre CELLULE_LIBRE : camembert + infobulle de FM, seulement pour le domaine de la séance"""
    oc = fc.ouvrir(CELLULE_LIBRE)
    _, _, tk = nb.find_vta("TacticalEffectivenessKeyFactorCell")
    if oc is None or tk is None:
        return f"{CELLULE_LIBRE} / TacticalEffectivenessKeyFactorCell introuvable"
    t, k = oc[3], Tree(tk)
    if any(t.name(r).startswith(NOM) for r in t.walk()):
        return None
    racine = t.tt["m_VisualTree"]["rid"]
    for c in list(t.children(racine)):
        t.remove(c)
    kr = k.children(k.tt["m_VisualTree"]["rid"])[0]
    r = t.clone(kr, racine, None, src=k)
    copy_usings(t, k, kr)
    for x in t.walk(r):
        if "m_RuleIndex" in t.elem(x):
            t.elem(x)["m_RuleIndex"] = -1
    t.sd(r)["name"] = f"{NOM}-cellule"
    for x in t.tt["references"]["RefIds"]:   # paramètres « item » (liste) / « event » (blocs), facultatifs
        if (x.get("type") or {}).get("class", "").startswith("BindingExpectComponent") and x["rid"] in \
                {c["rid"] for c in t.sd(r).get("m_components") or []}:
            ps = x["data"]["Parameters"]
            for nom_p in ("item", "event"):
                if not any(p["name"] == nom_p for p in ps):
                    p = copy.deepcopy(ps[-1])
                    p.update({"name": nom_p, "type": {"id": 0}, "isOptional": 1})
                    p["defaultValue"] = {"m_kind": 1, "Path": {"m_path": "const.NullRef"},
                                         "m_scopeValue": {"m_serializedData": ""}}
                    ps.append(p)
    sv, vis = visible_model()
    if vis is None:
        return "SIVisible (BindIntToVisible) de FM introuvable"
    modele = sv.sd(vis)["Binding"]
    debut = next((i for i, c in enumerate(t.children(r))
                  if (t.refs[c].get("type") or {}).get("class") != "UxmlObjectAsset"), len(t.children(r)))
    contenu = t.children(r)[debut:]
    t.elem(r)["m_Classes"] = list(t.elem(r).get("m_Classes") or []) + ["justify-content-center"]
    # séance n (item.PropertyValue / event.SessionType 0..7) = domaine factor.Type n + 13 ; SIVisible imbriqués
    for chemin, quoi in (("item.PropertyValue", "ligne"), ("event.SessionType", "bloc")):
        for n in range(8):
            v1 = new_visible(t, sv, vis, r, None, f"{NOM}-{quoi}-{n}", equal_binding(modele, chemin, n),
                             ["justify-content-center"])
            v2 = new_visible(t, sv, vis, v1, 0, f"{NOM}-domaine-{n + 13}",
                             equal_binding(modele, "factor.Type", n + 13), ["justify-content-center"])
            for c in contenu:
                t.clone(c, v2, None)
    for c in contenu:
        t.remove(c)
    fc.enregistrer(*oc)
    return None


def retirer_cellule():
    oc = fc.ouvrir(CELLULE_LIBRE)
    if oc is None or not nos_elements(oc[3]):
        return None
    orig = mg.original(oc[0], oc[1])
    if orig is None:
        return f"{CELLULE_LIBRE} : pas d'original, laissé tel quel"
    oc[1].save_typetree(orig)
    nb._dirty.add(oc[0])
    return f"{CELLULE_LIBRE} : modèle d'origine remis"


def retirer_bloc(modele):
    o = fc.ouvrir(modele)
    if o is None:
        return None
    t = o[3]
    rs = hauts(t)
    for r in rs:
        t.remove(r)
    if not rs:
        return None
    fc.enregistrer(*o)
    return f"{modele} : camembert retiré"


def bloc_camembert(modele, relais_equipe=True):
    """camembert de la séance au bout à droite du bloc (après #Name). Retourne un message
    relais_equipe : `team` = human.team ; non = l'équipe que la case reçoit (sinon entraînements de l'équipe première
    partout)"""
    o = fc.ouvrir(modele)
    if o is None:
        return f"{modele} introuvable"
    t = o[3]
    if any(t.name(r).startswith(NOM) for r in t.walk()):
        return f"{modele} : déjà appliqué"
    for r in hauts(t):
        t.remove(r)
    nom = next((r for r in t.walk() if t.name(r) == "Name"), None)
    s, rs = relais_source()
    if nom is None or rs is None:
        return f"{modele} : #Name ou relais introuvable"
    ligne = t.parent[nom]
    i = t.children(ligne).index(nom) + 1
    boites = []
    if relais_equipe:
        r1 = relais(t, s, rs, ligne, i, f"{NOM}-bloc-relais-equipe", "team", "human.team", TYPE_EQUIPE)
        boites.append(r1)
        r2 = relais_tuile(t, s, rs, r1, f"{NOM}-bloc-relais-tuile")
    else:
        r2 = relais_tuile(t, s, rs, ligne, f"{NOM}-bloc-relais-tuile", i)
    if r2 is None:
        return f"{SOURCE_TUILE} : relais de la tuile introuvable"
    lc = liste_camemberts(t, r2, f"{NOM}-bloc-camemberts")
    if lc is None:
        return f"{SOURCE_LISTE} : liste #tactical-focus-list introuvable"
    boites.append(r2)
    for x in boites + [lc]:
        t.elem(x)["m_Classes"] = t.elem(x)["m_Classes"] + ["align-items-center", "flex-no-shrink-class"]
    for x in boites:
        t.elem(x)["m_Classes"] = t.elem(x)["m_Classes"] + ["flex-grow-class", "justify-content-end"]
    fc.enregistrer(*o)
    return f"{modele} : camembert posé"


def liste_seances():
    o = fc.ouvrir(MODELE)
    if o is None:
        return f"{MODELE} introuvable"
    t = o[3]
    anciens = nos_elements(t)
    if anciens and all(t.name(r).startswith(NOM) for r in anciens):
        return f"{MODELE} : déjà appliqué"
    for r in hauts(t):
        t.remove(r)
    src = texte_fm(t)
    if src is None:
        return f"{MODELE} : texte item.DisplayValue introuvable"
    s, rs = relais_source()
    if rs is None:
        return f"{SOURCE_RELAIS} : BindingRemapper typé équipe introuvable"
    ligne = t.parent[src]
    r1 = relais(t, s, rs, ligne, t.children(ligne).index(src) + 1, f"{NOM}-relais-equipe", "team", "human.team",
                TYPE_EQUIPE)
    r2 = relais_tuile(t, s, rs, r1, f"{NOM}-relais-tuile")
    if r2 is None:
        return f"{SOURCE_TUILE} : relais de la tuile introuvable"
    for x in (r1, r2):   # tout à droite de la ligne, centré en hauteur sur le texte
        t.elem(x)["m_Classes"] = t.elem(x)["m_Classes"] + ["flex-grow-class", "justify-content-end",
                                                           "align-items-center"]
    sv, vis = visible_model()
    if vis is None:
        return "SIVisible (BindIntToVisible) de FM introuvable"
    onglet = new_visible(t, sv, vis, r2, None, f"{NOM}-onglet-tactique",
                         equal_binding(sv.sd(vis)["Binding"], "trainingsessioncategory", CATEGORIE_TACTIQUE),
                         ["row-direction-normal", "align-items-center", CLASSE])
    lc = liste_camemberts(t, onglet, f"{NOM}-camemberts")
    if lc is None:
        return f"{SOURCE_LISTE} : liste #tactical-focus-list introuvable"
    t.elem(lc)["m_Classes"] = t.elem(lc)["m_Classes"] + ["align-items-center"]
    fc.enregistrer(*o)
    return f"{MODELE} : camemberts posés (onglet Compréhension tactique)"


def cmd_appliquer():
    msgs = [m for m in (retirer_bloc(x) for x in MODELES_ESSAI) if m]
    m = cellule()
    if m:
        print(m + " : rien fait")
        return
    msgs.append(bloc_camembert(MODELE_PLANNING))
    for x in MODELES_VUE:
        if avec_vue():
            msgs.append(bloc_camembert(x, relais_equipe=False))
        else:
            msgs.append(retirer_bloc(x) or f"{x} : rien (option Vue d'ensemble : non)")
    msgs.append(liste_seances())
    nb.save_all()
    print("\n".join(x for x in msgs if x))
    if not nb.DRY_RUN:
        with open(MARKER, "w", encoding="utf-8") as f:
            json.dump({"actif": True}, f)


def cmd_retirer():
    if os.path.exists(MARKER) and not nb.DRY_RUN:
        os.remove(MARKER)
    msgs = [retirer_cellule()] + [retirer_bloc(x) for x in [MODELE_PLANNING] + MODELES_VUE + MODELES_ESSAI]
    o = fc.ouvrir(MODELE)
    if o is not None:
        rs = hauts(o[3])
        for r in rs:
            o[3].remove(r)
        if rs:
            fc.enregistrer(*o)
            msgs.append(f"{MODELE} : camemberts retirés")
    nb.save_all()
    print("\n".join(m for m in msgs if m) or "rien à retirer")


def cmd_etat():
    for x in [MODELE, MODELE_PLANNING] + MODELES_VUE + [CELLULE_LIBRE]:
        o = fc.ouvrir(x)
        if o is None:
            print(f"{x} : introuvable")
            continue
        noms = sorted({o[3].name(r) for r in hauts(o[3])})
        print(f"{x} : " + (", ".join(noms) if noms else "d'origine"))
    print("option Vue d'ensemble :", "oui" if avec_vue() else "non")
    print("réapplication automatique après mise à jour (menu, choix 1) :", "oui" if os.path.exists(MARKER) else "non")


def main(argv):
    if "--dry-run" in argv:
        nb.DRY_RUN = True
    argv = [a for a in argv if a != "--dry-run"]
    op = argv[0] if argv else ""
    if op == "appliquer":
        cmd_appliquer()
    elif op == "retirer":
        cmd_retirer()
    elif op == "etat":
        cmd_etat()
    elif op == "si-actif":
        if os.path.exists(MARKER):
            cmd_appliquer()
        else:
            print("camemberts de compréhension par séance : non activé, rien à faire")
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    sys.modules.setdefault("comprehension_seances", sys.modules[__name__])
    main(sys.argv[1:])
