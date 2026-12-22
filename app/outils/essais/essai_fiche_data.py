"""ESSAI : fiche joueur, bouton « Data » qui remplace tout le gros bloc par les graphiques du joueur.

Le joueur (2026-12-22) : en haut à droite du bloc, au-dessus du polygone, un bouton à bascule ; un clic = écran « purement
data » avec tous les graphiques du poste du joueur, un autre clic = la fiche.
v1 : - écran = le bloc de FM de la page Prestation (PlayerPerformanceDataBlock_16x8) : `AnalysisVisualisations.ObservationsList`,
       liste choisie par FM pour CE joueur, + son menu « Choisir visuels » (joueurs de notre club) ; tuiles
       AnalyticsDynamicDataTile_4x4, donc celles d'essai_data_hub quand il est posé ;
     - bouton = SICheckBox de FM (celui du polygone) sur une variable de session, gardée d'un joueur à l'autre ;
       Large : en haut à droite du bloc ; Moyen / Petit : après les icônes d'Infos ; un 3e, au même coin, dans l'écran Data.
v1 VUE (Moyen) : bouton pas à sa place (collé aux icônes) ; « plus de tuiles : le graphique DIRECT, en grand, et choisir entre
  tous les graphiques ».
v2 : - liste COMPLÈTE de FM (`VisualisationDropDownData`, celle du menu « Choisir visuels ») : une barre de catégories, une barre
       des graphiques de la catégorie (GridSelector de FM, 1er choisi d'office) ; un seul graphique dessous ;
     - ce graphique = le grand de FM (fenêtre ouverte par la tuile) recopié selon son genre ; nuage étiré à toute la place ;
     - boutons des barres = 2 modèles de FM cités par rien, réécrits (`PUCES`) ; retirer les remet ;
     - bouton en haut à droite aussi en Moyen quand le polygone y est (option fiche_medium_colonne).
v2 VUE (Moyen) : barres et place bonnes, MAIS les points des nuages s'accumulaient d'un graphique à l'autre (le joueur : « on voit
  plusieurs fois les têtes ») : FMScatterChart n'efface ses points que DÉBRANCHÉ, jamais quand ses données changent.
v3 : les données d'un graphique ne changent plus jamais : aiguillage sur le n° de la catégorie, puis sur le n° du graphique ; une
     branche = l'élément n° X des listes de FM + VISUEL (3e modèle libre : les grands graphiques), débranchée quand on en sort.
v3 VUE : tous les graphiques VIDES : la racine de VISUEL était un BindingRoot (elle ne reçoit rien du modèle qui l'inclut).
v4 : racine BindingExpect, comme les modèles inclus de FM ; bouton au coin en Petit aussi (l'affichage du joueur).
v4 VUE : « tout fonctionne », mais sélecteurs « pas fous » et rien ne distinguait les polygones des nuages.
v5 : catégories = onglets soulignés ; graphiques = boutons à icône, une couleur par genre (GENRES) ; choisi = plus vif + liseré
     d'accent, sans bouger (la bordure de FM décalait le bouton).
v5 VUE : couleurs bonnes ; Moyen / Grand : polygones coupés (taille fixe), nuages écrasés, nom de l'axe vertical hors du cadre.
v6 : polygone redessiné à la taille de la place (3 affichages), titre et légende dans les coins libres ; nuage : titre dans la colonne de
     gauche, mots des coins resserrés, axe vertical centré dans le cadre.
Posé PAR-DESSUS la fiche (fiche_joueur_plus, fiche_stats90) : tout tient dans une enveloppe, retirer la défait.
Fiche refaite par l'app = bouton parti : relancer le 124.
Menu Outils FM.bat (jeu fermé) : 124. Usage : essai_fiche_data.py appliquer [--dry-run] | retirer [--dry-run]
"""
import copy
import os
import struct
import sys

_O = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path[:0] = [os.path.join(_O, "commun"), os.path.join(_O, "club")]
import chemins  # noqa: E402,F401
import notes_au_lieu_des_libelles as nb  # noqa: E402
from elements import add_using, copy_usings, first, move, plain, typ  # noqa: E402
import essai_data_hub as dh  # noqa: E402  (noms de styles, originaux lus une fois)
import mb_fiche as mb  # noqa: E402
import options  # noqa: E402
import moteur_photos as mp  # noqa: E402
import fiche_stats90 as s90  # noqa: E402
import kinito_consignes_ecran as kc  # noqa: E402  (attacher_feuille)
from notes_installations import text_static  # noqa: E402
from salle_trophees import OP_DIFFERENT, OP_EGAL, visible  # noqa: E402

