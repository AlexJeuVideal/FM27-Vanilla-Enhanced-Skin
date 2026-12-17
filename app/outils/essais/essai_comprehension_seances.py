"""ESSAI : compréhension tactique par séance (écran Entraînement, liste des séances).

Le joueur (2026-12-17) veut la compréhension tactique ACTUELLE de l'équipe (le même camembert que l'écran Efficacité
tactique) au bout de chaque séance tactique (liste des séances, planning). La revue d'entraînement de FM la lit sur
`tacticaleffectiveness.PassingStyle` etc. (objet TacticalEffectiveness, type 809583205).
v1 VUE : item.PropertyValue = place 0..7 ; human.team.tactic… vide ; projeté (human.TrainingCalendar.Projected…) = 54
  dans la fenêtre du calendrier seulement.
v2 VUE : human.team.Name = Nantes ; human.team.tactic.* vide ; trainingselector.Projected… = 54 (fenêtre seulement) ;
  trainingsessioncategory = 0 sur l'onglet Compréhension tactique.
v3 : FM ne lit `team.tactic.TacticalEffectiveness` que derrière un BindingRemapper typé Team (1145176088) -> relais
  « uipickerequipe » = human.team (typé), puis « uipickertactique » = uipickerequipe.tactic (typé Tactic 2003981122).
Menu Outils FM.bat (jeu fermé) : 124. Usage : essai_comprehension_seances.py appliquer [--dry-run] | retirer [--dry-run]
"""
import copy
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "commun"))
import chemins  # noqa: E402,F401
import notes_au_lieu_des_libelles as nb  # noqa: E402
import feliciter_coches as fc  # noqa: E402
from arbre import Tree  # noqa: E402
from elements import copy_usings  # noqa: E402
import moteur_graphes as mg  # noqa: E402
from notes_installations import text_static, text_direct, decode_args, encode_args, _enc_varint, \
    visible_model, new_visible, equal_binding  # noqa: E402

MODELE = "TrainingCategoryRadioButton"
SOURCE_RELAIS = "TacticalEffectivenessUnderstandingBreakdown"   # a un BindingRemapper typé Team
SOURCE_TUILE = "TacticalEffectivenessTile_4x4"   # tuile Efficacité tactique : tactic:team.Tactic:Tactic, effectiveness…
SOURCE_LISTE = "TrainingSessionDetails"         # WrappedObjectList #tactical-focus-list
CELLULE_LIBRE = "PlayerFitnessCell"   # modèle libre (cité par aucun bundle ni script, vérifié le 2026-12-17)
GUID_CELLULE = "b6f948e6e6a405b4aa10b011b821c0c4"   # son GUID (m_Container) ; v5 : TacticalEffectivenessKeyFactorCell
LISTE_DOMAINES = "effectiveness.TacticalUnderstanding.TacticalAreasKeyFactors"
VERSION = 11
# v10 VUE : OK dans Nouveau programme (collé au nom). v11 : au bout à droite + cases de la Vue d'ensemble (réécrites
# par Kinito echange_seances v9 depuis l'original : à la validation, SUIVANTS de kinito_echange_seances ; MinRes = petit
# format, rien)
MODELES_VUE = ["Training_TrainingSession_Any_MaxRes", "Training_TrainingSession_Any_StandardRes",
               "Training_TrainingSession_Any_Flex"]
# v8 VUE : Flex_Edit_Session = petits blocs de la fenêtre du calendrier (rien à y mettre) ; SessionType 0..7 = ordre
# de la liste (Repos 300). v10 : camembert dans Flex_Edit_Custom (Nouveau programme) seulement
MODELE_PLANNING = "Training_TrainingSession_Any_Flex_Edit_Custom"
# blocs de séance du planning (Flex_Edit_Session : lu seulement par Kinito ; Flex_Edit_Custom : cité par l'ItemFactory)
# v8 VUE : rien dans les blocs de Nouveau programme (sonde dans Flex_Edit_Session seulement, peut-être écrasée par
# #Name). v9 : les deux modèles, lettre S / K devant, textes sans rétrécir
MODELES_BLOC = [("Training_TrainingSession_Any_Flex_Edit_Session", "S"),
                ("Training_TrainingSession_Any_Flex_Edit_Custom", "K")]
