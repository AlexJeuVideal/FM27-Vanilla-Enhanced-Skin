"""ESSAI : centre des données (Data Hub) lisible : têtes sur les nuages de points, axes nommés, grands graphiques.

Le joueur (2026-12-22) : « ça manque de façon de voir où est ton joueur sur les graphs », jamais les têtes, tout est flou ;
nom au SURVOL. Maquettes divers\\maquettes\\centre_donnees\\. Constat : dans les tuiles, FM coupe les noms des axes
(DisableAxisLabels 1) et les mots des coins (ShowQuadrantLabels 0), et montre nos joueurs par un carré violet de 8 px.
v1 : - point de FM du grand graphique (ScatterChartPlayerTeamGeometry) : tête cerclée de jaune (nos joueurs), logo cerclé
       (notre équipe), petit point gris pour les autres joueurs ; son infobulle de FM garde nom, club et les 2 stats ;
     - tuiles 4x4 et 8x4 : ce même point, mots des coins ; 4x4 : axes nommés, graphique qui prend toute la place ;
     - tuiles 2x2 / 4x2 (graphique de ~60-95 px) : nos joueurs en rond jaune plus gros, les autres pâlis ;
     - mots des coins sur fond sombre ; radar 4x4 : tête du joueur et légende (joueur / moyenne) ;
     - onglets Équipe et Joueurs : 2 colonnes en Petit, 3 en Moyen / Grand, tuiles plus hautes (312 -> 440) ;
     - graphique ouvert : légende sous le titre.
v1 VUE : nuages bons ; cercles trop larges et tête décalée (PlayerPortraitCell du nuage = cellule de tableau, tête de 24 px ;
  2 modèles FM portent ce nom), radars 4x4 écrasés par la légende (#radar-content = une rangée).
v2 : photo (PersonPicture) pile dans un cercle de 32 px à la couleur d'ACCENT du thème (classe FM ci-dessous) ; radars : légende
  retirée (FM n'y dessine que l'équipe / le joueur, pas la moyenne), nom sous la tête, noms des stats sur 2 lignes.
v2 VUE (Grand) : cercles et radars bons ; onglets Équipe / Joueurs / Coups de pied arrêtés écrasés.
v3 : GridSelector.FixedElementSize = LARGEUR d'une tuile, pas sa hauteur (qui suit le contenu) ; en Grand, colonnes calculées
  par FM (DynamicColumnsNumber). Hauteur donnée par une règle « .bloc .tile-content ». Coups de pied arrêtés : rangée de 4 à 6
  cases en Grand (ui-tileslayouts), tuiles plus larges ; petites tuiles (312 de haut) : mots des coins cachés.
Seul à toucher ces modèles : repart toujours de l'original, retirer le remet.
Menu Outils FM.bat (jeu fermé) : 124. Usage : essai_data_hub.py appliquer [--dry-run] | retirer [--dry-run]
"""
import copy
import functools
import os
import sys

_O = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path[:0] = [os.path.join(_O, "commun"), os.path.join(_O, "club")]
import chemins  # noqa: E402,F401
import notes_au_lieu_des_libelles as nb  # noqa: E402
import arbre as sm  # noqa: E402
from arbre import make_visible  # noqa: E402
from elements import copy_usings, first, move, plain, typ, visible_model  # noqa: E402
import moteur_photos as mp  # noqa: E402
from notes_installations import text_direct, text_static  # noqa: E402
import UnityPy  # noqa: E402

for _k, _v in {"width": (131105, 3), "height": (131087, 3), "min-width": (131097, 3), "min-height": (131096, 3),
               "max-height": (131094, 3), "position": (131102, 7), "left": (131089, 3), "top": (131104, 3),
               "right": (131103, 3), "justify-content": (131088, 7), "align-items": (131073, 7),
               "align-self": (131074, 7), "flex-direction": (131083, 7), "margin-top": (131093, 3),
               "margin-left": (131091, 3), "margin-right": (131092, 3), "opacity": (458767, 2), "white-space": (65552, 7),
               **{f"padding-{c}": (i, 3) for c, i in (("bottom", 131098), ("left", 131099), ("right", 131100), ("top", 131101))},
               "rayon-hg": (458764, 3), "rayon-hd": (458765, 3),
               "rayon-bg": (458759, 3), "rayon-bd": (458760, 3), "hauteur-mot-cle": (131087, 1)}.items():
    sm.PROPRIETES.setdefault(_k, _v)

