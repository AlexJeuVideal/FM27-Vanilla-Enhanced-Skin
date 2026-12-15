"""ESSAI Moneyball : la pizza des stats /90 + sélecteur de postes à la place des attributs, sur les autres écrans.

Le joueur (2026-12-10) : « partout où il y a le bloc des attributs, faut mettre le graph à la place, faut qu'on masque
les attributs partout » ; garder les pieds et les caractéristiques ; plus de polygone.
v1 (2026-12-10) : pour chaque modèle de MODELES, chaque aiguillage gardien (BindableSwitchElement sur *.IsGoalkeeper)
qui contient des listes d'attributs (StreamedObjectList sur *.Attributes…) :
- dans l'aiguillage, les cadres d'attributs (titre + trait + liste), la note gardien / joueur de champ, la clé
  (#AttributesKey) et les polygones (FMSpiderChart) masqués (display: none sur leurs enfants : un SIVisible remet son
  display) ; les pieds et caractéristiques restent ;
- juste avant l'aiguillage : la pizza de la fiche (essai_moneyball_fiche.pizza_postes : sélecteur en haut, départ sur
  le poste de base, seuls les boutons prennent la souris), sur le joueur de l'aiguillage (préfixe de *.IsGoalkeeper).
Polygones d'attributs de FM masqués dans POLYGONES (radars de performance gardés : déjà des stats).
Pas touché : AttributesTableTemplate (source des pieds / Kinito / fiche pour d'autres scripts), fiche Large et
infobulle (essais fiche / bulle), filtres de recherche, personnel.
Menu Outils FM.bat (jeu fermé) : 124. Usage : essai_moneyball_partout.py appliquer [--dry-run] | retirer [--dry-run]
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mb_fiche as m  # noqa: E402  (briques de la pizza ; importe aussi chemins / commun)
import langue  # noqa: E402
import notes_au_lieu_des_libelles as nb  # noqa: E402
import feliciter_coches as fc  # noqa: E402
from arbre import Styles  # noqa: E402
from elements import typ, plain  # noqa: E402

VERSION = 19   # v19 : PortalAbilityTablesTemplate (mail d'entraînement) dans VIDES ; v18 : curseur de FM sur les boutons (mb_fiche v40) ; v17 : bouton Pizza / Stats en icônes (mb_fiche v39) ; v16 : libellés coupés de la liste = texte entier au survol (mb_fiche v38)
NOM = "UIPickerMoneyballPartout"
CLASSE = f"uipicker-essai-moneyball-partout-v{VERSION}{langue.SUFFIXE}"   # autre langue : refait (textes traduits)
MODELES = [
    "AttributesTableTemplateIndividualTraining",    # Entraînement individuel (vue d'ensemble + écran du joueur)
    "ScoutingReportBlock_Large", "ScoutingReportBlock_Small",   # rapport du recruteur (dans un message)
    "PlayerRecommendationsMainBlock",               # Recrutement > Rapports
    "RecruitmentPlayerInfoCarouselWidget",          # carrousel du recrutement
    "AttributesTableSmall",                         # tableau d'attributs réduit
]
# v9 (le joueur, Rapport de progrès : « enlève tous les attributs, on va jamais aller ici ; à la place un texte au
# milieu ») : panneau des attributs de la progression vidé (enfants masqués), un texte centré dedans ; l'onglet
# Niveau (capacité) reste. modèle -> nom du panneau
VIDES = {"PlayerReportDevelopmentProgressReportBlock": "AttributePanel",
         "PlayerReportAttributesProgressReportBlock": "attribute_panel",
         # v10 (le joueur, onglet Niveau : pizza + tableaux Mental / Physique restaient en bas) : le message aussi ;
         # même modèle dans le rapport d'entraînement des messages
         "AbilityTablesTemplate": "data_available",
         # v19 (mail « Rapport de X sur Y », entraînement : pizza + Mental / Physique restaient) : version portail
         "PortalAbilityTablesTemplate": "data_available"}
TEXTE_VIDE = "Mode Moneyball : pas d'attributs. Les stats /90 du joueur sont sur sa fiche."
# polygones d'attributs de FM masqués (le joueur : « enlever l'option polygone globalement ») ; gardés : radars de
# performance (OnThePitch*, PlayerPerformanceDataTile*, SpiderGraph-*) = déjà des stats ; pas touchés :
# report-player-banner-* (source d'entete_tuile : ses copies garderaient le masque)
POLYGONES = ["PlayerRecommendationsMainBlock", "PlayerAttributesCompactBlock", "PlayerAttributesSpiderChart",
             "PlayerInstructionSelectedPlayerBlock_4x6",   # PlayerAttributesComparison : essai_moneyball_comparaison
             "CoachReportBlock_8x10", "CoachReportBlock_12x7", "CoachReportBlock_16x7", "CoachReportBlock_20x9",
             "CoachReportMessageBlock_12x8", "PlayerSuitabilityBlock_4x4", "PlayerSuitabilityBlock_8x4"]
CLASSE_POLY = f"uipicker-mb-sans-polygone-v{VERSION}"
# v9 : les 2 modèles de la progression sortis de MODELES restent dans TOUS (l'ancienne pizza y est retirée par nettoyer)
TOUS = MODELES + list(VIDES) + [p for p in POLYGONES if p not in MODELES]
# v3 : pizza réduite selon l'affichage (Large, Medium, Small) : débordait en Grand (rapports de recrutement)
MODES = [(0.78, False), (0.9, False), (1.0, False)]
PETITS = ("Small", "Carousel")
GEO = dict(DIAMETRE=200, RX_LIBELLE=250, RY_LIBELLE=125, LARGEUR_LIB=140, HAUTEUR_LIB=34)
GEO_PETIT = dict(DIAMETRE=150, RX_LIBELLE=200, RY_LIBELLE=100, LARGEUR_LIB=120, HAUTEUR_LIB=32)
# v6 (le joueur, Recrutement > Rapports : « agrandis la pizza, dans tous les modes, que ça remplisse ») : ~1,22 x
# v11 (le joueur, rapport du recruteur dans un mail : « trop serré, la colonne sous Superbe fait des trucs bizarres ») :
# même pizza, étiquettes rapprochées (312 -> 270) : ~95 px de large rendus aux colonnes Infos / Superbe
GEO_GRAND = dict(DIAMETRE=250, RX_LIBELLE=270, RY_LIBELLE=156, LARGEUR_LIB=140, HAUTEUR_LIB=36)
GRANDS = ("PlayerRecommendationsMainBlock",)
# v11 (le joueur : « passe le sélecteur de poste à droite, pour gagner en hauteur et réduire la largeur ») : comme la
# fiche, et un peu plus petit (0.78 / 0.9 / 1.0 -> 0.72 / 0.84 / 0.94) pour laisser la place à droite
# v12 (le joueur : « en Grand c'est toujours grave serré ») : Grand 0.72 -> 0.6, Moyen 0.84 -> 0.78
# v14 (le joueur, Moyen : « fit mieux la pizza, postes calés à droite contre le séparateur, prends la place ») :
# Moyen 0.68 -> 0.82 ; racine étirée (align-items stretch) : la pizza prend la largeur, le sélecteur va à droite
MODES_GRANDS = [(0.6, True), (0.82, True), (0.94, True)]
# v7 (le joueur, Entraînement > Individuel : « fais sauter le bloc en bas à droite, garde juste les pieds »)
SANS_TRAITS = ("AttributesTableTemplateIndividualTraining",)
# v8 (le joueur, Entraînement > Individuel : « pas besoin de l'encadré, les pieds prennent trop de place ; agrandis la
# pizza pour qu'elle remplisse tout l'espace en bas, en Grand, Moyen et Petit ») : pieds en bas à droite par-dessus
# (comme la fiche), sans cadre ; pizza 1,5 x et échelles mesurées sur ses captures
GEO_INDIV = dict(DIAMETRE=300, RX_LIBELLE=375, RY_LIBELLE=190, LARGEUR_LIB=150, HAUTEUR_LIB=36)
# v9 (le joueur : « en Moyen et Petit ça fait vraiment trop gros ») : 1.35 -> 1.05, 1.75 -> 1.3
MODES_INDIV = [(0.88, False), (1.05, False), (1.3, False)]
GARDER = re.compile(r"foot|trait", re.I)
LISTE_ATTRS = re.compile(r"\.attributes(technical|mental|physical|setpieces|goalkeeping|technicalgoalkeeping)$")


def geo(nom):
    g = dict(GEO_INDIV if nom in SANS_TRAITS else GEO_GRAND if nom in GRANDS
             else GEO_PETIT if any(p in nom for p in PETITS) else GEO)
    g["LARGEUR_GRAPHE"] = int(2 * (g["RX_LIBELLE"] + g["LARGEUR_LIB"] / 2)) + 8
    g["HAUTEUR_GRAPHE"] = int(2 * (g["RY_LIBELLE"] + g["HAUTEUR_LIB"] / 2)) + 8
    return g


def aiguillages(t):
    """aiguillages gardien qui contiennent des listes d'attributs (les plus hauts seulement)"""
    out = []
    for r in t.walk():
        b = (t.binding(r) or "").lower()
        if not (typ(t, r).endswith("BindableSwitchElement") and b.endswith("isgoalkeeper")):
            continue
        if any(a == r or r in set(t.walk(a)) for a in out):
            continue
        if any(est_liste(t, k) for k in t.walk(r)):
            out.append(r)
    return out