# =====================================================================================================
#  RÉGLAGES MODIFIABLES (changer un réglage -> augmenter VERSION)
# =====================================================================================================
LARGEUR_CATEGORIE, LARGEUR_GRAPHIQUE = 170, 300   # px, boutons des 2 barres ; FM calcule combien par ligne
HAUTEUR_PUCE = 32
LISERE = 2                                # px d'accent autour du graphique choisi (3 sous la catégorie choisie)
# genre de graphique -> (fond, fond choisi, couleur de l'icône et du trait) ; "" = les autres (zones, tirs...)
GENRES = {"": ((0.17, 0.19, 0.23, 1.0), (0.32, 0.36, 0.43, 1.0), (0.66, 0.70, 0.77, 1.0)),
          "SPIDERCHART": ((0.06, 0.23, 0.22, 1.0), (0.06, 0.45, 0.41, 1.0), (0.13, 0.88, 0.78, 1.0)),
          "SCATTER_GRAPH": ((0.19, 0.16, 0.33, 1.0), (0.40, 0.28, 0.72, 1.0), (0.71, 0.62, 1.0, 1.0))}
ICONES = {"": "game-concepts-analyst-bar-chat_small", "SPIDERCHART": "game-concepts-spider-graph_small"}
POINTS = ((1, 10), (6, 4), (10, 11), (13, 1))   # le nuage : 4 points dessinés (gauche, haut), pas d'icône chez FM
MAX_CATEGORIES, MAX_GRAPHIQUES = 8, 12    # branches prévues (vu en jeu : 5 et 5)
GRAND = (968, 640)                        # px, taille de FM des grands graphiques (le nuage prend toute la place)
RAYON, ECART_NOMS = 33, 10                # polygone : rayon en % du petit côté de sa place, px jusqu'aux noms (FM : 35, 15)
COLONNE_TEXTE = 240                       # px, colonne de gauche (analyste, résumé), comme le nuage de FM
LARGEUR_AXE = 330                         # px, nom de l'axe vertical, une fois tourné : sa hauteur
ICONE = "game-concepts-stats_small"
HAUTEUR_BOUTON = 26
PLACE_BOUTON = 110                        # px laissés à droite de la barre des catégories
# =====================================================================================================

VERSION = 6
MODELE = s90.MODELE                       # PlayerAttributesLargeBlock (les 3 tailles avec le skin)
SOURCE = "PlayerPerformanceDataBlock_16x8"
NOM = "UIPickerFicheData"
VARIABLE = "uipickerfichedata"
CLASSE_PREFIXE = "uipicker-essai-fiche-data-v"
CLASSE = f"{CLASSE_PREFIXE}{VERSION}"
# (modèle libre réécrit, son GUID, paramètre, son type, texte affiché)
CATEGORIE, GRAPHIQUE = "listData", "datahubvisualisation"
PUCES = [("AffiliateClubDetailsWidget", "68d91102eaa32ee41a7ead2f54e0e128", CATEGORIE, 1782666319,
          "listData.ObservationsListCategory"),
         ("PlayerSelectionButtonRow", "9ba20e29efd5da643adbea750f9d768b", GRAPHIQUE, 1899458632,
          "datahubvisualisation.ObservationData.GraphType")]
VISUEL, GUID_VISUEL = "AllPositionsMultiSelectTacticsPanel", "6c04d768b5365f8488d459f89acebd75"   # modèle libre
LIBRES = [p[0] for p in PUCES] + [VISUEL]
FN_ELEMENT = "21ee6b430323a494099e32901c5497cb"      # BindListItemUsingIndexToDestination
TUILE = "AnalyticsDynamicDataTile_4x4"    # aiguille chaque genre de graphique
# genre -> (grand graphique de FM, nom de son paramètre s'il diffère de celui de la tuile) ; les autres gardent leur tuile
GRANDS = {"SCATTER_GRAPH": ("ScatterGraphBlock_12x8", None), "SPIDERCHART": ("OnThePitchSpiderGraphBlock", None),
          "ZONE_MAP": ("ZoneMapBlock", None), "SHOT_MAP": ("OnThePitchShotMapGraphBlock", "shotmap"),
          "FIRST_CONTACT_ZONE_MAP": ("FirstContactZoneMapBlock", "firstcontactzone")}
PLACE = {"flex-grow": 1, "flex-shrink": 1, "flex-basis": 0, "min-width": 0, "min-height": 0}
REMPLIR = {"flex-grow": 1, "flex-shrink": 1, "min-width": 0, "min-height": 0, "flex-direction": "column"}
BARRE, FOND, NUAGE = "uipicker-fd-barre", "uipicker-fd-fond", "uipicker-fd-nuage"   # classes des règles à sélecteur
CLASSES = ["flex-grow-class", "align-self-stretch"]


def style(t, r, css):
    s90.regle(t.styles, t, r, css)


def dans(t, racine, pred):
    return next((r for r in t.walk(racine) if pred(r)), None)


def bouton(t, modele, parent, css):
    b = t.clone(modele, parent)
    for k in list(t.children(b)):
        t.remove(k)
    d = t.sd(b)
    d["name"], d["SelectionBinding"] = NOM + "Bouton", {"m_path": VARIABLE}
    style(t, b, {"flex-direction": "row", "align-items": "center", "justify-content": "center", "flex-shrink": 0,
                 "height": HAUTEUR_BOUTON, "padding-left": 8, "padding-right": 8, "padding-top": 0,
                 "padding-bottom": 0, **css})
    ic = plain(t, b, None, [ICONE, "sitext-hover-cursor"])
    style(t, ic, {"width": 16, "height": 16, "flex-shrink": 0, "margin-right": 6})
    texte = text_static(t, first(t, lambda r: t.name(r) == "InfoTitleText") or
                        first(t, lambda r: typ(t, r).endswith("SIText")), b, "Data")
    t.sd(texte)["name"] = ""
    t.elem(texte)["m_Classes"] = ["body-sm-strong", "global-text-primary", "sitext-hover-cursor"]
    t.elem(texte)["m_RuleIndex"] = -1


