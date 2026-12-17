"""Tactiques : pieds du joueur sur les cartes du terrain (2026-12-17, essai_pieds_cartes v8 validé par le joueur).

Sur chaque carte du terrain des Tactiques (vue combinée, Avec / Sans le ballon, Les deux) : chaussure de FM pied gauche
à GAUCHE des étoiles, pied droit à DROITE, teintée de la couleur FM du niveau du pied (mêmes couleurs que l'échelle de
pied de la fiche).
- Couleur : SIStyleSetter + BindAndMapClassStyleToElement (ccad53b4…, copié de ScoutingReportBlock_Large
  #GradeBackgroundColour) sur la table FootednessDataCollection (colonne StyleClass : 6 classes
  data_display-graphs-stepper-…-very-low…very-high), puis règles de la feuille intégrée « .<classe FM> > .chaussure
  { tint = couleur de cette classe FM } » (couleur recopiée de FigmaGeneratedStyles).
- Place : #Stars > #BackgroundColour passé en rangée (justify center, overflow visible) [zone G | étoiles | zone D] ;
  zone = SIVisible sur le joueur, flex-grow 1 ; chaussure en absolu au centre de sa zone (RAPPROCHER vers les étoiles),
  boîte carrée COTE_IMAGE > .game-concepts-shoes ; gauche retournée (scale -1 1).
Cartes : TacticsPositionCombined ; PositionIndicatorDetails (+ Touch), inclus par TacticsPositionDetailed.
Après photos_tactiques (qui repart de l'original : SUIVANTS). Retirer = nos éléments et règles enlevés sur place (les
photos restent).

Usage (jeu fermé) : pieds_cartes_terrain.py appliquer [--dry-run] | retirer [--dry-run] | etat | si-actif
"""
import json
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "commun"))
import chemins  # noqa: E402,F401  (dossiers des catégories : les scripts s'importent entre eux)
import notes_au_lieu_des_libelles as nb  # noqa: E402
import sauvegarde_originaux as backup  # noqa: E402
import arbre as sm  # noqa: E402
from arbre import Tree, make_visible  # noqa: E402
from elements import first, plain, visible_model  # noqa: E402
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
RAPPROCHER = 1    # px vers les étoiles depuis le centre de la zone (essai : 0 trop dehors, 2 trop dedans)
RETOURNER = "left"   # chaussure retournée (scale -1 1) : pointes vers l'extérieur
# (modèle, chemin du joueur)
CIBLES = [("TacticsPositionCombined", "position.Player"),
          ("PositionIndicatorDetails", "position.Player"),
          ("PositionIndicatorDetailsTouch", "position.Player")]
# =====================================================================================================

VERSION = 1   # = essai_pieds_cartes v8 (validé)
ECHELLE = 327681   # scale (2 nombres x y)
PREFIXE = "UIPickerPiedsCartes"
NOM = f"{PREFIXE}-v{VERSION}"
CLASSE = f"uipicker-pieds-cartes-v{VERSION}"
CHAUSSURE = "uipicker-pieds-cartes-chaussure"
ESSAI = ("UIPickerEssaiPieds", "uipicker-essai-pieds-chaussure")   # essai v1-v8 : remplacé
IMAGE_FM = "game-concepts-shoes"
TABLE = b" 106526b643a418c4c8e20bbdcd5ca56d\x01\x00\x01\x00"   # FootednessDataCollection
COLONNE = "StyleClass"
NIVEAUX = ["very-high", "high", "above-average", "below-average", "low", "very-low"]
CLASSE_FM = "data_display-graphs-stepper-step_indicator-type-checked-size-small-"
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
MARKER = os.path.join(backup.BACKUP_DIR, "pieds_cartes_terrain.actif")


def nos(t, prefixes=(PREFIXE, ESSAI[0])):
    return [r for r in t.walk() if t.name(r).startswith(prefixes)]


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
        # la classe FM colore aussi le fond : effacé ; boîte carrée centrée dans la zone (absolue)
        t.styles.style(t, st, {"background-color": (0, 0, 0, 0), "position": "absolute", "left": MOITIE_PC,
                               "top": MOITIE_PC,
                               "margin-left": -COTE_IMAGE / 2 + (RAPPROCHER if cote == "left" else -RAPPROCHER),
                               "margin-top": -COTE_IMAGE / 2,
                               **TAILLE})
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
    return f"chaussures G / D posées dans #Stars ({chemin}.Footedness, couleurs FM)"


def retirer_regles(st):
    sh = st.sh
    for rule in sh["m_Rules"]:
        if any(p["m_Value"] in (CHAUSSURE, ESSAI[1]) for cs in rule.get("m_ComplexSelectors") or []
               for s in cs["m_Selectors"] for p in s["m_Parts"]):
            rule["m_ComplexSelectors"] = []   # règle gardée (numéros des autres inchangés), sans sélecteur
            rule["m_Properties"] = []
            st.changed = True


def enlever(t):
    """nos éléments (et ceux de l'essai) et nos règles ; la rangée des étoiles garde son style (centrée, sans effet
    visible sans les zones). Sur place : les photos de photos_tactiques restent."""
    hauts = [r for r in nos(t) if t_haut(t, r)]
    for r in hauts:
        t.remove(r)
    retirer_regles(t.styles)
    return bool(hauts)


def enregistrer(liste):
    for bundle, obj, tt, t in liste:
        t.finish()
        t.styles.save()
        obj.save_typetree(tt)
        nb._dirty.add(bundle)
    if liste:
        nb.save_all()


def cmd_appliquer():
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
        enlever(t)   # ancienne version ou essai
        msg = poser(t, tt, s, rs, chemin, couleurs)
        print(f"{modele} : {msg}")
        if "introuvable" in msg:
            continue
        a_enregistrer.append(o)
    enregistrer(a_enregistrer)
    if not nb.DRY_RUN:
        with open(MARKER, "w", encoding="utf-8") as f:
            json.dump({"actif": True}, f)


def cmd_retirer():
    if os.path.exists(MARKER) and not nb.DRY_RUN:
        os.remove(MARKER)
    liste = []
    for modele, _ in CIBLES:
        o = mp.ouvrir(modele)
        if o is not None and enlever(o[3]):
            print(f"{modele} : pieds retirés")
            liste.append(o)
    enregistrer(liste)
    if not liste:
        print("rien à retirer")


def cmd_etat():
    for modele, _ in CIBLES:
        o = mp.ouvrir(modele)
        if o is None:
            print(f"{modele} : introuvable")
            continue
        noms = sorted({o[3].name(r) for r in nos(o[3]) if t_haut(o[3], r)})
        print(f"{modele} : " + (f"pieds ({', '.join(noms)} ; version actuelle {NOM})" if noms else "sans pieds"))
    print("réapplication automatique après mise à jour (menu, choix 1) :", "oui" if os.path.exists(MARKER) else "non")


def t_haut(t, r):
    p = t.parent.get(r)
    return p is None or not t.name(p).startswith((PREFIXE, ESSAI[0]))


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
            print("pieds sur les cartes du terrain : non activé, rien à faire")
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    sys.modules.setdefault("pieds_cartes_terrain", sys.modules[__name__])
    main(sys.argv[1:])