def est_liste(t, r):
    ty = typ(t, r)
    return (ty.endswith("StreamedObjectList") or ty.endswith("StreamedTable")) \
        and bool(LISTE_ATTRS.search((t.binding(r) or "").lower()))


def ancetres(t, r):
    out = [r]
    while r in t.parent:
        r = t.parent[r]
        out.append(r)
    return out


def blocs(t):
    """[(parent, index, sujet, portée)] : avant chaque aiguillage gardien à listes ; sinon dans l'ancêtre commun des
    listes d'attributs (rapports d'entraînement : listes à côté de l'aiguillage)"""
    sws = aiguillages(t)
    if sws:
        return [(t.parent[sw], t.children(t.parent[sw]).index(sw), sujet(t, sw), sw) for sw in sws]
    listes = [r for r in t.walk() if est_liste(t, r)]
    if not listes:
        return []
    communs = set(ancetres(t, listes[0]))
    for r in listes[1:]:
        communs &= set(ancetres(t, r))
    lca = next(a for a in ancetres(t, listes[0]) if a in communs)
    gk = next((r for r in t.walk(lca) if (t.binding(r) or "").lower().endswith("isgoalkeeper")), None)
    return [(lca, 0, sujet(t, gk) if gk is not None else "player.", lca)]


def a_masquer(t, sw):
    """éléments à masquer dans l'aiguillage : enfants des cadres d'attributs, notes, clé, polygones"""
    out = []
    for r in t.walk(sw):
        ty, b, n = typ(t, r), (t.binding(r) or "").lower(), t.name(r)
        if est_liste(t, r):
            freres = t.children(t.parent[r])
            # cadre « titre + trait + liste » : tout le cadre ; sinon la liste seule
            if all(typ(t, k).endswith("SIText") or "divider" in (t.elem(k).get("m_TemplateAlias") or "") or k == r
                   for k in freres):
                out += freres
            else:
                out.append(r)
        elif (ty.endswith("SIVisible") and b.endswith(("outfieldrating", "goalkeepingrating"))) or n == "GK_Rating":
            # v6 (le joueur, Recrutement > Rapports : « Gardien / Note (gardien de but) » restait, « garde juste les
            # pieds ») : la note gardien d'un joueur de champ aussi (Person.GoalkeepingRating)
            out += t.children(r)
        elif "divider" in (t.elem(r).get("m_TemplateAlias") or "") and any(
                t.name(k) == "FootednessExpect" for k in t.children(t.parent[r])):
            out.append(r)   # v6 : trait entre la note et les pieds (plus de note au-dessus)
        elif n == "AttributesKey" or ty.endswith("FMSpiderChart"):
            out.append(r)
    vus = set()
    out = [r for r in out if not (r in vus or vus.add(r))]
    # jamais les pieds ni les caractéristiques (le joueur : « tu laisses les pieds et les carac »)
    return [r for r in out if not any(GARDER.search(t.name(k) or "") or GARDER.search(t.elem(k).get("m_TemplateAlias") or "")
                                      for k in t.walk(r))]