# =====================================================================================================
#  RÉGLAGES MODIFIABLES (changer un réglage -> augmenter VERSION)
# =====================================================================================================
TETE = 32                             # px, cercle compris (v1 VUE à 44 : trop large)
CERCLE = 2                            # px
ACCENT = "scattergraph_simple_geometry_highlighted"   # classe FM : fond = --colours-base-purple-base = l'accent du thème
FOND_TETE = (0.05, 0.06, 0.08, 1.0)
STAT_LARGEUR, STAT_HAUTEUR = 84, 32   # px : nom d'une stat autour du polygone, 2 lignes (FM : 55, une ligne coupée)
POINT = 8                             # px : autres joueurs
POINT_OPACITE = 0.6
HAUTEUR_TUILE = 440                   # px, onglets Équipe / Joueurs (FM : selon le contenu, ~290)
# (colonnes, largeur d'une tuile ; 16 px entre elles) ; FM : 3 / 4 / automatique, 312. Grand : None = automatique
ONGLETS = {"12x8": (2, 468), "16x8": (3, 412), "20x8": (None, 470)}
CPA_LARGEUR = 390                     # px, coups de pied arrêtés en Grand (FM : 312) ; 4 tuiles
CPA_CASES = 6                         # hauteur de leur rangée en Grand (FM : 4)
GRAPHE_MIN = 100                      # px : tuile 4x4 des autres écrans (312 px de haut)
FOND_MOT = (0.05, 0.06, 0.08, 0.72)   # fond des mots des coins
# =====================================================================================================

VERSION = 3
PREFIXE = "UIPickerDataHub"
CLASSE_PREFIXE = "uipicker-essai-data-hub-v"
CLASSE = f"{CLASSE_PREFIXE}{VERSION}"
POINT_GRAND, POINT_SIMPLE = "ScatterChartPlayerTeamGeometry", "ScatterChartPlayerTeamSimpleGeometry"
GUID_POINT_GRAND = "9b212ec041b6b004c8d0fb1916bb79e5"
TYPE_EQUIPE = 1145176088
MOTS = "uipicker-data-hub-mots"
AUTO = 2   # StyleValueKeyword.Auto


class Introuvable(Exception):
    pass


@functools.lru_cache(None)
def _origine(chemin):
    return {o.path_id: o for o in UnityPy.load(chemin).objects}


def original(bundle, obj, path_id=None):
    """comme club_page_bas.original, bundle d'origine chargé une seule fois (15 modèles)"""
    p = nb.backup.backup_path(bundle)
    o = _origine(p).get(path_id or obj.path_id) if os.path.exists(p) else None
    return o.read_typetree() if o is not None else None


mp.original = original


def un(t, pred, quoi):
    r = first(t, pred)
    if r is None:
        raise Introuvable(quoi)
    return r


def est(t, r, fin):
    return typ(t, r).endswith("." + fin)


def alias(t, r):
    return t.elem(r).get("m_TemplateAlias") or ""


def source(modele):
    o = mp.ouvrir(modele, depart_original=True)
    if o is None:
        raise Introuvable(modele)
    return o[3]


def rond(t, r, cote, fond=None):
    css = {"width": cote, "height": cote, "min-width": cote, "min-height": cote, "flex-shrink": 0, "overflow": "hidden",
           "align-items": "center", "justify-content": "center",
           **{f"rayon-{c}": cote / 2 for c in ("hg", "hd", "bg", "bd")},
           **{f"border-{c}-width": 0 for c in ("top", "right", "bottom", "left")}}
    if fond:
        css["background-color"] = fond
    t.styles.style(t, r, css)


def cercle(t, parent, index, cote, nom):
    """rond à la couleur d'accent (classe FM) > rond sombre plus petit ; renvoie (dehors, dedans)"""
    dehors = plain(t, parent, index, ["flex-no-shrink-class", ACCENT], nom)
    dedans = plain(t, dehors, None, [], nom + "Fond")
    for e in (dehors, dedans):
        t.elem(e)["m_RuleIndex"] = -1
    rond(t, dehors, cote)
    rond(t, dedans, cote - 2 * CERCLE, FOND_TETE)
    return dehors, dedans


