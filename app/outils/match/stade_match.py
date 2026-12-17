"""Match en direct : pendant les temps faibles (écran des tuiles), photo du stade de l'équipe à domicile en fond de
tout l'écran, à la place du fond uni, sous un voile sombre (on la distingue sans la voir en plein). Même voile pour
tous les thèmes ; sa force se choisit dans l'app (option stade_match_voile).

Même procédé que la page club (club_page_bas) : de bas en haut, aplat couleur du club, stade générique (clubs sans
photo), photo du club (dossier graphics, stades_photos.py) ; ici avec match.HomeTeam.
Calque dans OverviewHeader (bandeau du haut du match) : 1er enfant de #BindingRoot, dessiné avant le bandeau ET avant
l'écran des tuiles (OverviewPrototype, autre panneau dessiné après), descendu sur tout l'écran (HAUTEUR) ; visible
seulement en Overview (jamais sur la vue du match). OverviewHeader est aussi écrit par match_haut : ici, seulement nos
éléments ajoutés / retirés par nom (SUIVANTS de match_haut).
Historique (essai_stade_match, 2026-12-17) : v1 dans #OverviewTiles (bandes noires haut / bas) ; v2 racine
d'OverviewPrototype remontée (par-dessus le bandeau) ; v3 OverviewHeader + voile 0.72 ; v4 voile 0.82 VALIDÉ.

Usage (jeu fermé) : stade_match.py appliquer [--dry-run] | retirer [--dry-run] | etat | si-actif
"""
import json
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "commun"))
import chemins  # noqa: E402,F401  (dossiers des catégories : les scripts s'importent entre eux)
import notes_au_lieu_des_libelles as nb  # noqa: E402
import sauvegarde_originaux as backup  # noqa: E402
import options  # noqa: E402
from arbre import Tree, Styles  # noqa: E402
from notes_installations import first, decode_args, encode_args, _enc_varint  # noqa: E402
from elements import types_ref_manquants  # noqa: E402
import club_page_bas as cpb  # noqa: E402
import fonds_jeu  # noqa: E402

# =====================================================================================================
#  RÉGLAGES
# =====================================================================================================
VOILE_RGB = (0.05, 0.06, 0.08)   # couleur du voile posé sur la photo (le même pour tous les thèmes)
VOILE_BASE = "82"                # % de voile de base (validé en jeu le 2026-12-17) ; option stade_match_voile
EQUIPE = "match.HomeTeam."       # équipe dont on montre le stade (à domicile)
# hauteur du calque = largeur de l'écran / RATIO (marge du bas en %, calculée sur la largeur) : même cadrage dans tous
# les affichages d'infos du match (Grand / Moyen / Petit) ; 16:9 (le joueur : « tout le monde joue en 16:9 »).
# (essai v4 : hauteur fixe 1500 px -> photo très zoomée en Grand / Moyen ; v2 SIAspectRatioFitter de FM : plus rien
# d'affiché, hauteur 0 ; v3 : marge en %)
RATIO = 1280 / 720   # = format des photos des stades (pack FMVE Stadium, stades_photos.py) : photo entière, pas zoomée
# =====================================================================================================

MATCH = os.path.join(nb.AA, "ui-visualtreeassets_assets_matchvisualtreeassetpreload.bundle")
nb.BUNDLES[:] = [MATCH] + [b for b in nb.BUNDLES if b != MATCH]   # sources (logo du club, couleur) : gameworld
MODELE = "OverviewHeader"
SOURCE_VIDE = ("OverviewPrototype", "Empty")      # VisualElement vide recopié
SOURCE_VISIBLE = "SIVisible_GameStarted"         # SIVisible du bandeau recopié (condition changée)
ESSAI = "OverviewPrototype"                      # essai_stade_match v1 / v2 : remis d'origine s'il y est
PREFIXE = "UIPickerStadeFond"
PREFIXE_ESSAI = "UIPickerStadeMatch"   # essai_stade_match v3 / v4 dans OverviewHeader : remplacé (l'essai ne retire que lui)
MARKER = os.path.join(backup.BACKUP_DIR, "stade_match.actif")
PLEIN = {"position": "absolute", "left": 0, "top": 0, "right": 0, "bottom": 0,
         "width": cpb.POURCENT(100), "height": cpb.POURCENT(100)}