JOUEUR = 1145176065   # type Person de FM


def sujet(t, sw):
    """préfixe du joueur ; v7 (le joueur, Entraînement > Individuel : « c'est pas branché ») : si ce paramètre du
    modèle n'est pas un Person (AttributesTableTemplateIndividualTraining : person = objet d'entraînement), le
    paramètre de type Person (footednessperson)"""
    b = t.binding(sw) or ""
    s = b[: len(b) - len("IsGoalkeeper")]
    params = [p for r in t.walk() for p in (t.sd(r).get("Parameters") or [])]
    types = {p.get("name", "").lower(): (p.get("type") or {}).get("id") for p in params}
    nom = s.rstrip(".").lower()
    if nom in types and types[nom] != JOUEUR:
        autre = next((p["name"] for p in params if (p.get("type") or {}).get("id") == JOUEUR), None)
        if autre:
            return autre + "."
    return s


def nettoyer(t):
    fait = False
    for r in [r for r in t.walk() if t.name(r) == NOM]:
        t.remove(r)
        fait = True
    for r in t.walk():
        cl = t.elem(r).get("m_Classes") or []
        garde = [c for c in cl if c != m.CLASSE_MASQUE and not c.startswith("uipicker-mb-sans-polygone-v")]
        if garde != cl:
            t.elem(r)["m_Classes"] = garde
            fait = True
    if m.rendre_choix(t):   # v15 : choix liste / polygone de FM rendu
        fait = True
    return fait