def aiguillage(t, chemin):
    """BindableSwitchElement « <chemin>.UniqueId == highlightteam.UniqueId » (0 : les autres, 1 : nous)"""
    def ok(r):
        b = t.sd(r).get("Binding")
        return (est(t, r, "BindableSwitchElement") and isinstance(b, dict) and b.get("m_kind") == 2
                and nb.paths_in(b["m_visualFunction"]["m_inputs"]["m_variable"]["m_argumentBytes"])[:1]
                == [chemin + ".UniqueId"] and len(t.children(r)) == 2)
    return un(t, ok, f"aiguillage {chemin}")


def bouton_fiche():
    """(arbre, SIButton) de la cellule PlayerPortraitCell du nuage : clic = fiche du joueur. 2 modèles FM ont ce nom"""
    for b in nb.BUNDLES:
        for o in nb.env_of(b).objects:
            if o.type.name == "MonoBehaviour" and o.peek_name() == "PlayerPortraitCell":
                tt = o.read_typetree()
                if "m_VisualTree" not in tt:
                    continue
                s = sm.Tree(tt)
                s.styles = sm.Styles(b, tt)
                r = first(s, lambda r: s.name(r) == "CellButton")
                if r is not None:
                    return s, r
    raise Introuvable("PlayerPortraitCell > #CellButton")


def tete(t, parent, index, joueur):
    """cercle d'accent > bouton de FM (fiche du joueur) > photo de FM ; joueur = chemin de la personne"""
    dehors, dedans = cercle(t, parent, index, TETE, f"{PREFIXE}Tete")
    g = source(POINT_GRAND)
    rm = t.clone(g.parent[un(g, lambda r: alias(g, r) == "PlayerPortraitCell", "PlayerPortraitCell")], dedans, src=g)
    for c in list(t.children(rm)):
        t.remove(c)
    modele = t.sd(rm)["Mappings"]
    pers = next(m for m in modele if m["from"] == "binding")
    equipe = next(m for m in modele if m["from"] == "reportcontextteam")
    pers["to"]["m_path"] = joueur
    t.sd(rm)["Mappings"] = [pers, {**copy.deepcopy(pers), "from": "person"},
                            {**copy.deepcopy(equipe), "from": "team", "to": {"m_path": joueur + ".team"}, "type": {"id": TYPE_EQUIPE}}]
    cote = TETE - 2 * CERCLE
    taille = {"width": cote, "height": cote, "flex-shrink": 0}
    s, b = bouton_fiche()
    bt = t.clone(b, rm, src=s)
    t.styles.copy_from(s.styles, t, bt)
    for c in list(t.children(bt)):
        t.remove(c)
    t.sd(bt)["name"] = f"{PREFIXE}Bouton"
    t.elem(bt)["m_Classes"] = []
    t.styles.style(t, bt, {**taille, "min-width": 0, "min-height": 0,
                           **{f"{q}-{c}{f}": 0 for c in ("top", "right", "bottom", "left")
                              for q, f in (("padding", ""), ("margin", ""), ("border", "-width"))}})
    i = source("ScatterChartPlayerTeamGeometryTooltip")
    ph = un(i, lambda r: alias(i, r) == "PersonPicture", "PersonPicture")
    photo = t.clone(ph, bt, src=i)
    copy_usings(t, i, ph)
    t.elem(photo)["m_RuleIndex"] = -1
    t.styles.style(t, photo, taille)
    return dehors


# ---------- un modèle = une fonction ----------
def point_grand(t):
    joueur = aiguillage(t, "person.team")
    autre, nous = t.children(joueur)
    t.styles.style(t, autre, {"width": POINT, "height": POINT, "opacity": POINT_OPACITE})
    t.remove(nous)
    tete(t, joueur, 1, "data.Player")
    # équipes : même aiguillage que le petit point de FM ; logo nu pour les autres, cerclé pour nous
    s = source(POINT_SIMPLE)
    logo = un(t, lambda r: alias(t, r) == "TeamIcon24px", "TeamIcon24px")
    boite = t.parent[logo]
    sw = t.clone(aiguillage(s, "team"), boite, 0, src=s)
    sm.no_styles(t, sw)
    for c in list(t.children(sw)):
        t.remove(c)
    for n in range(2):
        c = plain(t, sw, None, [], f"{PREFIXE}Equipe{n}")
        t.elem(c)["m_RuleIndex"] = -1
        t.styles.style(t, c, {"align-items": "center", "justify-content": "center"})
        if n:
            move(t, logo, cercle(t, c, None, 34, f"{PREFIXE}Logo")[1])
        else:
            t.clone(logo, c)