def ecran_data(t, parent):
    """copie du bloc de FM, qui lit `person` (celui de la fiche) au lieu de son paramètre `player`"""
    o = mp.ouvrir(SOURCE)
    if o is None:
        return f"{SOURCE} introuvable"
    s = o[3]
    racine = s.children(s.tt["m_VisualTree"]["rid"])[0]
    bloc = t.clone(racine, parent, src=s)
    copy_usings(t, s, racine)
    t.styles.copy_from(s.styles, t, bloc)
    t.elem(bloc)["m_Classes"] = CLASSES + [NOM]
    style(t, bloc, {**REMPLIR, "overflow": "hidden"})
    grille = None
    relies = 0
    for c in t.sd(bloc)["m_components"]:   # données des composants : à part, pas dans leur élément
        d = t.refs[c["rid"]]["data"]
        for p in d.get("Parameters") or []:
            if p["name"] == "player":
                p["name"] = "person"
                relies += 1
        for m in d.get("Mappings") or []:
            debut, point, suite = m["to"]["m_path"].partition(".")
            if m["from"] == "VisualisationList":
                m["to"]["m_path"] = LISTE
                relies += 1
            elif debut.lower() == "player":
                m["to"]["m_path"] = "person" + point + suite
                relies += 1
    grille = dans(t, bloc, lambda r: typ(t, r).endswith("GridSelector"))
    cadre = dans(t, bloc, lambda r: t.name(r) == "HasDataFrame")
    if grille is None or cadre is None or relies != 5:
        return f"{SOURCE} : autre forme ({relies} liens sur 5)"
    src, _ = s90.sources()
    outils = src, variable_modele(), fonction_element()
    regles_barres(t)
    reg = regleur(t, cadre, outils, compteur=NOM + "Categorie")
    barre(t, reg, grille, PUCES[0], LISTE, NOM + "Categorie", LARGEUR_CATEGORIE, PLACE_BOUTON)
    par_categorie = aiguillage(t, reg, src, NOM + "Categorie")
    for c in range(MAX_CATEGORIES):
        rc = regleur(t, par_categorie, outils, PUCES[0], LISTE, c, compteur=NOM + "Graphique")
        barre(t, rc, grille, PUCES[1], f"{CATEGORIE}.ObservationsList", NOM + "Graphique", LARGEUR_GRAPHIQUE, 0)
        par_graphique = aiguillage(t, rc, src, NOM + "Graphique")
        for g in range(MAX_GRAPHIQUES):
            rg = regleur(t, par_graphique, outils, PUCES[1], f"{CATEGORIE}.ObservationsList", g)
            inclure_visuel(t, rg)
    for k in list(t.children(cadre)):
        if k != reg:
            t.remove(k)
    return None


LISTE = "person.VisualisationDropDownData"


def variable_modele():
    """une ReferenceVariable de FM (forme des champs de cette version du jeu)"""
    t = mp.ouvrir("DataHubCheckBoxDropdownRow")[3]
    return next(d["ReferenceVariables"][0] for d in ((q.get("data") or {}) for q in t.refs.values())
                if d.get("ReferenceVariables"))


def fonction_element():
    """BindFunction de FM « élément n° X d'une liste -> variable »"""
    t = mp.ouvrir("PortalNewsTimedTile_6x4")[3]
    return next(f for q in t.refs.values() for f in (q.get("data") or {}).get("BindFunction") or []
                if isinstance(f, dict) and f["m_target"]["m_guid"] == FN_ELEMENT)


def regleur(t, parent, outils, puce=None, liste=None, rang=0, compteur=None):
    """BindingSetter de FM : puce = élément n° rang de la liste (branche d'un aiguillage) ; compteur = n° choisi dessous"""
    src, var, fn = outils
    r = mb.copie(t, src["regleur"], parent)
    d = t.sd(r)
    d["ValueVariables"] = [{"m_name": compteur, "m_scopeValue": {"m_serializedData": "Int|0|"}}] if compteur else []
    d["ReferenceVariables"], d["BindFunction"] = [], []
    if puce:
        _, _, nom, ty, _ = puce
        d["ReferenceVariables"] = [{**copy.deepcopy(var), "m_type": {"id": ty}, "m_initToNull": 1, "m_name": nom}]
        f = copy.deepcopy(fn)
        args = mb.decode_args(f["m_inputs"]["m_variable"]["m_argumentBytes"])
        args[0][1], args[1][1], args[2][1] = mb._chemin(liste), mb._chemin(nom), struct.pack("<i", rang)
        f["m_inputs"]["m_variable"]["m_argumentBytes"] = mb.encode_args(args)
        d["BindFunction"] = [f]
    for k in ("ValueVariables", "ReferenceVariables", "BindFunction"):
        d[k + "_UxmlAttributeFlags"] = 1 if d[k] else 0
    t.elem(r)["m_Classes"] = list(CLASSES)
    style(t, r, REMPLIR)
    return r