SONDES_BLOC = [("t", "Event.SessionType"), (" c", "IsCustomSchedule")]
PREFIXE = "UIPickerEssaiComprehension"
NOM = f"{PREFIXE}-v{VERSION}"
CLASSE = f"uipicker-essai-comprehension-v{VERSION}"
TYPE_EQUIPE, TYPE_TACTIQUE = 1145176088, 2003981122
# v3 VUE : uipickerequipe.Name = Nantes, tout le reste vide (.tactic hors des relais de FM).
# v4 : relais « team » = human.team (typé), puis le relais de la tuile Efficacité tactique recopié tel quel
# (tactic, tacticname, effectiveness, overall, tacticalunderstanding…).
# (étiquette, chemin, niveau) : 0 = dans la ligne, 1 = sous le relais équipe, 2 = sous le relais de la tuile
# v4 VUE : a team.Name Nantes, b tacticname 41212 - W 1.475B, c overall.MaxValue 75, d tacticalunderstanding 77 ;
# PassingStyle (direct ou sous TacticalUnderstanding) et TacticalAreasKeyFactors.Count vides. v5 VUE : la liste
# TacticalAreasKeyFactors en camemberts de FM (8 par ligne). v7 : plus de textes de sonde.
SONDES = []
CATEGORIE_TACTIQUE = 0   # trainingsessioncategory (onglet choisi) de l'onglet Compréhension tactique (v2 VUE)


def nos_elements(t):
    return [r for r in t.walk() if t.name(r).startswith(PREFIXE)]


def texte_fm(t):
    """le SIText du nom de la séance (item.DisplayValue)"""
    return next((r for r in t.walk() if (t.elem(r).get("m_FullTypeName") or "").endswith("SIText")
                 and t.binding(r, "TextBinding") == "item.DisplayValue" and not t.name(r).startswith(PREFIXE)), None)


def marquer(t, r, nom, classes=()):
    t.sd(r)["name"] = nom
    t.elem(r)["m_Classes"] = [c for c in (t.elem(r).get("m_Classes") or []) if not c.startswith("uipicker-")] \
        + list(classes) + [CLASSE]


def relais_source():
    """(arbre, rid) d'un BindingRemapper de FM dont une liaison est typée Team"""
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
    t.elem(r)["m_RuleIndex"] = -1   # règle de la feuille du modèle source : sans objet ici
    marquer(t, r, nom, ["row-direction-normal"])
    return r


def mappings_tuile():
    """liaisons du BindingRemapperComponent de la tuile Efficacité tactique (tactic:team.Tactic:Tactic, …)"""
    _, _, tt = nb.find_vta(SOURCE_TUILE)
    if tt is None:
        return None
    for x in tt["references"]["RefIds"]:
        if (x.get("type") or {}).get("class", "").startswith("BindingRemapperComponent"):
            ms = (x.get("data") or {}).get("Mappings") or []
            if any(m["from"] == "tactic" for m in ms):
                return ms
    return None


def relais_tuile(t, s, rs, parent):
    """relais (élément BindingRemapper) avec les liaisons de la tuile Efficacité tactique recopiées telles quelles"""
    ms = mappings_tuile()
    if not ms:
        return None
    r = relais(t, s, rs, parent, None, f"{NOM}-relais-tuile", "x", "x", 0)
    t.sd(r)["Mappings"] = [dict(m) for m in ms]
    return r


def liste_camemberts(t, parent):
    """WrappedObjectList (copiée de TrainingSessionDetails #tactical-focus-list) sur les domaines tactiques de FM,
    une cellule camembert de FM (TacticalEffectivenessKeyFactorCell) par domaine"""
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
    marquer(t, r, f"{NOM}-camemberts", ["row-direction-normal"])
    return r


def cellule(texte_src):
    """réécrit le modèle libre CELLULE_LIBRE : copie de TacticalEffectivenessKeyFactorCell (camembert + infobulle de
    FM) avec, devant, les textes de sonde factor.Type et item.PropertyValue. Retourne un message ou None"""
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
    for x in t.tt["references"]["RefIds"]:   # paramètre « item » de la ligne (facultatif) pour la sonde
        if (x.get("type") or {}).get("class", "").startswith("BindingExpectComponent") and x["rid"] in \
                {c["rid"] for c in t.sd(r).get("m_components") or []}:
            ps = x["data"]["Parameters"]
            for nom_p in ("item", "event"):   # ligne de la liste / bloc du planning (facultatifs)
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
    debut = next((i for i, c in enumerate(t.children(r))   # après les composants (UxmlObjectAsset)
                  if (t.refs[c].get("type") or {}).get("class") != "UxmlObjectAsset"), len(t.children(r)))
    contenu = t.children(r)[debut:]   # camembert + infobulle de FM
    # v6 VUE : ligne n (item.PropertyValue 0..7) = domaine factor.Type n + 13 ; une copie par ligne, visible
    # seulement si la ligne ET le domaine correspondent (pas de « ou » : SIVisible imbriqués)
    t.elem(r)["m_Classes"] = list(t.elem(r).get("m_Classes") or []) + ["justify-content-center"]
    # v8 VUE : bloc de séance Event.SessionType = même numéro (Construction 1, Création 2, Hauteur 4, Piège 6)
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
    """remet le modèle libre d'origine (sauvegarde des originaux)"""
    oc = fc.ouvrir(CELLULE_LIBRE)
    if oc is None or not any(oc[3].name(r).startswith(PREFIXE) for r in oc[3].walk()):
        return None
    orig = mg.original(oc[0], oc[1])
    if orig is None:
        return f"{CELLULE_LIBRE} : pas d'original, laissé tel quel"
    oc[1].save_typetree(orig)
    nb._dirty.add(oc[0])
    return f"{CELLULE_LIBRE} : modèle d'origine remis"