def point_simple(t):
    for chemin in ("person.team", "team"):
        autre, nous = t.children(aiguillage(t, chemin))
        t.styles.style(t, autre, {"opacity": POINT_OPACITE})
        t.elem(nous)["m_RuleIndex"] = -1   # garde la classe d'accent de FM
        rond(t, nous, 14)
        t.styles.style(t, nous, {"position": "absolute", "left": -2, "top": -2})   # boîte de FM : 10 px


def graphe(t):
    return un(t, lambda r: est(t, r, "FMScatterChart"), "FMScatterChart")


def noms_axes(t, g):
    """xName / yName lus par l'infobulle du grand point : BindingRemapper du graphique ouvert de FM"""
    s = source("ScatterGraphBlock_12x8")
    rm = t.clone_shallow(first(t, lambda r: est(t, r, "BindingRemapper")), t.parent[g], t.children(t.parent[g]).index(g))
    sg = graphe(s)
    t.sd(rm)["Mappings"] = copy.deepcopy(s.sd(s.parent[sg])["Mappings"])
    t.sd(rm)["name"] = f"{PREFIXE}Axes"
    t.elem(rm)["m_Classes"] = ["flex-grow-class"]
    t.elem(rm)["m_RuleIndex"] = -1
    move(t, g, rm)


def grand_point(t):
    g = graphe(t)
    d = t.sd(g)
    d["DataPointTemplate"]["m_AssetGUID"] = GUID_POINT_GRAND
    d["ShowQuadrantLabels"], d["ShowQuadrantLabels_UxmlAttributeFlags"] = 1, 1
    noms_axes(t, g)


def tuile_4x4(t):
    grand_point(t)
    boite = un(t, lambda r: t.name(r) == "scatter_chart", "#scatter_chart")
    texte = un(t, lambda r: t.name(r) == "text" and t.binding(r, "TextBinding") == "graph.PerformanceSummary", "résumé")
    parent = t.parent[boite]
    t.styles.style(t, boite, {"hauteur-mot-cle": AUTO, "flex-grow": 1, "flex-shrink": 1, "flex-basis": 0,
                              "min-height": GRAPHE_MIN, "margin-bottom": 0})
    t.elem(boite)["m_Classes"] = [c for c in t.elem(boite)["m_Classes"] if c != "flex-no-shrink-class"]
    for chemin, avant, css in (("graph.YaxisData.StatNameLabel", 0, {"margin-bottom": 2}),
                               ("graph.XaxisData.StatNameLabel", 1, {"margin-top": 2, "margin-bottom": 6,
                                                                    "align-self": "flex-end"})):
        r = text_direct(t, texte, parent, chemin, t.children(parent).index(boite) + avant)
        t.sd(r)["name"] = f"{PREFIXE}{'X' if avant else 'Y'}"
        t.elem(r)["m_Classes"] = ["body-sm", "global-text-primary", "sitext-hover-cursor"]
        t.elem(r)["m_RuleIndex"] = -1
        t.styles.style(t, r, {"flex-shrink": 0, **css})
    t.styles.style(t, texte, {"max-height": 36, "flex-shrink": 0, "margin-bottom": 0})


def mots_coins(t):
    t.elem(marque(t))["m_Classes"] = list(t.elem(marque(t)).get("m_Classes") or []) + [MOTS]
    for nom in ("FirstLabel", "SecondLabel"):
        r = un(t, lambda r, nom=nom: t.name(r) == nom, "#" + nom)
        t.styles.style(t, r, {"background-color": FOND_MOT})


def radar_large(t):
    r = un(t, lambda r: t.name(r) == "states-templates-4x4-empty-0", "#states-templates-4x4-empty-0")
    t.styles.style(t, r, {"hauteur-mot-cle": AUTO, "min-height": 200, "flex-shrink": 1})