def aiguillage(t, parent, src, variable):
    sw = mb.copie(t, src["aiguillage"], parent)
    lien = t.sd(sw)["Binding"] = copy.deepcopy(t.sd(sw)["Binding"])
    lien["m_kind"], lien["m_direct"]["Path"]["m_path"] = 1, variable
    t.elem(sw)["m_Classes"] = list(CLASSES)
    style(t, sw, REMPLIR)
    return sw


def inclure_visuel(t, parent):
    s = mp.ouvrir(TUILE)[3]
    n = t.clone(first(s, lambda r: s.elem(r).get("m_TemplateAlias")), parent, src=s)
    t.elem(n)["m_TemplateAlias"], t.elem(n)["m_RuleIndex"] = VISUEL, -1
    t.sd(n)["templateId"] = VISUEL
    t.elem(n)["m_Classes"] = list(CLASSES)
    style(t, n, REMPLIR)
    add_using(t, {"alias": VISUEL, "path": GUID_VISUEL, "asset": {"m_FileID": 0, "m_PathID": 0}})


def barre(t, parent, grille, puce, liste, compteur, largeur, droite):
    """liste de FM en boutons ; le choix = son n°, écrit dans la variable compteur"""
    _, guid, nom, _, _ = puce
    g = t.clone(grille, parent)
    d = t.sd(g)
    args = mb.args_de(d, "VisualFuncBinding")
    next(a for a in args if b"BindingPath" in a[0])[1] = mb._chemin(liste)
    mb.poser_args(d, "VisualFuncBinding", args)
    d["ItemTemplate"]["m_AssetGUID"] = guid
    for k, v in {"name": NOM + "Barre", "ItemParamName": nom, "SelectionIndexBinding": {"m_path": compteur},
                 "DisableSelection": 0, "DefaultSelectFirstElement": 1, "DeselectWhenSelectionInvalid": 1,
                 "SelectingSameItemDeselects": 0, "SelectedStyle": dh.ACCENT, "Columns": 0, "DynamicColumnsNumber": 1,
                 "FixedElementSize": float(largeur)}.items():
        if k not in d:
            raise KeyError(f"GridSelector sans {k}")
        d[k] = v
        d[k + "_UxmlAttributeFlags"] = 1
    style(t, g, {"flex-grow": 0, "flex-shrink": 0, "margin-right": droite, "margin-bottom": 4})
    t.elem(g)["m_Classes"] = (t.elem(g).get("m_Classes") or []) + [BARRE]
    kc.attacher_feuille(t, g)             # nos règles à sélecteur valent sous la barre


def regle_chaine(t, chaine, props):
    """règle « .a .b .c { … } » dans la feuille du modèle"""
    idx = t.styles.add_rule(props)
    t.styles.sh["m_Rules"][idx]["m_ComplexSelectors"] = [{
        "m_Specificity": 1 + 10 * len(chaine), "ruleIndex": idx,
        "m_Selectors": [{"m_Parts": [{"m_Value": c, "m_Type": 3}], "m_PreviousRelationship": 2 if i else 0}
                        for i, c in enumerate(chaine)]}]


def regles_barres(t):
    """couleurs des boutons (normal, choisi) ; le style « choisi » de FM perd sa bordure, qui poussait le bouton"""
    regle_chaine(t, [BARRE, dh.ACCENT], [(262148, "", [(3, mb.px(0))])])
    for genre, (fond, choisi, _) in GENRES.items():
        cl = FOND + genre.lower()
        regle_chaine(t, [BARRE, cl], [(458752, "", [(4, couleur(fond))])])
        regle_chaine(t, [BARRE, dh.ACCENT, cl], [(458752, "", [(4, couleur(choisi))])])


def couleur(c):
    return dict(zip("rgba", c))


ABSOLU = {"position": "absolute", "top": 0, "left": 0, "right": 0}


def remplir(t, *elements):
    for r in elements:
        t.styles.style(t, r, {**PLACE, "hauteur-mot-cle": dh.AUTO, "align-self": "stretch"})


def nommes(t, nom, dans_):
    return [r for r in t.walk(dans_) if t.name(r) == nom]


