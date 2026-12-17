"""ESSAI (2026-12-17) : en match, pendant les temps faibles (écran des tuiles), photo du stade de l'équipe à domicile
en fond, à la place du fond uni, sous un voile sombre (on la distingue sans la voir en plein).

Même procédé que la page club (club_page_bas) : de bas en haut, aplat couleur du club, stade générique (notre
placeholder, clubs sans photo), photo du club (dossier graphics, stades_photos.py) ; ici avec match.HomeTeam.
v1 : calque dans #OverviewTiles (OverviewPrototype) : bandes noires en haut et en bas.
v2 : racine d'OverviewPrototype remontée sous le bandeau : l'écran des tuiles est dessiné APRÈS le bandeau du haut
     (OverviewHeader, autre panneau) -> le calque passait par-dessus le score et les boutons ; opacité sur le tout.
v3 : calque dans OverviewHeader (1er enfant de la racine, dessiné avant tout le reste), descendu sur tout l'écran
     (HAUTEUR) ; photo pleine + voile sombre VOILE par-dessus. OverviewPrototype remis d'origine (plus touché).
OverviewHeader est aussi écrit par match_haut : ici, seulement nos éléments ajoutés / retirés par nom.
Le stade générique et les photos viennent de club_page_bas (de base) : sans lui, texture d'origine du jeu.

Menu Outils FM.bat (jeu fermé) : 124. Usage : essai_stade_match.py appliquer [--dry-run] | retirer [--dry-run]
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "commun"))
import chemins  # noqa: E402,F401  (dossiers des catégories : les scripts s'importent entre eux)
import notes_au_lieu_des_libelles as nb  # noqa: E402
import sauvegarde_originaux as backup  # noqa: E402
import arbre as sm  # noqa: E402
from arbre import Tree, Styles  # noqa: E402
from notes_installations import first, decode_args, encode_args, _enc_varint  # noqa: E402
from elements import types_ref_manquants  # noqa: E402
import club_page_bas as cpb  # noqa: E402

# =====================================================================================================
#  RÉGLAGES
# =====================================================================================================
VOILE = (0.05, 0.06, 0.08, 0.82)   # couleur sombre posée sur la photo (dernier chiffre : 0 = photo nette, 1 = noir)
# (v3 : 0.72 vu en jeu, plein écran OK, « encore plus sombre » -> v4 : 0.82)
EQUIPE = "match.HomeTeam."   # équipe dont on montre le stade (à domicile)
# hauteur du calque (px FM) depuis le haut de l'écran : plus que l'écran dans tous les modes (Large / Medium / Small) ;
# le bas qui dépasse est coupé par l'écran
HAUTEUR = 1500
# =====================================================================================================

MATCH = os.path.join(nb.AA, "ui-visualtreeassets_assets_matchvisualtreeassetpreload.bundle")
nb.BUNDLES[:] = [MATCH] + [b for b in nb.BUNDLES if b != MATCH]   # sources (logo du club, couleur) : gameworld
MODELE = "OverviewHeader"
ANCIEN = "OverviewPrototype"   # v1 / v2 : remis d'origine
VERSION = 4
PREFIXE = "UIPickerStadeMatch"
NOM = f"{PREFIXE}-v{VERSION}"
PLEIN = {"position": "absolute", "left": 0, "top": 0, "right": 0, "bottom": 0,
         "width": cpb.POURCENT(100), "height": cpb.POURCENT(100)}


def ouvrir(modele):
    bundle, obj, tt = nb.find_vta(modele)
    if tt is None:
        return None
    t = Tree(tt)
    t.styles = Styles(bundle, tt)
    return bundle, obj, tt, t


def nos(t):
    return [r for r in t.walk() if t.name(r).startswith(PREFIXE)]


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
    """VisualElement vide (copie de #Empty d'OverviewPrototype)"""
    r = t.clone(modele, parent, index, src=s)
    t.elem(r)["m_Classes"] = []
    t.elem(r)["m_RuleIndex"] = -1
    t.sd(r)["name"], t.sd(r)["name_UxmlAttributeFlags"] = "", 0
    return r


def poser(t):
    proto = ouvrir(ANCIEN)
    s = proto and proto[3]
    vide = s and first(s, lambda r: s.name(r) == "Empty")
    visible = first(t, lambda r: t.name(r) == "SIVisible_GameStarted")
    if vide is None or visible is None:
        return "#Empty (OverviewPrototype) / #SIVisible_GameStarted introuvables (le jeu a changé ?)"
    racine = t.parent[visible]
    # visible seulement en Overview (temps faibles) : jamais sur la vue du match
    seul = t.clone_shallow(visible, racine, 0)   # 1er enfant : dessiné sous le bandeau et sous l'écran des tuiles
    t.elem(seul)["m_Classes"] = []
    t.elem(seul)["m_RuleIndex"] = -1
    sd = t.sd(seul)
    sd["name"], sd["name_UxmlAttributeFlags"] = NOM, 1
    sd["Binding"]["m_kind"] = 1
    sd["Binding"]["m_direct"]["Path"]["m_path"] = "match.IsInOverview"
    sd["InvertDirectBinding"], sd["InvertDirectBinding_UxmlAttributeFlags"] = 0, 1
    t.styles.style(t, seul, {"position": "absolute", "left": 0, "right": 0, "top": 0, "height": HAUTEUR,
                             "width": cpb.POURCENT(100), "overflow": "hidden"})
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
    voile = _vide(t, s, vide, cadre)   # dernier enfant : par-dessus la photo
    t.styles.style(t, voile, {**PLEIN, "background-color": VOILE})
    for r in t.walk(seul):
        t.sd(r)["pickingMode"] = 1   # Ignore : les clics passent au bandeau et aux tuiles
        t.sd(r)["pickingMode_UxmlAttributeFlags"] = 1
    return f"photo du stade à domicile en fond de l'écran des tuiles (voile {VOILE[3]})"


def enregistrer(o):
    bundle, obj, tt, t = o
    t.finish()
    t.styles.save()
    for n in types_ref_manquants(obj, tt):
        print(f"{t.tt['m_Name']} : type {n} déclaré dans le bundle (recopié)")
    obj.save_typetree(tt)
    nb._ecrits[(bundle, obj.path_id)] = tt
    nb._dirty.add(bundle)


def retirer_ancien():
    """v1 / v2 dans OverviewPrototype : modèle (et feuille) d'origine remis"""
    o = ouvrir(ANCIEN)
    if o is None or not nos(o[3]):
        return False
    bundle, obj, tt, t = o
    orig = cpb.original(bundle, obj)
    if orig is None:
        print(f"{ANCIEN} : pas de sauvegarde d'origine, laissé")
        return False
    obj.save_typetree(orig)
    nb._ecrits[(bundle, obj.path_id)] = orig
    sheet = cpb.original(bundle, obj, orig["inlineSheet"]["m_PathID"])
    if sheet is not None:
        t.styles.sh, t.styles.changed = sheet, True
        t.styles.save()
    nb._dirty.add(bundle)
    print(f"{ANCIEN} : remis d'origine (essai v1 / v2)")
    return True


def appliquer():
    change = retirer_ancien()
    o = ouvrir(MODELE)
    if o is None:
        print(f"{MODELE} : introuvable, ignoré")
    elif any(o[3].name(r) == NOM for r in nos(o[3])):
        print(f"{MODELE} : déjà appliqué")
    else:
        t = o[3]
        for r in hauts(t):
            t.remove(r)
        msg = poser(t)
        print(f"{MODELE} : {msg}")
        if "introuvable" not in msg:
            enregistrer(o)
            change = True
        if not os.path.exists(os.path.join(backup.BACKUP_DIR, "club_page_bas.actif")):
            print("(club_page_bas pas actif : ni photos des stades ni stade générique posés)")
    if change:
        nb.save_all()


def retirer():
    change = retirer_ancien()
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


def main(argv):
    if "--dry-run" in argv:
        nb.DRY_RUN = True
    argv = [a for a in argv if a != "--dry-run"]
    fn = {"appliquer": appliquer, "retirer": retirer}.get(argv[0] if argv else "")
    if fn is None:
        sys.exit(__doc__)
    fn()


if __name__ == "__main__":
    sys.modules.setdefault("essai_stade_match", sys.modules[__name__])
    main(sys.argv[1:])