def voile():
    v = options.get("stade_match_voile") or VOILE_BASE
    return v if v.isdigit() else VOILE_BASE


def nom_racine():
    v = voile()
    return f"{PREFIXE}-v3" + ("" if v == VOILE_BASE else f"-{v}")   # v3 : cadre 16:9 (marge du bas en %)


def ouvrir(modele):
    bundle, obj, tt = nb.find_vta(modele)
    if tt is None:
        return None
    t = Tree(tt)
    t.styles = Styles(bundle, tt)
    return bundle, obj, tt, t


def nos(t):
    return [r for r in t.walk() if t.name(r).startswith((PREFIXE, PREFIXE_ESSAI))]


def hauts(t):
    """nos éléments du plus haut niveau (les enfants partent avec eux)"""
    n = nos(t)
    return [r for r in n if t.parent.get(r) not in n]


def vers_domicile(t, r):
    """chemins « Team.… » des arguments du chargeur d'images -> équipe à domicile du match"""
    for x in cpb._arguments(t.sd(r), motif=b"BindingPath"):
        args = decode_args(x["m_argumentBytes"])
        for a in args:
            if a[0].startswith(b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]"):
                chemin = a[1][2:].decode()
                if chemin.startswith("Team."):
                    chemin = EQUIPE + chemin[len("Team."):]
                    a[1] = b"\x01" + _enc_varint(len(chemin)) + chemin.encode()
        x["m_argumentBytes"] = encode_args(args)


def _vide(t, s, modele, parent, index=None):
    r = t.clone(modele, parent, index, src=s)
    t.elem(r)["m_Classes"] = []
    t.elem(r)["m_RuleIndex"] = -1
    t.sd(r)["name"], t.sd(r)["name_UxmlAttributeFlags"] = "", 0
    return r


def poser(t):
    src = ouvrir(SOURCE_VIDE[0])
    s = src and src[3]
    vide = s and first(s, lambda r: s.name(r) == SOURCE_VIDE[1])
    visible = first(t, lambda r: t.name(r) == SOURCE_VISIBLE)
    if vide is None or visible is None:
        return f"#{SOURCE_VIDE[1]} ({SOURCE_VIDE[0]}) / #{SOURCE_VISIBLE} introuvables (le jeu a changé ?)"
    racine = t.parent[visible]
    seul = t.clone_shallow(visible, racine, 0)   # 1er enfant : dessiné sous le bandeau et sous l'écran des tuiles
    t.elem(seul)["m_Classes"] = []
    t.elem(seul)["m_RuleIndex"] = -1
    sd = t.sd(seul)
    sd["name"], sd["name_UxmlAttributeFlags"] = nom_racine(), 1
    sd["Binding"]["m_kind"] = 1
    sd["Binding"]["m_direct"]["Path"]["m_path"] = "match.IsInOverview"
    sd["InvertDirectBinding"], sd["InvertDirectBinding_UxmlAttributeFlags"] = 0, 1
    t.styles.style(t, seul, {"position": "absolute", "left": 0, "right": 0, "top": 0,
                             "width": cpb.POURCENT(100), "overflow": "hidden"})
    # hauteur = largeur / RATIO : marge intérieure du bas en % (calculée sur la LARGEUR du parent, comme en CSS)
    # cale (dans le flux) qui donne sa hauteur au calque ; le cadre (absolu) remplit le calque
    cale = _vide(t, s, vide, seul, 0)
    t.sd(cale)["name"], t.sd(cale)["name_UxmlAttributeFlags"] = f"{PREFIXE}Cale", 1
    t.styles.style(t, cale, {"width": cpb.POURCENT(100), "height": 0, "flex-shrink": 0,
                             "padding-bottom": cpb.POURCENT(round(100 / RATIO, 4))})
    cadre = _vide(t, s, vide, seul, 0)
    t.sd(cadre)["name"], t.sd(cadre)["name_UxmlAttributeFlags"] = f"{PREFIXE}Cadre", 1
    t.styles.style(t, cadre, {**PLEIN, "overflow": "hidden"})
    p = cpb.Panneau(t)
    cpb.STADE_COULEUR = EQUIPE + "Club.TitlebarBackgroundColour"   # aplat du stade générique : couleur du club
    photo = p._photo(cadre, 0)
    if photo is None:
        return f"{cpb.STADE_IMAGE_SOURCE} : image du logo introuvable"
    vers_domicile(t, photo)
    err = p.stade_defaut(cadre, photo)
    if err:
        return err
    v = _vide(t, s, vide, cadre)   # dernier enfant : par-dessus la photo
    t.styles.style(t, v, {**PLEIN, "background-color": (*VOILE_RGB, int(voile()) / 100)})
    for r in t.walk(seul):
        t.sd(r)["pickingMode"] = 1   # Ignore : les clics passent au bandeau et aux tuiles
        t.sd(r)["pickingMode_UxmlAttributeFlags"] = 1
    return f"photo du stade à domicile en fond de l'écran des tuiles (voile {voile()} %)"