def sans_traits(t, st):
    """caractéristiques (et leur trait) masquées dans le modèle de FM PlayerFootednessAndTraitsSection posé ici :
    règles « #id » dans notre feuille, attachée à l'emplacement (elle vaut pour le contenu du modèle)"""
    transparent = {"r": 0, "g": 0, "b": 0, "a": 0}
    cadre = [(m.P["background-color"][0], "", [(4, transparent)])] + [
        (m.P[k][0], "", [(3, m.px(0))]) for k in ("padding-left", "padding-right", "padding-top", "padding-bottom",
                                                   "border-top-width", "border-bottom-width", "border-left-width",
                                                   "border-right-width")]
    for nom_id, props in (("traits-divider", [(m.DISPLAY, "", [(1, 6)])]),
                          ("PlayerTraitsFrame", [(m.DISPLAY, "", [(1, 6)])]),
                          ("FootednessAndTraitsFrame", cadre)):   # v8 : plus d'encadré autour des pieds
        idx = st.add_rule(props + [(-1, m.REPERE, [(2, float(VERSION))])])
        st.sh["m_Rules"][idx]["m_ComplexSelectors"] = [{"m_Specificity": 100, "ruleIndex": idx, "m_Selectors": [
            {"m_Parts": [{"m_Value": nom_id, "m_Type": 6}], "m_PreviousRelationship": 0}]}]
    slot = next((r for r in t.walk() if t.name(r) == "FootednessSlot"), None)
    if slot is not None:
        m.attacher_feuille(t, slot)
    return slot


def vider(t, st, nom, src):
    """panneau des attributs : enfants masqués, texte centré à la place"""
    panneau = next((r for r in t.walk() if t.name(r) == VIDES[nom]), None)
    if panneau is None:
        return [f"aucun panneau #{VIDES[nom]} trouvé"]
    m.regle_classe(st, m.CLASSE_MASQUE, [(m.DISPLAY, "", [(1, 6)])])
    for k in t.children(panneau):
        if typ(t, k).endswith("Component"):   # BindingVariablesComponent… : pas des éléments affichés
            continue
        m.attacher_feuille(t, k)
        t.elem(k)["m_Classes"] = (t.elem(k).get("m_Classes") or []) + [m.CLASSE_MASQUE]
    boite = plain(t, panneau, None, [CLASSE], NOM)
    m.regle(st, t, boite, {"flex-grow": 1, "justify-content": "center", "align-items": "center", "min-height": 200,
                           "padding-left": 24, "padding-right": 24})
    tx = m.texte_fixe(t, src["nombre"], boite, TEXTE_VIDE, ["global-text-secondary"])
    m.regle(st, t, tx, {"font-size": 18})
    return [f"attributs de la progression masqués, texte au milieu (#{VIDES[nom]})"]


