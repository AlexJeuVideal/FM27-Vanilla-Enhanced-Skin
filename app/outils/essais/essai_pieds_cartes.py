"""ESSAI : pieds du joueur sur les cartes du terrain des Tactiques.

Le joueur (2026-12-17) : sur chaque carte du terrain (vue combinée, Avec / Sans le ballon, Les deux), le pied gauche à
GAUCHE des étoiles et le pied droit à DROITE, en couleur selon la note du pied, avec les couleurs habituelles de FM.
v1 VUE : icônes de la tuile FootednessTile_2x1 = un « ! » blanc illisible en petit.
v2 : la chaussure de FM (classe `game-concepts-shoes`, image shoes) teintée par la couleur du pied de FM :
  SIStyleSetter + BindAndMapClassStyleToElement (ccad53b4…) sur la table FootednessDataCollection (colonne
  StyleClass : 6 classes data_display-graphs-stepper-…-very-low…very-high, celles de l'échelle de pied de la fiche),
  puis règles de la feuille intégrée « .<classe FM> > .chaussure { tint = la couleur de cette classe FM } », couleur
  recopiée de la règle de FM (FigmaGeneratedStyles : var(--linear-ranges-6-values-N)).
Posées en absolu dans la rangée des étoiles (#Stars) : rien n'est poussé, la carte garde sa taille.
Cartes : TacticsPositionCombined (vue combinée) ; PositionIndicatorDetails (+ Touch), inclus par
TacticsPositionDetailed (Avec / Sans le ballon / Les deux). Travaille sur la carte telle qu'elle est (photos_tactiques
repart de l'original : le choix 1 enlève l'essai, le 124 le remet).
Menu Outils FM.bat (jeu fermé) : 124. Usage : essai_pieds_cartes.py appliquer [--dry-run] | retirer [--dry-run]
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "commun"))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "club"))
import chemins  # noqa: E402,F401
import notes_au_lieu_des_libelles as nb  # noqa: E402
import arbre as sm  # noqa: E402
from arbre import Tree, make_visible  # noqa: E402
from elements import first, plain, typ, visible_model  # noqa: E402
import moteur_photos as mp  # noqa: E402  (ouvrir : modèle actuel + sa feuille de style)
from notes_installations import decode_args, encode_args, _enc_varint  # noqa: E402
import UnityPy  # noqa: E402

for _k, _v in {"width": (131105, 3), "height": (131087, 3), "min-width": (131097, 3), "min-height": (131096, 3),
               "max-width": (131095, 3), "max-height": (131094, 3), "position": (131102, 7), "left": (131089, 3),
               "top": (131104, 3), "right": (131103, 3), "bottom": (131080, 3), "justify-content": (131088, 7),
               "align-items": (131073, 7), "flex-shrink": (131085, 2), "flex-grow": (131084, 2),
               "margin-top": (131093, 3), "margin-left": (131091, 3), "flex-direction": (131083, 7),
               "flex-basis": (131082, 3), "align-self": (131074, 7), "overflow": (458768, 7)}.items():
    sm.PROPRIETES.setdefault(_k, _v)

# =====================================================================================================
#  RÉGLAGES MODIFIABLES (changer un réglage -> augmenter VERSION)
# =====================================================================================================
COTE_IMAGE = 16   # px de la boîte carrée de l'image FM (icône carrée, chaussure au milieu : visible 16 x 8)
                  # v5 VUE à 20 : forme OK mais touche le bord de la carte
RAPPROCHER = 1    # px vers les étoiles depuis le centre de la zone (v6 VUE à 0 : « trop vers l'extérieur » ;
                  # v7 VUE à 2 : « 1 pixel de plus vers l'extérieur »)
RETOURNER = "left"   # chaussure retournée (scale -1 1) : pointes vers l'extérieur comme l'exemple du joueur
# (modèle, chemin du joueur)
CIBLES = [("TacticsPositionCombined", "position.Player"),
          ("PositionIndicatorDetails", "position.Player"),
          ("PositionIndicatorDetailsTouch", "position.Player")]
# =====================================================================================================

VERSION = 8# v2 VUE : couleurs FM justes, chaussure écrasée en hauteur (~4 pour 1), invisible en Small
              # v3 VUE : 18x9 mais coupée en haut, même sens des 2 côtés -> v4 : plus bas, #Stars overflow visible,
              # chaussure gauche retournée
              # v4 VUE : toujours aplatie = l'image FM est CARRÉE (classe 16x16) : boîte 18x9 = image tassée de
              # moitié -> v5 : boîte carrée ; une zone de chaque côté des étoiles dans #BackgroundColour (rangée,
              # zones flex-grow 1 = tout l'espace libre), chaussure centrée dans sa zone
ECHELLE = 327681   # scale (2 nombres x y)
PREFIXE = "UIPickerEssaiPieds"
NOM = f"{PREFIXE}-v{VERSION}"
CLASSE = f"uipicker-essai-pieds-v{VERSION}"
CHAUSSURE = "uipicker-essai-pieds-chaussure"
IMAGE_FM = "game-concepts-shoes"
TABLE = b" 106526b643a418c4c8e20bbdcd5ca56d\x01\x00\x01\x00"   # FootednessDataCollection
COLONNE = "StyleClass"
NIVEAUX = ["very-high", "high", "above-average", "below-average", "low", "very-low"]
CLASSE_FM = "data_display-graphs-stepper-step_indicator-type-checked-size-small-"
# SIStyleSetter + BindAndMapClassStyleToElement, 3e booléen faux comme la note continue (gameworld)
SOURCE_SETTER = ("ScoutingReportBlock_Large", "GradeBackgroundColour")
FONCTION = "ccad53b4192c2ed41ad18bae0726dbe4"
FEUILLE_FM = ("ui-styles_assets_default.bundle", "FigmaGeneratedStyles")
TEINTE = 196610   # -unity-background-image-tint-color
FOND = 458752     # background-color
TAILLE = {"width": COTE_IMAGE, "height": COTE_IMAGE, "min-width": COTE_IMAGE, "min-height": COTE_IMAGE,
          "max-width": COTE_IMAGE, "max-height": COTE_IMAGE, "flex-shrink": 0}
MOITIE_PC = {"unit": 2, "value": 50.0}
PIEDS = [("left", ".Footedness.LeftFootedness"), ("right", ".Footedness.RightFootedness")]
_TABLES = {2: "floats", 3: "dimensions", 4: "colors", 7: "strings", 8: "strings", 9: "strings"}


def nos(t):
    return [r for r in t.walk() if t.name(r).startswith(PREFIXE)]


def chemin_arg(p):
    p = p.encode()
    return b"\x01" + _enc_varint(len(p)) + p


def couleurs_fm():
    """{niveau: [(type, valeur)]} : valeurs de background-color des 6 classes de pied de FM (souvent var(--…))"""
    env = UnityPy.load(os.path.join(nb.AA, FEUILLE_FM[0]))
    sh = next((o.read_typetree() for o in env.objects if o.type.name == "MonoBehaviour"
               and o.peek_name() == FEUILLE_FM[1]), None)
    if sh is None:
        return None
    out = {}
    for rule in sh["m_Rules"]:
        for cs in rule.get("m_ComplexSelectors") or []:
            if len(cs["m_Selectors"]) != 1 or len(cs["m_Selectors"][0]["m_Parts"]) != 1:
                continue
            v = cs["m_Selectors"][0]["m_Parts"][0]["m_Value"]
            if not v.startswith(CLASSE_FM) or v[len(CLASSE_FM):] not in NIVEAUX:
                continue
            p = next((p for p in rule["m_Properties"] if p["m_Id"] == FOND), None)
            if p is None:
                continue
            vals = []
            for x in p["m_Values"]:
                ty, i = x["m_ValueType"], x["valueIndex"]
                vals.append((ty, i if ty not in _TABLES else sh[_TABLES[ty]][i]))
            out[v[len(CLASSE_FM):]] = vals
    return out if len(out) == len(NIVEAUX) else None


def regle_teinte(st, niveau, vals):
    """« .<classe FM du niveau> > .chaussure { -unity-background-image-tint-color: <couleur FM> } »"""
    sh = st.sh
    valeurs = []
    for ty, v in vals:
        if ty in _TABLES:
            table = sh.setdefault(_TABLES[ty], [])
            if v not in table:
                table.append(v)
            v = table.index(v)
        valeurs.append({"m_ValueType": ty, "valueIndex": v})
    sh["m_Rules"].append({"m_ComplexSelectors": [], "line": -1, "m_Properties": [
        {"m_Id": TEINTE, "m_CustomName": "", "m_Line": -1, "m_Values": valeurs}]})
    idx = len(sh["m_Rules"]) - 1
    sh["m_Rules"][idx]["m_ComplexSelectors"] = [{
        "m_Specificity": 20,
        "m_Selectors": [{"m_Parts": [{"m_Value": CLASSE_FM + niveau, "m_Type": 3}], "m_PreviousRelationship": 0},
                        {"m_Parts": [{"m_Value": CHAUSSURE, "m_Type": 3}], "m_PreviousRelationship": 1}],
        "ruleIndex": idx}]
    st.changed = True


def a_nos_regles(sh):
    return any(p["m_Value"] == CHAUSSURE for rule in sh["m_Rules"] for cs in rule.get("m_ComplexSelectors") or []
               for s in cs["m_Selectors"] for p in s["m_Parts"])


def source_setter():
    _, _, tt = nb.find_vta(SOURCE_SETTER[0])
    if tt is None:
        return None, None
    s = Tree(tt)
    r = first(s, lambda r: s.name(r) == SOURCE_SETTER[1]
              and (s.sd(r).get("BindFunction") or {}).get("m_target", {}).get("m_guid") == FONCTION)
    return s, r


def poser(t, tt, s, rs, chemin, couleurs):
    etoiles = first(t, lambda r: t.name(r) == "Stars")
    fond = first(t, lambda r: t.name(r) == "BackgroundColour" and t.parent.get(r) == etoiles)
    vis_modele = visible_model(t)
    if etoiles is None or fond is None or vis_modele is None or len(t.children(fond)) != 1:
        return "rangée des étoiles (#Stars > #BackgroundColour, un enfant) introuvable"
    milieu = t.children(fond)[0]
    # rangée : [zone gauche | étoiles | zone droite], étoiles au centre même sans zones (poste vide)
    t.styles.style(t, fond, {"flex-direction": "row", "justify-content": "center", "overflow": "visible"})
    t.styles.style(t, milieu, {"flex-grow": 0, "flex-shrink": 0})
    t.styles.style(t, etoiles, {"overflow": "visible"})
    feuille = [{"m_FileID": 0, "m_PathID": tt["inlineSheet"]["m_PathID"]}]
    for cote, liaison in PIEDS:
        # zone = tout l'espace libre de son côté, visible seulement s'il y a un joueur
        vis = make_visible(t, vis_modele, fond, 0 if cote == "left" else None, chemin, f"{NOM}-{cote}", [CLASSE])
        t.sd(vis)["name_UxmlAttributeFlags"] = 1
        t.elem(vis)["m_RuleIndex"] = -1
        t.elem(vis)["m_Stylesheets"] = feuille   # nos règles « .classe FM > .chaussure » s'appliquent dessous
        t.styles.style(t, vis, {"flex-grow": 1, "flex-shrink": 1, "flex-basis": 0, "min-width": 0,
                                "align-self": "stretch", "overflow": "visible"})
        # SIStyleSetter de FM : classe du niveau du pied (table des pieds de FM)
        st = t.clone(rs, vis, src=s)
        for c in list(t.children(st)):
            t.remove(c)
        t.sd(st)["name"] = f"{NOM}-{cote}-couleur"
        t.elem(st)["m_Classes"] = []
        t.elem(st)["m_RuleIndex"] = -1
        bf = t.sd(st)["BindFunction"]
        args = decode_args(bf["m_inputs"]["m_variable"]["m_argumentBytes"])
        for a in args:
            if a[0] == b"SI.VisualScripting.AssetReferenceVisualArg":
                a[1] = TABLE
            elif a[0] == b"SI.VisualScripting.StringVisualArg":
                a[1] = chemin_arg(COLONNE)
            elif a[0].startswith(b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]"):
                a[1] = chemin_arg(chemin + liaison)
        bf["m_inputs"]["m_variable"]["m_argumentBytes"] = encode_args(args)
        # la classe FM colore aussi le fond : effacé (style intégré, prioritaire)
        # boîte carrée centrée dans la zone (absolue : ne grandit ni la rangée ni la zone)
        t.styles.style(t, st, {"background-color": (0, 0, 0, 0), "position": "absolute", "left": MOITIE_PC,
                               "top": MOITIE_PC,
                               "margin-left": -COTE_IMAGE / 2 + (RAPPROCHER if cote == "left" else -RAPPROCHER),
                               "margin-top": -COTE_IMAGE / 2,
                               **TAILLE})
        # chaussure de FM
        ch = plain(t, st, None, [IMAGE_FM, CHAUSSURE], f"{NOM}-{cote}-chaussure")
        t.elem(ch)["m_RuleIndex"] = -1
        t.styles.style(t, ch, TAILLE)
        if cote == RETOURNER:
            st_ = t.styles
            st_.sh["m_Rules"][t.elem(ch)["m_RuleIndex"]]["m_Properties"].append(
                {"m_Id": ECHELLE, "m_CustomName": "", "m_Line": -1,
                 "m_Values": [{"m_ValueType": 2, "valueIndex": st_._index(2, -1.0)},
                              {"m_ValueType": 2, "valueIndex": st_._index(2, 1.0)}]})
    if not a_nos_regles(t.styles.sh):
        for niveau in NIVEAUX:
            regle_teinte(t.styles, niveau, couleurs[niveau])
    return f"chaussures G / D posées dans #Stars ({chemin}.Footedness, couleurs FM ; v{VERSION})"


def retirer_regles(st):
    sh = st.sh
    for rule in sh["m_Rules"]:
        if any(p["m_Value"] == CHAUSSURE for cs in rule.get("m_ComplexSelectors") or []
               for s in cs["m_Selectors"] for p in s["m_Parts"]):
            rule["m_ComplexSelectors"] = []   # règle gardée (numéros des autres inchangés), sans sélecteur
            rule["m_Properties"] = []
            st.changed = True


def appliquer():
    s, rs = source_setter()
    couleurs = couleurs_fm()
    if rs is None or couleurs is None:
        print("setter ou couleurs de pied de FM introuvables (mise à jour du jeu ?) : rien fait")
        return
    a_enregistrer = []
    for modele, chemin in CIBLES:
        o = mp.ouvrir(modele)
        if o is None:
            print(f"{modele} : introuvable, ignoré")
            continue
        bundle, obj, tt, t = o
        vieux = nos(t)
        if vieux and all(t.name(r).startswith(NOM) for r in vieux):
            print(f"{modele} : déjà appliqué")
            continue
        for r in [r for r in vieux if not t.name(t.parent[r]).startswith(PREFIXE)]:
            t.remove(r)
        retirer_regles(t.styles)
        msg = poser(t, tt, s, rs, chemin, couleurs)
        print(f"{modele} : {msg}")
        if "introuvable" in msg:
            continue
        a_enregistrer.append(o)
    enregistrer(a_enregistrer)


def enregistrer(liste):
    for bundle, obj, tt, t in liste:
        t.finish()
        t.styles.save()
        obj.save_typetree(tt)
        nb._dirty.add(bundle)
    if liste:
        nb.save_all()


def retirer():
    liste = []
    for modele, _ in CIBLES:
        o = mp.ouvrir(modele)
        if o is None:
            continue
        t = o[3]
        hauts = [r for r in nos(t) if not t.name(t.parent[r]).startswith(PREFIXE)]
        if not hauts:
            continue
        for r in hauts:
            t.remove(r)
        retirer_regles(t.styles)
        print(f"{modele} : pieds retirés")
        liste.append(o)
    enregistrer(liste)
    if not liste:
        print("rien à retirer")


def main(argv):
    if "--dry-run" in argv:
        nb.DRY_RUN = True
    argv = [a for a in argv if a != "--dry-run"]
    fn = {"appliquer": appliquer, "retirer": retirer}.get(argv[0] if argv else "")
    if fn is None:
        sys.exit(__doc__)
    fn()


if __name__ == "__main__":
    sys.modules.setdefault("essai_pieds_cartes", sys.modules[__name__])
    main(sys.argv[1:])