def enregistrer(o):
    bundle, obj, tt, t = o
    t.finish()
    t.styles.save()
    for n in types_ref_manquants(obj, tt):
        print(f"{t.tt['m_Name']} : type {n} déclaré dans le bundle (recopié)")
    obj.save_typetree(tt)
    nb._ecrits[(bundle, obj.path_id)] = tt
    nb._dirty.add(bundle)


def retirer_essai():
    """essai_stade_match v1 / v2 dans OverviewPrototype : modèle (et feuille) d'origine remis"""
    o = ouvrir(ESSAI)
    if o is None or not nos(o[3]):
        return False
    bundle, obj, tt, t = o
    orig = cpb.original(bundle, obj)
    if orig is None:
        print(f"{ESSAI} : pas de sauvegarde d'origine, laissé")
        return False
    obj.save_typetree(orig)
    nb._ecrits[(bundle, obj.path_id)] = orig
    sheet = cpb.original(bundle, obj, orig["inlineSheet"]["m_PathID"])
    if sheet is not None:
        t.styles.sh, t.styles.changed = sheet, True
        t.styles.save()
    nb._dirty.add(bundle)
    print(f"{ESSAI} : remis d'origine (ancien essai)")
    return True


def cmd_appliquer():
    change = retirer_essai()
    o = ouvrir(MODELE)
    if o is None:
        print(f"{MODELE} : introuvable (renommé par une mise à jour ?), ignoré")
        if change:
            nb.save_all()
        return
    t = o[3]
    if any(t.name(r) == nom_racine() for r in hauts(t)):
        print(f"{MODELE} : déjà appliqué")
    else:
        vieux = hauts(t)
        for r in vieux:
            t.remove(r)
        msg = poser(t)
        print(f"{MODELE} : {msg}" + (" ; ancienne version remplacée" if vieux else ""))
        if "introuvable" in msg:
            if change:
                nb.save_all()
            return
        enregistrer(o)
        change = True
    if change:
        nb.save_all()
    etait = os.path.exists(MARKER)
    if not nb.DRY_RUN:
        with open(MARKER, "w", encoding="utf-8") as f:
            json.dump({"actif": True}, f)
    # photos des stades + stade générique : déjà posés par club_page_bas s'il est actif (alors rien à refaire ; le fond
    # des pages n'est pas repeint)
    if not etait and not os.path.exists(os.path.join(backup.BACKUP_DIR, "club_page_bas.actif")):
        cpb.photos_stades()
        fonds_jeu.ecrire(stade=True, a_blanc=nb.DRY_RUN)


def cmd_retirer():
    if os.path.exists(MARKER) and not nb.DRY_RUN:
        os.remove(MARKER)
    change = retirer_essai()
    o = ouvrir(MODELE)
    if o is not None and nos(o[3]):
        for r in hauts(o[3]):
            o[3].remove(r)
        enregistrer(o)
        print(f"{MODELE} : fond du stade retiré")
        change = True
    if change:
        nb.save_all()
    else:
        print("rien à retirer")
    if not os.path.exists(os.path.join(backup.BACKUP_DIR, "club_page_bas.actif")):
        fonds_jeu.ecrire(a_blanc=nb.DRY_RUN)   # stade générique retiré (club_page_bas inactif)


def cmd_etat():
    o = ouvrir(MODELE)
    if o is None:
        print(f"{MODELE} : introuvable")
        return
    n = [o[3].name(r) for r in hauts(o[3])]
    print(f"{MODELE} : " + (f"appliqué ({', '.join(n)} ; version actuelle {nom_racine()})" if n else "d'origine"))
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
            print("fond du stade en match : non activé, rien à faire")
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    sys.modules.setdefault("stade_match", sys.modules[__name__])
    main(sys.argv[1:])