def bloc(modele, lettre):
    """sonde dans un bloc de séance : lettre du modèle, puis Event.SessionType et IsCustomSchedule après le nom
    (#Name), sans rétrécir. Retourne un message ou None"""
    o = fc.ouvrir(modele)
    if o is None:
        return f"{modele} introuvable"
    t = o[3]
    if any(t.name(r).startswith(NOM) for r in t.walk()):
        return None
    for r in [r for r in nos_elements(t) if not t.name(t.parent[r]).startswith(PREFIXE)]:
        t.remove(r)
    nom = next((r for r in t.walk() if t.name(r) == "Name"), None)
    if nom is None:
        return f"{modele} : #Name introuvable"
    ligne, i = t.parent[nom], t.children(t.parent[nom]).index(nom) + 1
    for k, (etiquette, chemin) in enumerate(SONDES_BLOC):
        e = text_static(t, nom, ligne, f" {lettre}{etiquette}", index=i)
        marquer(t, e, f"{NOM}-bloc-etiquette-{k}")
        v = text_direct(t, nom, ligne, chemin, index=i + 1)
        marquer(t, v, f"{NOM}-bloc-valeur-{k}")
        for x in (e, v):
            t.elem(x)["m_RuleIndex"] = -1
            t.elem(x)["m_Classes"] = [c for c in t.elem(x)["m_Classes"]
                                      if "flex-grow" not in c and c != "overflow-text"] + ["flex-no-shrink-class"]
        i += 2
    fc.enregistrer(*o)
    return None


def retirer_bloc(modele):
    o = fc.ouvrir(modele)
    if o is None:
        return None
    t = o[3]
    rs = [r for r in nos_elements(t) if not t.name(t.parent[r]).startswith(PREFIXE)]
    for r in rs:
        t.remove(r)
    if not rs:
        return None
    fc.enregistrer(*o)
    return f"{modele} : sonde retirée"


def bloc_camembert(modele):
    """camembert de la séance à droite du nom (#Name) du bloc : relais équipe + relais de la tuile + liste des
    domaines (la cellule ne garde que celui de event.SessionType). Retourne un message ou None"""
    o = fc.ouvrir(modele)
    if o is None:
        return f"{modele} introuvable"
    t = o[3]
    if any(t.name(r).startswith(NOM) for r in t.walk()):
        return None
    for r in [r for r in nos_elements(t) if not t.name(t.parent[r]).startswith(PREFIXE)]:
        t.remove(r)
    nom = next((r for r in t.walk() if t.name(r) == "Name"), None)
    s, rs = relais_source()
    if nom is None or rs is None:
        return f"{modele} : #Name ou relais introuvable"
    ligne = t.parent[nom]
    r1 = relais(t, s, rs, ligne, t.children(ligne).index(nom) + 1, f"{NOM}-bloc-relais-equipe", "team",
                "human.team", TYPE_EQUIPE)
    r2 = relais_tuile(t, s, rs, r1)
    if r2 is None:
        return f"{SOURCE_TUILE} : relais de la tuile introuvable"
    lc = liste_camemberts(t, r2)
    if lc is None:
        return f"{SOURCE_LISTE} : liste #tactical-focus-list introuvable"
    for x in (r1, r2, lc):   # v10 VUE : collé au nom -> v11 : au bout à droite du bloc
        t.elem(x)["m_Classes"] = t.elem(x)["m_Classes"] + ["align-items-center", "flex-no-shrink-class"]
    for x in (r1, r2):
        t.elem(x)["m_Classes"] = t.elem(x)["m_Classes"] + ["flex-grow-class", "justify-content-end"]
    fc.enregistrer(*o)
    return None