def etirer_nuage(t, bloc):
    """nuage de points : toute la place au lieu de 968 x 640 ; hauteur rendue aux points"""
    plein = {"width": mb.pc(100), "height": mb.pc(100), "align-self": "stretch"}
    carte = nommes(t, "Card", bloc)[0]
    contenu = nommes(t, "Content", carte)[0]
    for r in (bloc, carte, contenu):
        t.styles.style(t, r, {**plein, "flex-shrink": 1, "min-height": 0})
    t.styles.style(t, carte, {f"padding-{c}": 8 for c in ("top", "bottom", "left", "right")})
    corps, section = nommes(t, "BodyContent", carte)[0], nommes(t, "GraphSection", carte)[0]
    dedans = nommes(t, "Content", section)[0]
    remplir(t, corps, section, dedans)
    t.styles.style(t, section, {"padding-top": 8, "padding-bottom": 8})
    # titre et légende : en haut de la colonne de gauche, le logo FM en moins
    entete, colonne = nommes(t, "Header", section)[0], nommes(t, "SummaryContent", carte)[0]
    for k in [k for k in t.children(entete) if typ(t, k).endswith("SIImage")]:
        t.remove(k)
    move(t, entete, colonne, 0)
    t.styles.style(t, entete, {"margin-bottom": 12, "flex-shrink": 0})
    for r in t.walk(entete):
        if r != entete:
            t.styles.style(t, r, {"flex-shrink": 1, "max-width": COLONNE_TEXTE, "white-space": "normal"})
    boite = nommes(t, "scatter_chart", section)[0]
    t.styles.style(t, boite, {**PLACE, "height": 0, "width": mb.pc(96), "margin-left": 28})
    t.styles.style(t, nommes(t, "XAxisText", section)[0], {"width": mb.pc(100), "flex-shrink": 0})
    # axe vertical : centré sur la hauteur du graphique, tourné sur lui-même (FM : posé à 480 px du haut)
    y = nommes(t, "YAxisText", section)[0]
    bande = plain(t, dedans, None, [], "")
    style(t, bande, {"position": "absolute", "top": 0, "left": 0, "bottom": 24, "width": 24, "align-items": "center", "justify-content": "center"})
    move(t, y, bande)
    tourne = [q for q in t.styles.values(t.elem(y)["m_RuleIndex"]) if q[0] in (mb.ROTATE, 65546)]   # rotation, texte centré
    t.elem(y)["m_RuleIndex"] = t.styles.add_rule(tourne)
    t.styles.style(t, y, {"width": LARGEUR_AXE, "flex-shrink": 0})
    t.elem(y)["m_Classes"] = ["body-md-strong", "global-text-primary", "content-no-wrap", "content-ellipsis"]
    # mots des coins : sans leurs marges de 8 px (4 fois en hauteur)
    t.elem(bloc)["m_Classes"] = (t.elem(bloc).get("m_Classes") or []) + [NUAGE]
    kc.attacher_feuille(t, bloc)
    regle_chaine(t, [NUAGE, "margin-global-gap-regular"], [(q, "", [(3, mb.px(0))]) for q in (mb.P["margin-top"][0], 131090)])


def etirer_polygone(t, bloc):
    """polygone : redessiné par FM à la taille de sa place (rayon en %), dans une carte comme celle du nuage"""
    carte = nommes(t, "card-states-spider-graph", bloc)[0]
    cadre = nommes(t, "frames-attributes-full-frame-min-res", carte)[0]
    t.styles.style(t, bloc, {"width": mb.pc(100), "height": mb.pc(100), "align-self": "stretch"})
    t.elem(carte)["m_Classes"] += ["border-radius-global-border", "border-color-global-border-color",
                                   "border-width-global-border-regular"]
    f1 = t.children(cadre)[0]
    corps = nommes(t, "BodyContent", cadre)[0]
    remplir(t, carte, cadre, f1, corps)
    t.styles.style(t, carte, {f"padding-{c}": 8 for c in ("top", "bottom", "left", "right")})
    colonne, champ = t.children(corps)
    t.elem(colonne)["m_Classes"].remove("width-30-percent")
    t.styles.style(t, colonne, {"width": COLONNE_TEXTE, "flex-shrink": 0})
    remplir(t, champ)
    t.styles.style(t, champ, {"padding-top": 0, "padding-bottom": 0})
    entete, sw = t.children(champ)
    donnees = nommes(t, "HasData", sw)[0]
    rangee, legende = t.children(donnees)
    comparaison = t.children(rangee)[0]
    vis = t.children(comparaison)[0]
    toile = t.children(vis)[0]
    remplir(t, sw, donnees, rangee, comparaison)
    for r in (vis, toile):                # un SIVisible n'étire pas son contenu : en absolu
        t.styles.style(t, r, {**ABSOLU, "bottom": 0})
    t.elem(toile)["m_Classes"] = [c for c in t.elem(toile)["m_Classes"] if c != "margin-bottom-global-gap-large"]
    d = t.sd(toile)
    d["SpiderChartRadiusPercentage"], d["LabelDistanceFromChart"] = float(RAYON), float(ECART_NOMS)
    # titre et légende dans les coins libres, dessinés après le polygone
    move(t, entete, champ)
    t.styles.style(t, entete, {"position": "absolute", "top": 10, "left": 14, "right": 14, "margin-bottom": 0})
    t.styles.style(t, legende, {"position": "absolute", "left": 14, "bottom": 10, "flex-direction": "column",
                                "align-items": "flex-start"})
    t.elem(legende)["m_Classes"] = []