def radar_4x4(t):
    """tête et nom en haut à droite, hors de la rangée (absolu), seulement si le radar est celui d'un joueur"""
    contenu = un(t, lambda r: t.name(r) == "radar-content", "#radar-content")
    texte = un(t, lambda r: est(t, r, "SIText") and "TextBinding" in t.sd(r), "texte")
    s = source("OnThePitchSpiderGraphBlock")
    vis = t.clone(visible_model(s), contenu, src=s)   # modèle de SIVisible, retiré après copie
    v = make_visible(t, vis, contenu, None, "polygonobservation.Player", f"{PREFIXE}Joueur", [])
    t.remove(vis)
    t.elem(v)["m_RuleIndex"] = -1
    t.styles.style(t, v, {"position": "absolute", "right": 0, "top": 0, "align-items": "flex-end"})
    tete(t, v, None, "polygonobservation.Player")
    n = text_direct(t, texte, v, "polygonobservation.Player.Name")
    t.sd(n)["name"] = f"{PREFIXE}Nom"
    t.elem(n)["m_Classes"] = ["body-sm", "global-text-primary"]
    t.elem(n)["m_RuleIndex"] = -1
    t.styles.style(t, n, {"margin-top": 2})


def etiquette(t):
    """nom de la stat : 2 lignes au lieu d'une ligne coupée à 55 px (nom complet au survol, comme FM)"""
    r = un(t, lambda r: t.name(r) == "Label", "#Label")
    ote = {"spider-chart-comparison-label--truncate", "heading-small-14px"}
    t.elem(r)["m_Classes"] = [c for c in t.elem(r)["m_Classes"] if c not in ote] + ["body-sm"]
    t.styles.style(t, r, {"max-width": STAT_LARGEUR, "max-height": STAT_HAUTEUR, "white-space": "normal"})


def regle(t, cible, pid, valeur):
    """règle « .NOTRE_CLASSE .cible » (descendant) dans la feuille intégrée du modèle, comme salle_trophees.regle"""
    ref = {"m_FileID": 0, "m_PathID": t.tt["inlineSheet"]["m_PathID"]}
    feuilles = t.elem(marque(t)).setdefault("m_Stylesheets", [])
    if ref not in feuilles:
        feuilles.append(ref)
    i = t.styles.add_rule([(pid, "", [valeur])])
    t.styles.sh["m_Rules"][i]["m_ComplexSelectors"] = [{"m_Specificity": 20, "ruleIndex": i, "m_Selectors": [
        {"m_Parts": [{"m_Value": CLASSE, "m_Type": 3}], "m_PreviousRelationship": 0},
        {"m_Parts": [{"m_Value": cible, "m_Type": 3}], "m_PreviousRelationship": 2}]}]


def onglet(taille):
    def f(t):
        d = t.sd(un(t, lambda r: est(t, r, "GridSelector"), "GridSelector"))
        colonnes, largeur = ONGLETS[taille]
        if colonnes:
            d["Columns"] = colonnes
        d["FixedElementSize"] = float(largeur)
        regle(t, "tile-content", sm.PROPRIETES["height"][0], (3, HAUTEUR_TUILE))
    return f


def cpa_grand(t):
    t.sd(un(t, lambda r: est(t, r, "StreamedObjectList"), "StreamedObjectList"))["FixedElementSize"] = float(CPA_LARGEUR)


def sans_mots(t):
    regle(t, MOTS, sm.PROPRIETES["opacity"][0], (2, 0))


GRILLES = os.path.join(nb.AA, "ui-tileslayouts_assets_all.bundle")
CPA_GRILLE = "DataHubSetPieceAnalysisGridComposition-Large"


