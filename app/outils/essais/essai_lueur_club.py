"""ESSAI : lueur aux couleurs du club en haut des pages, qui part du coin en haut à gauche.

Le joueur (2026-12-10, capture d'un écran Club) : une lueur douce de la couleur du club, liée à la barre du haut, qui
descend dans la page ; écrans sans club = son club, page d'un autre club / joueur d'un autre club = la couleur de ce
club. FM fait déjà ce choix dans SecondaryNavigationBar : #EntityGradient (BindableSwitchElement sur
gameworldsubtabsandbookmarks.CurrentViewedEntityType, remappers vers CurrentViewedPlayer / Club / Comp…) choisit un
SIGradient (fonction 9f612110 : chemin de couleur + opacité début / fin 0,34 -> 0,16, de gauche à droite).
v1 (VUE, rien) : copie sous la barre, dans SecondaryNavigationBar : coupée par la barre ou cachée par le fond des pages.
v2 : la même copie d'ORIGINE (couleurs_interface « barre2 » aplatit celle de la barre) en 1er enfant du cadre de chaque
page (Card-frame / background_image des modèles de theme_fond.SITES, sauf HORS_THEME) : au-dessus de l'image de fond,
sous le contenu ; absolue en haut à gauche, hauteur HAUTEUR px, clics ignorés, sans les textures ; chaque dégradé :
direction DIRECTION (coin en haut à gauche = couleur de fin, supposé), opacité 0 -> FORCE. Les chemins
gameworldsubtabsandbookmarks.* sont supposés lisibles hors de la barre (PAS vu).
v2 VUE : rien (fiche joueur). v3 = DIAGNOSTIC, dans chaque cadre : bande ROUGE (aplat, 8 px, bord gauche, toute la
hauteur : la place se voit-elle ?) ; bande VERTE = dégradé de ton club seul (human.team.club, direction 1 connue,
8 px à côté : la fonction marche-t-elle dans la page ?) ; lueur = copie entière, direction 1 (gauche -> droite),
opacité 0,9 -> 0,3 (forte : les chemins gameworldsubtabsandbookmarks.* se lisent-ils ?).
Menu Outils FM.bat (jeu fermé) : 124. Usage : essai_lueur_club.py appliquer [--dry-run] | retirer [--dry-run]
"""
import os
import struct
import sys

ICI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(os.path.dirname(ICI), "commun"))
import chemins  # noqa: E402,F401
import arbre as sm  # noqa: E402
import notes_au_lieu_des_libelles as nb  # noqa: E402
from hierarchie_pyramide import ouvrir  # noqa: E402
from club_page_bas import original  # noqa: E402
from notes_installations import decode_args, encode_args  # noqa: E402

# réglages (changer un réglage -> augmenter VERSION)
VERSION = 3
HAUTEUR = 420          # px depuis le haut de la page
FORCE = 0.90           # opacité au départ (v2 : 0,40 dans le coin)
FORCE_FIN = 0.30       # opacité à la fin (v2 : 0)
DIRECTION = 1          # GradientDirection : 0 haut -> bas, 1 gauche -> droite, 3 coin haut gauche (supposé, v2)
DIAG = True            # v3 : bandes rouge (aplat) et verte (dégradé de ton club seul) au bord gauche
BANDE = 8              # px
ROUGE = (1.0, 0.0, 0.0, 0.8)
SEUL = "Club"          # SIGradient human.team.club de #EntityGradient
BARRE = "SecondaryNavigationBar"
SOURCE = "EntityGradient"
# cadres des pages (theme_fond.SITES sans HORS_THEME)
PAGES = ("FigmaBaseSiteTemplate", "FigmaBaseSiteMultiGridTemplate",
         "FigmaBaseToolTemplate", "FigmaBaseToolTabbedTemplate", "FigmaBaseToolHeaderTemplate",
         "FigmaBaseToolTabbedHeaderTemplate", "FigmaBaseToolMultiGridTemplate", "FigmaBaseReportTabbedTemplate",
         "FigmaFullscreenBlockTemplate", "OnlineManagerAndGameStatus", "OnlineManagerAndGameStatusFullscreen",
         "ContractNegotiationToolTemplate", "RecruitmentScreen", "ClubScreen", "NationalPoolScreen", "NationScreen")
CADRES = ("Card-frame", "background_image")
PREFIXE = "UIPickerLueurClub"
NOM = f"{PREFIXE}-v{VERSION}"
CLASSE = f"uipicker-essai-lueur-club-v{VERSION}"
FN_DEGRADE = "9f6121106098fd4478470df83d3e70ee"
TEXTURE = "global-nav_secondary-texture-entity-viewer"
IGNORE = 1
for k, v in {"position": (131102, 7), "left": (131089, 3), "top": (131104, 3), "width": (131105, 3),
             "height": (131087, 3)}.items():
    sm.PROPRIETES.setdefault(k, v)


def lueurs(t):
    return [r for r in t.walk() if t.name(r).startswith(PREFIXE)]


def cadres(t):
    return [r for r in t.walk() if t.name(r) in CADRES and "ImageKind" in t.sd(r)]


def _opacites(sd, a0, a1):
    f = sd["BindGradientFunc"]
    args = decode_args(f["m_inputs"]["m_variable"]["m_argumentBytes"])
    args[1][1] = struct.pack("<f", a0)
    args[2][1] = struct.pack("<f", a1)
    f["m_inputs"]["m_variable"]["m_argumentBytes"] = encode_args(args)