def visuel():
    """VISUEL = l'aiguilleur de genres de la tuile de FM (mêmes paramètres), avec les GRANDS graphiques dedans"""
    o, tuile, cadre = mp.ouvrir(VISUEL, depart_original=True), mp.ouvrir(TUILE), mp.ouvrir(SOURCE)
    if None in (o, tuile, cadre):
        return None, f"{VISUEL}, {TUILE} ou {SOURCE} introuvable"
    t, s = o[3], tuile[3]
    haut = t.tt["m_VisualTree"]["rid"]
    for k in list(t.children(haut)):
        t.remove(k)
    zone = t.clone(dh.marque(s), haut, src=s)
    t.styles.copy_from(s.styles, t, zone)
    for k in list(t.children(zone)):
        if typ(t, k).endswith("SIVisible"):
            t.remove(k)
    t.elem(zone)["m_Classes"] = CLASSES + [CLASSE]
    style(t, zone, REMPLIR)
    if not racine_incluse(t, zone):
        return None, f"{TUILE} : racine BindingRoot introuvable"
    c = cadre[3]
    return o, grands_graphiques(t, zone, s, (c, first(c, lambda r: typ(c, r).endswith("SIScrollView"))))


def racine_incluse(t, zone):
    """BindingRoot -> BindingExpect : un modèle inclus ne lit les données du parent qu'avec cette racine"""
    for c in t.sd(zone).get("m_components") or []:
        q = t.refs[c["rid"]]
        if q["type"]["class"].startswith("BindingRootComponent"):
            d = q["data"]
            q["type"] = {**q["type"], "class": q["type"]["class"].replace("BindingRoot", "BindingExpect")}
            q["data"] = {"uxmlAssetId": d["uxmlAssetId"], "Parameters_UxmlAttributeFlags": 1,
                         "Parameters": [p for p in d["Parameters"] if p["name"] != "showPinned"]}   # jamais fourni ici
            return True
    return False


def grands_graphiques(t, zone, s, defile):
    faits = 0
    for v in [r for r in s.walk() if typ(s, r).endswith("SIVisible") and s.name(r)]:
        n = t.clone(v, zone, src=s)
        copy_usings(t, s, v)
        t.styles.copy_from(s.styles, t, n)
        t.styles.style(t, n, {"align-self": "stretch", "min-height": 0, "flex-shrink": 1})
        rm = dans(t, n, lambda r: typ(t, r).endswith("BindingRemapper"))
        t.styles.style(t, rm, PLACE)
        modele, param = GRANDS.get(s.name(v), (None, None))
        etirer = {"SCATTER_GRAPH": etirer_nuage, "SPIDERCHART": etirer_polygone}.get(s.name(v))
        if etirer:
            boite = rm
        else:                             # taille fixe de FM : défile si l'écran est plus petit
            sc = mb.copie(t, defile, rm, garder_classes=True)
            style(t, sc, {"flex-grow": 1})
            t.styles.style(t, sc, PLACE)
            boite = plain(t, sc, None, [], "")
            style(t, boite, {"width": GRAND[0], "height": GRAND[1], "flex-shrink": 0})
            t.styles.style(t, boite, {"align-self": "center"})
        tuile = next(k for k in t.children(rm) if t.elem(k).get("m_TemplateAlias"))
        if modele is None:
            move(t, tuile, boite)
            continue
        t.remove(tuile)
        if param:                         # le grand graphique nomme sa donnée autrement que la tuile
            maps = t.sd(rm)["Mappings"]
            maps.append({**copy.deepcopy(next(m for m in maps if m["to"]["m_path"].endswith(".ObservationData"))),
                         "from": param})
        g = mp.ouvrir(modele)
        if g is None:
            return f"{modele} introuvable"
        racine = g[3].children(g[2]["m_VisualTree"]["rid"])[0]
        b = t.clone(racine, boite, src=g[3])
        copy_usings(t, g[3], racine)
        t.styles.copy_from(g[3].styles, t, b)
        t.elem(b)["m_Classes"] = [c for c in t.elem(b).get("m_Classes") or [] if not c.startswith(dh.CLASSE_PREFIXE)]
        if etirer:
            etirer(t, b)
        faits += 1
    return None if faits == len(GRANDS) else f"{TUILE} : {faits} genres de graphiques sur {len(GRANDS)}"


def sans_clic(t, r):
    t.sd(r)["pickingMode"], t.sd(r)["pickingMode_UxmlAttributeFlags"] = 1, 1


def boite(t, parent, classes):
    """élément simple de FM, sans clic (les 2 modèles vidés n'en ont plus à copier)"""
    s = mp.ouvrir(SOURCE)[3]
    r = mb.copie(t, (s, first(s, lambda r: s.elem(r).get("m_FullTypeName") == "UnityEngine.UIElements.VisualElement")), parent)
    t.elem(r)["m_Classes"] = classes
    sans_clic(t, r)
    return r