def construire(t, st, nom, src):
    m.neutraliser_regles(st)
    nettoyer(t)
    bl = blocs(t)
    if not bl:
        return ["aucun bloc d'attributs trouvé"]
    for k, v in geo(nom).items():           # les briques de la fiche lisent ces réglages du module
        setattr(m, k, v)
    m.regle_classe(st, m.CLASSE_MASQUE, [(m.DISPLAY, "", [(1, 6)])])
    for i, c in enumerate(m.COULEURS):
        m.regle_classe(st, f"uipicker-mb-bande-{i}", [
            (-1, "--track-width", [(2, m.DIAMETRE * (m.BORNES[i] - (m.BORNES[i - 1] if i else 0)) / 2)]),
            (-1, "--track-colour", [(4, {"r": 0, "g": 0, "b": 0, "a": 0})]),
            (-1, "--current-colour", [(4, dict(zip("rgba", (*c, 1.0))))]),
            (-1, "--line-width", [(2, 0.0)]), (-1, "--line-colour", [(4, {"r": 0, "g": 0, "b": 0, "a": 0})])])
    msgs, erreurs, masques = [], 0, 0
    slot = sans_traits(t, st) if nom in SANS_TRAITS else None
    for parent, index, suj, portee in bl:
        m.SUJET = suj
        for r in a_masquer(t, portee):
            m.attacher_feuille(t, r)
            t.elem(r)["m_Classes"] = (t.elem(r).get("m_Classes") or []) + [m.CLASSE_MASQUE]
            masques += 1
        m.attacher_feuille(t, parent)
        racine = plain(t, parent, index, [CLASSE], NOM)
        m.attacher_feuille(t, racine)
        m.regle(st, t, racine, {"flex-direction": "column", "flex-shrink": 0, "align-items": "center"})
        # v7 (le joueur : « le bouton Stats /90 partout où c'est pertinent, sauf l'infobulle ») : pas les petits
        # (carrousel, tableau réduit : pas la place pour 3 colonnes)
        if nom in GRANDS:   # v14 : sélecteur calé à droite, pizza au milieu de la place restante
            m.regle(st, t, racine, {"flex-direction": "column", "flex-shrink": 0, "align-items": "stretch"})
        if slot is not None:   # v8 : racine qui prend toute la place (pizza agrandie, pieds par-dessus en bas)
            m.regle(st, t, racine, {"flex-direction": "column", "flex-grow": 1, "align-items": "stretch"})
        modes = MODES_INDIV if slot is not None else MODES_GRANDS if nom in GRANDS else MODES
        erreurs += m.pizza_modes(t, st, src, racine, modes, pieds=slot,
                                 liste=not any(p in nom for p in PETITS))
        m.sans_souris(t, racine)
        msgs.append(f"pizza v{VERSION} sur « {m.SUJET} »")
    if slot is not None:   # pieds d'origine masqués (recopiés dans la pizza) ; SIVisible : ses enfants
        for k in t.children(slot):
            m.attacher_feuille(t, k)
            t.elem(k)["m_Classes"] = (t.elem(k).get("m_Classes") or []) + [m.CLASSE_MASQUE]
            masques += 1
        msgs.append("caractéristiques masquées, pieds sans cadre par-dessus la pizza")
    msgs = [f"{', '.join(msgs)} ; {masques} éléments d'attributs masqués"]
    if erreurs:
        msgs.append(f"{erreurs} valeur(s) sans chemin remplacé")
    return msgs


def appliquer():
    src, manque = m.sources()
    if manque:
        return ["modèles de FM introuvables : " + ", ".join(manque)]
    msgs, ecrit = [], False
    for nom in TOUS:
        o = fc.ouvrir(nom)
        if o is None:
            msgs.append(f"{nom} introuvable")
            continue
        bundle, obj, tt, t = o
        araignees = [r for r in t.walk() if typ(t, r).endswith("FMSpiderChart")] if nom in POLYGONES else []
        fait_attr = nom not in MODELES + list(VIDES) or any(CLASSE in (t.elem(r).get("m_Classes") or [])
                                               for r in t.walk() if t.name(r) == NOM)
        if fait_attr and all(CLASSE_POLY in (t.elem(r).get("m_Classes") or []) for r in araignees):
            continue
        st = Styles(bundle, tt)
        m.neutraliser_regles(st)
        nettoyer(t)
        res = construire(t, st, nom, src) if nom in MODELES else vider(t, st, nom, src) if nom in VIDES else []
        if any(x.startswith("aucun") for x in res):
            msgs += [f"{nom} : {x}" for x in res]
            continue
        if araignees:
            m.regle_classe(st, m.CLASSE_MASQUE, [(m.DISPLAY, "", [(1, 6)])])
            for r in araignees:
                m.attacher_feuille(t, r)
                t.elem(r)["m_Classes"] = (t.elem(r).get("m_Classes") or []) + [m.CLASSE_MASQUE, CLASSE_POLY]
            res.append(f"{len(araignees)} polygone(s) masqué(s)")
        # v15 (le joueur : « certains ont toujours le polygone ») : vue liste forcée quel que soit leur choix dans FM
        forces = m.forcer_liste(t)
        if forces:
            res.append(f"vue liste forcée ({forces} liaison(s) polygonselected)")
        msgs += [f"{nom} : {x}" for x in res]
        st.save()
        fc.enregistrer(*o)
        ecrit = True
    if ecrit:
        nb.save_all()
    return msgs


def retirer():
    msgs = []
    for nom in TOUS:
        o = fc.ouvrir(nom)
        if o is None:
            continue
        bundle, obj, tt, t = o
        if not nettoyer(t):
            continue
        st = Styles(bundle, tt)
        m.neutraliser_regles(st)
        st.save()
        fc.enregistrer(*o)
        msgs.append(f"{nom} : attributs de retour")
    if msgs:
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