def appliquer():
    for modele, _ in MODELES_BLOC:   # v8 / v9 : sondes (la fenêtre du calendrier n'a rien)
        retirer_bloc(modele)
    for modele in [MODELE_PLANNING] + MODELES_VUE:
        m = bloc_camembert(modele)
        if m:
            return [m]
    o = fc.ouvrir(MODELE)
    if o is None:
        return [f"{MODELE} introuvable"]
    t = o[3]
    src0 = texte_fm(t)
    if src0 is not None:
        m = cellule((Tree(copy.deepcopy(t.tt)), src0))
        if m:
            return [m]
    anciens = nos_elements(t)
    if anciens and all(t.name(r).startswith(NOM) for r in anciens):
        return []
    for r in [r for r in anciens if not t.name(t.parent[r]).startswith(PREFIXE)]:   # le haut de nos blocs
        t.remove(r)
    src = texte_fm(t)
    if src is None:
        return [f"{MODELE} : texte item.DisplayValue introuvable"]
    s, rs = relais_source()
    if rs is None:
        return [f"{SOURCE_RELAIS} : BindingRemapper typé équipe introuvable"]
    ligne = t.parent[src]
    pos = t.children(ligne).index(src) + 1
    r1 = relais(t, s, rs, ligne, pos, f"{NOM}-relais-equipe", "team", "human.team", TYPE_EQUIPE)
    r2 = relais_tuile(t, s, rs, r1)
    if r2 is None:
        return [f"{SOURCE_TUILE} : relais de la tuile introuvable"]
    places = {0: [ligne, pos + 1], 1: [r1, 0], 2: [r2, 0]}
    for k, (etiquette, chemin, niveau) in enumerate(SONDES):
        parent, i = places[niveau]
        e = text_static(t, src, parent, etiquette, index=i)
        marquer(t, e, f"{NOM}-etiquette-{k}")
        v = text_direct(t, src, parent, chemin, index=i + 1)
        marquer(t, v, f"{NOM}-valeur-{k}")
        places[niveau][1] += 2
    for x in (r1, r2):   # tout à droite de la ligne, centré en hauteur sur le texte (v7 VUE : un peu haut)
        t.elem(x)["m_Classes"] = t.elem(x)["m_Classes"] + ["flex-grow-class", "justify-content-end",
                                                           "align-items-center"]
    sv, vis = visible_model()
    if vis is None:
        return ["SIVisible (BindIntToVisible) de FM introuvable"]
    onglet = new_visible(t, sv, vis, r2, None, f"{NOM}-onglet-tactique",
                         equal_binding(sv.sd(vis)["Binding"], "trainingsessioncategory", CATEGORIE_TACTIQUE),
                         ["row-direction-normal", "align-items-center", CLASSE])
    lc = liste_camemberts(t, onglet)
    if lc is None:
        return [f"{SOURCE_LISTE} : liste #tactical-focus-list introuvable"]
    t.elem(lc)["m_Classes"] = t.elem(lc)["m_Classes"] + ["align-items-center"]
    fc.enregistrer(*o)
    nb.save_all()
    return [f"{MODELE} : sonde de la compréhension par séance posée ({len(SONDES)} textes ; v{VERSION})"]


def retirer():
    o = fc.ouvrir(MODELE)
    if o is None:
        return []
    t = o[3]
    msgs = [m for m in [retirer_cellule()] + [retirer_bloc(x) for x, _ in MODELES_BLOC]   # (planning compris)
            + [retirer_bloc(x) for x in MODELES_VUE] if m]
    rs = [r for r in nos_elements(t) if t.parent.get(r) is not None and not t.name(t.parent[r]).startswith(PREFIXE)]
    for r in rs:
        t.remove(r)
    if rs:
        fc.enregistrer(*o)
        msgs.append(f"{MODELE} : sonde de la compréhension retirée")
    nb.save_all()
    return msgs


def main(argv):
    if "--dry-run" in argv:
        nb.DRY_RUN = True
    argv = [a for a in argv if a != "--dry-run"]
    fn = {"appliquer": appliquer, "retirer": retirer}.get(argv[0] if argv else "")
    if fn is None:
        sys.exit(__doc__)
    print("\n".join(fn()) or "rien à faire")


if __name__ == "__main__":
    sys.modules.setdefault("essai_comprehension_seances", sys.modules[__name__])
    main(sys.argv[1:])