def fond_puce(t, n, genre, graphique):
    """fond du bouton (l'accent du bouton choisi dépasse autour) ; un genre = le SIVisible de FM qui le reconnaît"""
    plein = {"position": "absolute", "top": 0, "bottom": 0, "left": 0, "right": 0}
    calque = n
    if genre:
        s = mp.ouvrir(TUILE)[3]
        calque = mb.copie(t, (s, first(s, lambda r: typ(s, r).endswith("SIVisible") and s.name(r) == genre)), n)
        style(t, calque, plein)
        sans_clic(t, calque)
    f = boite(t, calque, [FOND + genre.lower()])
    bord = LISERE if graphique else 0
    style(t, f, {**plein, "top": bord, "left": bord, "right": bord, "bottom": bord or 3, "overflow": "hidden", **mb.rond(6)})
    if not graphique:
        return
    teinte = couleur(GENRES[genre][2])
    trait = boite(t, f, [])
    style(t, trait, {"position": "absolute", "top": 0, "bottom": 0, "left": 0, "width": 4, "background-color": teinte})
    icone = boite(t, f, [ICONES[genre]] if genre in ICONES else [])
    style(t, icone, {"position": "absolute", "left": 13, "top": (HAUTEUR_PUCE - 2 * LISERE - 16) / 2, "width": 16, "height": 16})
    if genre in ICONES:
        e = t.elem(icone)
        e["m_RuleIndex"] = t.styles.add_rule(t.styles.values(e["m_RuleIndex"]) + [(196610, "", [(4, teinte)])])
    else:
        for x, y in POINTS:
            pt = boite(t, icone, [])
            style(t, pt, {"position": "absolute", "left": x, "top": y, "width": 4, "height": 4,
                          "background-color": teinte, **mb.rond(2)})


def puces():
    """les 2 modèles libres deviennent les boutons des barres : texte seul, la liste de FM gère le clic et le choix"""
    faits = []
    nav, texte = mp.ouvrir("ColourSwatch"), mp.ouvrir("ExpectedResultRow")
    sn, sx = nav and nav[3], texte and texte[3]
    rn = sn and first(sn, lambda r: typ(sn, r).endswith("NavigatableVisualElement"))
    rx = sx and first(sx, lambda r: typ(sx, r).endswith("SIText")
                      and sx.sd(r)["TextBinding"]["m_visualFunction"]["m_target"]["m_guid"].startswith("e26cdc17"))
    if not rn or not rx:
        return None
    for modele, _, param, ty, chemin in PUCES:
        o = mp.ouvrir(modele, depart_original=True)
        if o is None:
            return None
        t = o[3]
        racine = dh.marque(t)
        for k in list(t.children(racine)):
            t.remove(k)
        d = t.sd(racine)
        d["Parameters"] = d["Parameters"][:1]
        d["Parameters"][0]["name"], d["Parameters"][0]["type"] = param, {"id": ty}
        if d.get("ValueProperties"):
            d["ValueProperties"] = []
        t.elem(racine)["m_Classes"], t.elem(racine)["m_RuleIndex"] = [CLASSE], -1
        n = mb.copie(t, (sn, rn), racine)
        graphique = param == GRAPHIQUE
        style(t, n, {"height": HAUTEUR_PUCE, "flex-direction": "row", "align-items": "center",
                     "justify-content": "flex-start" if graphique else "center",
                     "padding-left": 38 if graphique else 8, "padding-right": 8})
        for genre in GENRES if graphique else [""]:
            fond_puce(t, n, genre, graphique)
        x = mb.copie(t, (sx, rx), n)
        t.elem(x)["m_Classes"] = ["body-sm-strong", "global-text-primary", "content-no-wrap", "content-ellipsis"]
        d = t.sd(x)
        args = mb.args_de(d, "TextBinding")
        next(a for a in args if b"BindingPath" in a[0])[1] = mb._chemin(chemin)
        mb.poser_args(d, "TextBinding", args)
        d["pickingMode"], d["pickingMode_UxmlAttributeFlags"] = 1, 1      # le clic arrive au bouton
        faits.append(o)
    return faits


def defaire(t):
    env = first(t, lambda r: t.name(r) == NOM)
    if env is None:
        return False
    fiche = first(t, lambda r: t.name(r) == NOM + "Fiche")
    p = t.parent[env]
    i = t.children(p).index(env)
    for noms in (("Large", "Autres", "Coin", "Moyen"), ("Bouton",)):   # Large, Autres : v1 à v3
        for r in [r for r in t.walk(fiche) if t.name(r) in [NOM + n for n in noms]]:
            t.remove(r)
    for k in list(t.children(fiche)):
        move(t, k, p, i)
        i += 1
    t.remove(env)
    # nos règles à sélecteur : neutralisées (la feuille garde ses numéros)
    for regle in t.styles.sh["m_Rules"]:
        for sel in regle["m_ComplexSelectors"]:
            if any(x["m_Value"] in (NOM, BARRE) for y in sel["m_Selectors"] for x in y["m_Parts"]):
                regle["m_ComplexSelectors"] = []
                t.styles.changed = True
                break
    return True