def grille(retirer):
    """coups de pied arrêtés en Grand : la rangée de tuiles prend 2 cases au texte du dessous (qui prend le reste)"""
    env = UnityPy.load(GRILLES)
    o, tt = next(((o, o.read_typetree()) for o in env.objects
                  if o.type.name == "MonoBehaviour" and o.peek_name() == CPA_GRILLE), (None, None))
    comps = {c["m_elementID"]: c for c in tt["m_gridComponents"]} if tt else {}
    haut, bas = comps.get("TeamReportSetPiecesAnalyticsBlock"), comps.get("SetPieceDataInsights")
    if not haut or not bas or haut["m_location"]["height"] + bas["m_location"]["height"] != 8:
        print(f"{CPA_GRILLE} : autre forme (mise à jour du jeu ?), laissée")
        return
    h = 4 if retirer else CPA_CASES   # 4 = FM
    if haut["m_location"]["height"] == h:
        print(f"{CPA_GRILLE} : " + ("déjà comme FM" if retirer else "déjà appliqué"))
        return
    haut["m_location"]["height"] = haut["m_minSize"]["y"] = haut["m_maxSize"]["y"] = h
    bas["m_location"]["y"], bas["m_location"]["height"], bas["m_minSize"]["y"] = h, 8 - h, 8 - h
    o.save_typetree(tt)
    data = env.file.save(packer="original")
    print(f"{CPA_GRILLE} : " + ("remis comme FM" if retirer else f"fait ({h} cases)"))
    if nb.DRY_RUN:
        print(f"(essai à blanc : rien écrit, {os.path.basename(GRILLES)} ferait {len(data) / 1e6:.2f} Mo)")
    else:
        nb.backup.write_bundle(GRILLES, data)


def bloc(t):
    titre = un(t, lambda r: t.name(r) == "Title" and t.name(t.parent[t.parent[r]]) == "Header", "#Header > #Title")
    resume = un(t, lambda r: t.binding(r, "TextBinding") == "graph.PerformanceSummaryExtended", "résumé")
    r = text_static(t, resume, t.parent[titre], "Cerclé : ton club. En gris ou sans cercle : les autres.")
    t.sd(r)["name"] = f"{PREFIXE}Legende"
    t.elem(r)["m_Classes"] = ["body-sm", "global-text-secondary"]
    t.elem(r)["m_RuleIndex"] = -1


MODELES = [(POINT_GRAND, point_grand), (POINT_SIMPLE, point_simple), ("ScatterGraphTile_4x4", tuile_4x4),
           ("ScatterGraphTile_8x4", grand_point), ("ScatterQuadrantLegend", mots_coins),
           ("SpiderGraph-large", radar_large), ("RadarSpiderGraphTile_4x4", radar_4x4),
           ("SpiderChartColourGradedLabel_14px_Short", etiquette),
           ("ScatterGraphBlock_12x8", bloc), ("ScatterGraphBlock_8x8", bloc)]
MODELES += [(f"{q}AnalyticsBlock_{x}", onglet(x)) for q in ("Team", "Player") for x in ONGLETS]
MODELES += [("TeamReportSetPiecesAnalyticsBlock_20x4", cpa_grand)]
MODELES += [(m, sans_mots) for m in ("TeamReportSetPiecesAnalyticsBlock_8x4", "TeamReportSetPiecesAnalyticsBlock_12x4",
                                     "TeamReportSetPiecesAnalyticsBlock_16x4", "TeamAnalyticsBlock_8x4")]


def marque(t):
    """élément qui porte notre classe : 1er enfant de la racine UXML"""
    return t.children(t.tt["m_VisualTree"]["rid"])[0]


def appliquer():
    liste = []
    for modele, f in MODELES:
        o = mp.ouvrir(modele)
        if o is None:
            print(f"{modele} : introuvable, ignoré")
            continue
        if CLASSE in (o[3].elem(marque(o[3])).get("m_Classes") or []):
            print(f"{modele} : déjà appliqué")
            continue
        o = mp.ouvrir(modele, depart_original=True)
        t = o[3]
        try:
            f(t)
        except Introuvable as e:
            print(f"{modele} : {e} introuvable (mise à jour du jeu ?), laissé comme FM")
            continue
        m = t.elem(marque(t))
        m["m_Classes"] = list(m.get("m_Classes") or []) + [CLASSE]
        print(f"{modele} : fait (v{VERSION})")
        liste.append(o)
    enregistrer(liste)
    grille(False)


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
    for modele, _ in MODELES:
        o = mp.ouvrir(modele)
        if o is None or not any(c.startswith(CLASSE_PREFIXE) for c in o[3].elem(marque(o[3])).get("m_Classes") or []):
            continue
        liste.append(mp.ouvrir(modele, depart_original=True))
        print(f"{modele} : remis comme FM")
    enregistrer(liste)
    grille(True)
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
    sys.modules.setdefault("essai_data_hub", sys.modules[__name__])
    main(sys.argv[1:])