def _enregistrer(o):
    bundle, obj, tt, t = o
    t.styles.save()
    t.finish()
    obj.save_typetree(tt)
    nb._dirty.add(bundle)


def source():
    """(arbre, styles) de SecondaryNavigationBar d'origine et rid de #EntityGradient, ou None"""
    o = ouvrir(BARRE)
    if o is None:
        return None
    bundle, obj = o[0], o[1]
    orig = original(bundle, obj)
    if orig is None:
        return None
    src = sm.Tree(orig)
    st = sm.Styles.__new__(sm.Styles)
    st.sh = original(bundle, obj, orig["inlineSheet"]["m_PathID"])
    s = next((r for r in src.walk() if src.name(r) == SOURCE), None)
    return (src, st, s) if s is not None else None


def poser(t, src, st, s, cadre):
    lueur = t.clone(s, cadre, 0, src=src)
    t.styles.copy_from(st, t, lueur)
    for r in list(t.walk(lueur)):   # textures (diagonales de FM) : pas dans la lueur
        if r in t.refs and TEXTURE in (t.elem(r).get("m_Classes") or []):
            t.remove(r)
    n = 0
    for r in t.walk(lueur):
        sd = t.sd(r)
        if "pickingMode" in sd:   # sans le drapeau à 1, FM garde la valeur par défaut (technique.md § Pièges)
            sd["pickingMode"] = IGNORE
            sd["pickingMode_UxmlAttributeFlags"] = 1
        f = sd.get("BindGradientFunc")
        if isinstance(f, dict) and f["m_target"]["m_guid"] == FN_DEGRADE:
            _opacites(sd, FORCE, FORCE_FIN)
            sd["GradientDirection"] = DIRECTION
            n += 1
    t.sd(lueur)["name"] = NOM
    t.elem(lueur)["m_Classes"] = [c for c in (t.elem(lueur).get("m_Classes") or []) if c != "flex-grow-class"] + [CLASSE]
    t.styles.style(t, lueur, {"position": "absolute", "left": 0, "top": 0, "width": {"unit": 2, "value": 100.0},
                              "height": {"unit": 1, "value": float(HAUTEUR)}})
    if DIAG:
        bande = {"position": "absolute", "top": 0, "width": BANDE, "height": {"unit": 2, "value": 100.0}}
        vert = next(r for r in src.walk(s) if src.name(r) == SEUL and "BindGradientFunc" in src.sd(r))
        rouge = next(r for r in src.walk(s) if src.name(r) == "ClubGradientTdd")
        for i, (r_src, nom) in enumerate(((rouge, "rouge"), (vert, "vert"))):
            b = t.clone(r_src, cadre, 1 + i, src=src)
            t.styles.copy_from(st, t, b)
            for k in list(t.children(b)):
                t.remove(k)
            sd = t.sd(b)
            sd["name"] = f"{NOM}-{nom}"
            sd["pickingMode"], sd["pickingMode_UxmlAttributeFlags"] = IGNORE, 1
            css = dict(bande, left=i * BANDE)
            if nom == "rouge":
                css["background-color"] = ROUGE
            else:
                _opacites(sd, 1.0, 1.0)
                sd["GradientDirection"] = 1
            t.elem(b)["m_Classes"] = [CLASSE]
            t.styles.style(t, b, css)
    return n


def retirer_de(modele, garder=None):
    """retire les lueurs (sauf la version garder) ; True si le modèle a changé"""
    o = ouvrir(modele)
    if o is None:
        return False
    t = o[3]
    rs = [r for r in lueurs(t) if t.name(r) != garder]
    for r in rs:
        t.remove(r)
    if rs:
        _enregistrer(o)
    return bool(rs)


def appliquer():
    msgs = []
    if retirer_de(BARRE):
        msgs.append(f"{BARRE} : essai v1 retiré")
    src = source()
    if src is None:
        nb.save_all()
        return msgs + [f"{BARRE} : #{SOURCE} d'origine introuvable (sauvegarde ou jeu changé), rien posé"]
    poses, n = [], 0
    for modele in PAGES:
        o = ouvrir(modele)
        if o is None:
            msgs.append(f"{modele} : introuvable, ignoré")
            continue
        t = o[3]
        cs = cadres(t)
        if not cs:
            msgs.append(f"{modele} : cadre introuvable, ignoré")
            continue
        change = False
        for r in [x for x in lueurs(t) if not t.name(x).startswith(NOM)]:   # anciennes versions
            t.remove(r)
            change = True
        for c in cs:
            if any(t.name(k) == NOM for k in t.children(c)):
                continue
            n = poser(t, *src, c)
            change = True
            poses.append(modele)
        if change:
            _enregistrer(o)
    nb.save_all()
    if poses:
        msgs.append(f"lueur du club en haut des pages : {len(poses)} cadre(s) ({', '.join(sorted(set(poses)))}), "
                    f"{n} dégradés, {HAUTEUR} px, {round(FORCE * 100)} -> {round(FORCE_FIN * 100)} %, v{VERSION}"
                    + (" + bandes de diagnostic rouge / verte au bord gauche" if DIAG else ""))
    return msgs


def retirer():
    msgs = [f"{m} : lueur du club retirée" for m in (BARRE,) + PAGES if retirer_de(m)]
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
    main(sys.argv[1:])