def construire(t):
    contenu = first(t, lambda r: t.name(r) == s90.NOM) or first(
        t, lambda r: typ(t, r).endswith("ExpandableContentElement"))
    entete = s90.entete_infos(t)
    case = first(t, lambda r: typ(t, r).endswith("SICheckBox")
                 and (t.sd(r)["SelectionBinding"]["m_path"] or "").lower() == s90.CHOIX_FM)
    src, _ = s90.sources()
    if None in (contenu, entete, case) or not src.get("regleur") or not src.get("aiguillage"):
        return "bloc, en-tête d'Infos ou bouton de FM introuvable (la fiche a changé ?)"
    p = t.parent[contenu]
    env = mb.copie(t, src["regleur"], p, t.children(p).index(contenu))
    d = t.sd(env)
    d["name"] = NOM
    d["ValueVariables"] = [{"m_name": VARIABLE, "m_scopeValue": {
        "m_serializedData": f"Bool|0|(Session,Implicit,{{{VARIABLE}}},{{{VARIABLE}}})"}}]
    d["ReferenceVariables"], d["BindFunction"] = [], []
    d["ValueVariables_UxmlAttributeFlags"] = 1
    t.elem(env)["m_Classes"] = CLASSES + [CLASSE]
    sw = mb.copie(t, src["aiguillage"], env)
    lien = t.sd(sw)["Binding"] = copy.deepcopy(t.sd(sw)["Binding"])
    lien["m_kind"], lien["m_direct"]["Path"]["m_path"] = 1, VARIABLE
    t.elem(sw)["m_Classes"] = list(CLASSES)
    fiche = plain(t, sw, None, CLASSES, NOM + "Fiche")   # 0 = la fiche
    data = plain(t, sw, None, CLASSES, NOM + "Ecran")    # 1 = les graphiques
    for r in (env, sw, fiche, data):
        style(t, r, REMPLIR)
    move(t, contenu, fiche)
    erreur = ecran_data(t, data)
    if erreur:
        return erreur
    coin = {"position": "absolute", "top": 0, "right": 0}
    zone = first(t, lambda r: t.name(r) == s90.NOM_CHOIX) or entete
    # coin haut droit, au-dessus du polygone : Grand, Petit, et Moyen quand le polygone y est (sinon les icônes y sont déjà)
    coin_moyen = options.get("fiche_medium_colonne") == "polygone" and options.get("entete_vue") == "tuile"
    # boutons en DERNIER enfant : l'élément construit après prend la souris
    if coin_moyen:
        bouton(t, case, fiche, coin)
    else:
        haut = visible(t, fiche, mb.MODE, OP_DIFFERENT, 1, NOM + "Coin")
        moyen = visible(t, zone, mb.MODE, OP_EGAL, 1, NOM + "Moyen")
        if haut is None or moyen is None:
            return "modèle de comparaison de FM introuvable"
        style(t, haut, coin)
        bouton(t, case, haut, {})
        bouton(t, case, moyen, {"margin-left": 4})
    bouton(t, case, data, coin)
    return None


def complet(t):
    return any(CLASSE in (t.elem(r).get("m_Classes") or []) for r in t.walk() if t.name(r) == NOM) \
        and sum(t.name(r) == NOM + "Bouton" for r in t.walk()) >= 2   # 3 si Moyen sans polygone


def enregistrer(liste):
    for bundle, obj, tt, t in liste:
        t.finish()
        t.styles.save()
        obj.save_typetree(tt)
        nb._dirty.add(bundle)
    nb.save_all()


def libres_poses(prefixe):
    """modèles libres qui portent notre classe"""
    return [m for m in LIBRES if (o := mp.ouvrir(m)) and any(
        c.startswith(prefixe) for c in o[3].elem(dh.marque(o[3])).get("m_Classes") or [])]


def appliquer():
    o = mp.ouvrir(MODELE)
    if o is None:
        return f"{MODELE} introuvable, ignoré"
    t = o[3]
    if complet(t) and libres_poses(CLASSE) == LIBRES:
        return f"{MODELE} : déjà appliqué"
    if first(t, lambda r: t.name(r) == "UIPickerMoneyball") is not None:
        return f"{MODELE} : mode Moneyball actif, bouton Data pas posé"
    defaire(t)
    boutons = puces()
    grand, erreur = visuel()
    erreur = "modèles des boutons introuvables" if boutons is None else erreur or construire(t)
    if erreur:
        return f"{MODELE} : {erreur} ; laissé tel quel"
    enregistrer([o, grand] + boutons)
    return f"{MODELE} : bouton et écran Data posés (v{VERSION})"


def retirer():
    liste = [mp.ouvrir(m, depart_original=True) for m in libres_poses(CLASSE_PREFIXE)]
    o = mp.ouvrir(MODELE)
    if o is not None and defaire(o[3]):
        liste.append(o)
    if not liste:
        return "rien à retirer"
    enregistrer(liste)
    return f"{MODELE} : bouton et écran Data retirés"


def main(argv):
    if "--dry-run" in argv:
        nb.DRY_RUN = True
    argv = [a for a in argv if a != "--dry-run"]
    fn = {"appliquer": appliquer, "retirer": retirer}.get(argv[0] if argv else "")
    if fn is None:
        sys.exit(__doc__)
    print(fn())


if __name__ == "__main__":
    main(sys.argv[1:])
