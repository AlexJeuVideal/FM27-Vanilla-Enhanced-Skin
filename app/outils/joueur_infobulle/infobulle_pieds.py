"""Infobulle du joueur (survol d'un joueur) : style médiatique sous la personnalité, Réputation en bas, et pieds.

- ligne "Style médiatique" sous "Personnalité" + Réputation en bas (fonctions de joueur_fiche\\style_mediatique.py) ;
- joueurs de champ : pied gauche + pied droit (ou le meilleur pied) sous la colonne Physique ; les caractéristiques
  restent dans Infos ;
- gardiens : le "Meilleur pied" reste dans Infos ; les caractéristiques sont retirées
  (le trait de séparation entre meilleur pied et caractéristiques est retiré pour ne pas laisser de double trait).
⚠ À appliquer AVANT style_mediatique.py (fiche) : le bloc des pieds est recopié du tableau d'attributs d'origine.
v23 (2026-12-12, ESSAI, réglage stats90_actif()) : 3 choix Attr. / Poly. / /90 (ButtonGroup à la place de la case du
polygone, variable de session Int sur « Content » devenu BindingSetter) ; /90 = liste Stats /90 de Moneyball (3
colonnes), pastilles à l'échelle du poste de base. Réglage coupé (ou mode Moneyball) = v22 telle quelle.

Usage (jeu fermé) : infobulle_pieds.py appliquer [--dry-run] | retirer | etat | si-actif
"""
import copy
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "commun"))
import chemins  # noqa: E402,F401  (dossiers des catégories : les scripts s'importent entre eux)
import notes_au_lieu_des_libelles as nb  # noqa: E402  (lecture / écriture des modèles d'écrans)
import sauvegarde_originaux as backup  # noqa: E402
from arbre import Tree, named, PROPRIETES  # noqa: E402
PROPRIETES.update({"height": (131087, 3), "max-height": (131094, 3), "width": (131105, 3)})   # comme fiche_joueur_plus
for _k, _v in {"margin-top": (131093, 3), "align-self": (131074, 7), "margin-right": (131092, 3),
               "text-overflow": (196609, 7), "white-space": (65552, 7),
               "padding-left": (131099, 3)}.items():   # v17 (comme entete_tuile)
    PROPRIETES.setdefault(_k, _v)
from elements import typ, move, plain  # noqa: E402
from attributs_tout_cocher import ouvrir  # noqa: E402  (fiche d'origine sauvegardée)
import style_mediatique as sm_fiche  # noqa: E402  (ligne Style médiatique, Réputation en bas)
from style_mediatique import has_media  # noqa: E402
import lancer  # noqa: E402  (retirer : tout le skin refait après la restauration)

# =====================================================================================================
#  RÉGLAGES MODIFIABLES (True = activé, False = désactivé)
# =====================================================================================================
STYLE_MEDIATIQUE = True                      # ligne "Style médiatique" sous "Personnalité" (+ Réputation en bas,
                                             # réglage REPUTATION_EN_BAS de style_mediatique.py)
INFOBULLE_PIED_SOUS_PHYSIQUE = True          # joueurs de champ : pied(s) sous la colonne Physique
INFOBULLE_PIEDS = "les_deux"                 # "les_deux" : pied gauche + pied droit (comme le Rapport joueur)
                                             # "meilleur" : seulement le meilleur pied
INFOBULLE_PIEDS_CENTRES = True               # pied gauche + pied droit centrés sous Physique (sinon calés à gauche)
INFOBULLE_GARDIEN_SANS_CARACTERISTIQUES = True   # gardiens : meilleur pied gardé dans Infos, caractéristiques retirées
INFOBULLE_BOUTON_POLYGONE = True             # v10 : réglage lisible (voir REGLAGE_POLYGONE) ; v8 en jeu : même un texte clignote, la bascule elle-même casse l'infobulle ; bouton en haut à droite d'Infos : polygone à la place des attributs
                                             # (le joueur, 2026-11-12) ; False le retire. v1 à v3 (variables de
                                             # BindingVariablesComponent) : aiguillage SANS enfant en jeu (console du
                                             # mod) ; v4 : réglage global REGLAGE_POLYGONE. Le clic ferme l'infobulle :
                                             # le changement se voit au survol suivant
# =====================================================================================================

INFOBULLE = "PlayerAttributesTooltipBlock"
MARKER = os.path.join(backup.BACKUP_DIR, "infobulle_pieds.actif")
NOM_PIED_PHYSIQUE = "UIPickerMeilleurPiedPhysique"
NOM_DEUX_PIEDS = "UIPickerDeuxPiedsPhysique"
NOM_TRAIT_PIEDS = "UIPickerTraitPieds"
PIEDS_SOURCE = "AttributesTableTemplate"     # tableau d'attributs du Rapport joueur : contient le bloc des deux pieds
PIEDS_MODELE = "PlayerReportFootednessBlock"
NOM_GARDIEN_SEUL = "UIPickerGardienSeulement"
NOM_CHAMP_SEUL = "UIPickerChampSeulement"
NOM_POLYGONE_INFOBULLE = "UIPickerPolygoneInfobulle"
FICHE = "PlayerAttributesLargeBlock"         # fiche joueur d'origine : aiguillage attributs / polygone + bouton
# variable de l'aiguillage, simple (comme {positionmask}{Int|0|} de l'infobulle) : remise à faux à chaque ouverture.
# v1 la gardait pour la session : en jeu zone vide au départ, et une fois cliqué l'infobulle ne s'ouvrait plus
VARIABLE_POLYGONE = ",{polygonselected}{Bool|0|}"
VERSION_POLYGONE = "uipicker-infobulle-polygone-v22"   # +1 à chaque modif : refaite au prochain passage
NOM_PIEDS_POLYGONE = "UIPickerPiedsPolygone"           # v13 : pieds sous le polygone (joueurs de champ)
RAYON_POLYGONE_INFOBULLE = 31                          # v16 : rayon du polygone en % de sa boîte (FM : 34,8)
# v17 (le joueur, 2026-11-11) : vue polygone = colonne gauche (Dispo. transfert | prêt, caractéristiques, pieds) |
# trait | polygone calé à droite
LARGEUR_POLYGONE = 58                                  # % de la zone pour la boîte du polygone (le reste : colonne gauche)
POLYGONE_DROITE = 0                                    # px : écart de la boîte du polygone au trait d'Infos (v17 : 4)
POLYGONE_DECALAGE = 12                                 # v18 (le joueur : « légèrement plus à droite ») : marge
                                                       # intérieure gauche de la boîte (polygone centré décalé de 6 px)
PIEDS_BAS = 12                                         # v18 : pieds un peu surélevés (v17 : 6 px)
STATUT = "PlayerTransferStatusTile_2x2"                # cadres Dispo. transfert / prêt (comme entete_tuile)
STATUT_CADRES = ["transfer-status-text", "loan-status-text"]
TRAITS = "PlayerTraitsFrameList"                       # cadre Caractéristiques de la fiche (titre + liste)
# v21 : ligne de FM SANS infobulle (PlayerTraitsRow12px de la fiche a la description en infobulle : au survol, elle
# fermait la nôtre). PlayerTraitRow (gameworld) : icône + nom, paramètre « trait ». Vérifiée dans m_Container
LIGNE_SANS_INFOBULLE = ("d0b8b323e750dd24faab0ba8074c6ef0", "trait")   # (GUID Addressables, paramètre de ligne)
LIGNE = "PlayerTraitRow"
# v23 (le joueur, 2026-11-11 : logos trop gros, image sans taille dans le modèle) : puce de la fiche au lieu du logo.
# ⚠ PlayerTraitRow sert aussi à TrainingOverviewTile_8x4 (vanilla) : puce là aussi (accepté par le joueur)
VERSION_LIGNE = "uipicker-ligne-puce-v1"
PUCE_SOURCE = "PlayerTraitsRow12px"                    # #IconFrame / #Icon (.bullet-point) de la fiche
ESSAI_TEXTE_AU_LIEU_DU_POLYGONE = False# essai : texte « Infos » à la place du polygone (bascule seule)
# état du bouton : booléen global de FM, gardé hors de l'infobulle. v4-v9 : case de débogage
# `settings.MatchEnablePlaybackModeChangeOutput` → console v9 : une infobulle ne lit pas `settings.` (attributs ET
# polygone masqués). Racines lues dans les infobulles de FM : game. / human. / config. → v10 : option du manager
# « garder l'historique après la retraite » (seul booléen sous ces racines écrit par une case ; choix du joueur)
REGLAGE_POLYGONE = "game.gamecurrentmanager.keephistoryafterretirement"
REGLAGES_POLYGONE_ANCIENS = ("settings.MatchEnablePlaybackModeChangeOutput",)   # retirés au nettoyage
VARIABLE_POLYGONE_V1 =",{polygonselected}{Bool|0|(Session&#44;Implicit&#44;{}&#44;{uipicker-infobulle-polygone})}"

# v23 (le joueur, 2026-12-12) : 3 choix distincts dans la bulle, un seul actif : Attributs / Polygone / Stats /90.
# Un booléen ne suffit pas -> variable Int de SESSION (format de FM, gardée d'une bulle à l'autre, remise à 0 =
# Attributs au lancement de FM) posée sur « Content » (ancêtre commun du bouton et de la zone) transformé en
# BindingSetter (pas d'enveloppe : un contenu étiré dans un BindingSetter se tasse). Bouton = ButtonGroup (comme le
# sélecteur de postes de mb_bulle, vu marcher dans la bulle) ; zone = BindableSwitchElement sur la variable (enfant 0
# attributs, 1 polygone v22, 2 liste Stats /90). Réglage coupé ou mode Moneyball : v22 telle quelle (case, booléen).
OPTION_STATS90 = "infobulle_stats90"          # sous-option (options.OPTIONS, script infobulle_pieds) : « avec » = 3 choix
MARKER_STATS90 = os.path.join(backup.BACKUP_DIR, "infobulle_stats90.actif")   # sinon : fonction facultative (marqueur)
MARKER_MONEYBALL = os.path.join(backup.BACKUP_DIR, "moneyball.actif")          # mode Moneyball : passe par-dessus
import langue  # noqa: E402
VERSION_TROIS_CHOIX = "uipicker-infobulle-polygone-v23" + langue.SUFFIXE   # liste Stats /90 traduite (mb_fiche.TRAD)
VAR_CHOIX = "uipickerbullechoix"              # 0 Attributs, 1 Polygone, 2 Stats /90
CLASSE_VARS_CHOIX = "uipicker-infobulle-choix-vars"   # repère de « Content » devenu BindingSetter (rendu au retrait)
NOM_CHOIX = "UIPickerChoixInfobulle"
NOM_STATS90 = "UIPickerStats90Infobulle"
LIBELLES_CHOIX = ("Attr.", "Poly.", "/90")    # FR seul (essai) ; courts : place de l'ancienne case
HAUT_BOUTON_CHOIX = 20
PADDING_BOUTON_CHOIX = 5
VAR_BS = "uipickerbs"                         # préfixe des variables du poste de base (chaîne DEPARTS de mb_fiche)
HAUT_LIGNE_S90 = 19                           # px : 12 lignes (Défense) + titre dans ~290 px de la bulle
LARGEUR_VALEUR_S90 = 40
GARDIEN_A_LA_PLACE_D_ATTAQUE = True           # 1re colonne : Attaque (joueurs de champ) / Gardien (gardiens) : tient
                                              # en hauteur (Attaque + Gardien = 13 lignes + 2 titres : trop haut)


def stats90_actif():
    """choix Stats /90 de la bulle : sous-option OPTION_STATS90 = « avec » si elle existe, sinon marqueur
    MARKER_STATS90 (ou UIPICKER_OPTION_infobulle_stats90 pour un essai) ; toujours coupé en mode Moneyball"""
    if os.path.exists(MARKER_MONEYBALL):
        return False
    try:
        import options
        if OPTION_STATS90 in options.OPTIONS:
            return options.get(OPTION_STATS90) == "avec"
    except ImportError:
        pass
    v = os.environ.get("UIPICKER_OPTION_" + OPTION_STATS90)
    if v:
        return v == "avec"
    return os.path.exists(MARKER_STATS90)


# ---------- 2. infobulle : meilleur pied / caractéristiques ----------
def tooltip_parts(t):
    switch = next((r for r in t.walk() if t.binding(r) and t.binding(r).lower() == "player.isgoalkeeper"), None)
    outfielder = next((c for c in t.children(switch) if t.name(c) == "Outfielder"), None) if switch else None
    physical = None
    if outfielder:
        lst = next((r for r in t.walk(outfielder) if (t.binding(r) or "").lower() == "player.attributesphysical"), None)
        physical = t.parent.get(t.parent.get(lst)) if lst else None   # colonne qui contient la section Physique
    def in_copy(r):   # la copie sous Physique contient aussi le composant "pied" : on ne veut que l'original
        while r in t.parent:
            if t.name(r) == NOM_PIED_PHYSIQUE:
                return True
            r = t.parent[r]
        return False

    foot_comp = next((r for r in t.walk() if not in_copy(r) and any("Footedness.PreferredFoot" in (p.get("value") or "")
                                                                     for p in t.elem(r).get("m_Properties") or [])), None)
    foot_block = t.parent.get(t.parent.get(foot_comp)) if foot_comp else None   # titre + valeur
    foot_container = t.parent.get(foot_block) if foot_block else None          # conteneur dans Infos
    traits = next((r for r in t.walk() if t.name(r) == "Traits"), None)
    traits_container = t.parent.get(traits) if traits else None
    visible_model = next((r for r in t.walk() if t.name(r) == "PersonalityVisibleForActualPlayer"), None)
    return switch, physical, foot_block, foot_container, traits_container, visible_model




def feet_under_physical(t, physical, foot_block):
    """joueurs de champ : pied(s) en bas de la colonne Physique, selon INFOBULLE_PIEDS"""
    msgs = []
    want_two = INFOBULLE_PIEDS == "les_deux"
    # on retire la version qui ne correspond plus au réglage
    for r in named(t, NOM_DEUX_PIEDS if not want_two else NOM_PIED_PHYSIQUE) + (named(t, NOM_TRAIT_PIEDS) if not want_two else []):
        t.remove(r)
        msgs.append("ancienne version des pieds sous Physique retirée")

    if want_two and not named(t, NOM_DEUX_PIEDS):
        # même rendu que le Rapport joueur : un trait puis le bloc "Pied gauche / Pied droit" avec leurs barres
        _, _, stt = nb.find_vta(PIEDS_SOURCE)
        if stt is None:
            return msgs + [f"{PIEDS_SOURCE} introuvable (le jeu a changé ?), pieds non ajoutés"]
        s = Tree(stt)
        feet = next((r for r in s.walk() if s.elem(r).get("m_TemplateAlias") == PIEDS_MODELE), None)
        using = next((u for u in stt.get("m_Usings") or [] if u.get("alias") == PIEDS_MODELE), None)
        if feet is None or using is None:
            return msgs + [f"bloc {PIEDS_MODELE} introuvable dans {PIEDS_SOURCE}, pieds non ajoutés"]
        kids = s.children(s.parent[feet])
        i = kids.index(feet)
        divider = kids[i - 1] if i > 0 and s.elem(kids[i - 1]).get("m_TemplateAlias", "").startswith("layout-divider") else None
        if divider is not None:
            new_div = t.clone(divider, physical, src=s)
            t.sd(new_div)["name"] = NOM_TRAIT_PIEDS
        new_feet = t.clone(feet, physical, src=s)
        t.sd(new_feet)["name"] = NOM_DEUX_PIEDS
        if not any(u.get("alias") == PIEDS_MODELE for u in t.tt.get("m_Usings") or []):
            t.tt["m_Usings"].append(copy.deepcopy(using))   # déclare le modèle inclus (par son identifiant)
        msgs.append("joueurs de champ : pied gauche + pied droit ajoutés sous Physique")

    # centrage : le conteneur du bloc occupe toute la largeur, son contenu (les deux pieds) se centre en groupe
    for r in named(t, NOM_DEUX_PIEDS):
        cls = t.elem(r).setdefault("m_Classes", [])
        if INFOBULLE_PIEDS_CENTRES and "align-items-center" not in cls:
            cls.append("align-items-center")
            msgs.append("pieds centrés sous Physique")
        elif not INFOBULLE_PIEDS_CENTRES and "align-items-center" in cls:
            cls.remove("align-items-center")
            msgs.append("pieds recalés à gauche")

    if not want_two and not named(t, NOM_PIED_PHYSIQUE):
        new = t.clone(foot_block, physical)
        t.sd(new)["name"] = NOM_PIED_PHYSIQUE
        cls = t.elem(new).setdefault("m_Classes", [])
        for c in ("align-self-stretch", "margin-top-global-gap-regular"):
            if c not in cls:
                cls.append(c)
        title = t.children(new)[0]   # titre "Meilleur pied" au style des titres de colonne (comme "Physique")
        if t.sd(title).get("TextBinding"):
            t.elem(title)["m_Classes"] = ["secondary-text-colour", "condensed-xs-regular", "margin-bottom-4"]
        msgs.append("joueurs de champ : meilleur pied ajouté sous Physique")
    return msgs


def tooltip_foot(t):
    msgs = []
    switch, physical, foot_block, foot_cont, traits_cont, vis = tooltip_parts(t)
    if None in (switch, physical, foot_block, foot_cont, traits_cont, vis):
        return ["éléments de l'infobulle introuvables (le jeu a changé ?), ignoré"]

    if INFOBULLE_PIED_SOUS_PHYSIQUE:
        msgs += feet_under_physical(t, physical, foot_block)

    if INFOBULLE_PIED_SOUS_PHYSIQUE and t.name(foot_cont) != NOM_GARDIEN_SEUL:
        t.to_visible(foot_cont, vis, "player.IsGoalkeeper", invert=False, name=NOM_GARDIEN_SEUL)
        msgs.append("Infos : meilleur pied affiché pour les gardiens seulement")

    if INFOBULLE_GARDIEN_SANS_CARACTERISTIQUES and t.name(traits_cont) != NOM_CHAMP_SEUL:
        t.to_visible(traits_cont, vis, "player.IsGoalkeeper", invert=True, name=NOM_CHAMP_SEUL)
        msgs.append("Infos : caractéristiques retirées pour les gardiens")

    # trait de séparation entre meilleur pied et caractéristiques : ferait un double trait / un trait orphelin
    if INFOBULLE_PIED_SOUS_PHYSIQUE or INFOBULLE_GARDIEN_SANS_CARACTERISTIQUES:
        parent = t.parent.get(traits_cont)
        kids = t.children(parent)
        i = kids.index(traits_cont)
        if i > 0 and kids[i - 1] != foot_cont and t.elem(kids[i - 1]).get("m_TemplateAlias", "").startswith("layout-divider"):
            t.remove(kids[i - 1])
            msgs.append("Infos : trait de séparation en trop retiré")
    return msgs

# ---------- 3. infobulle : bouton polygone (à la place des attributs) ----------
def tooltip_polygon(t, trois=False):
    """bouton du polygone de la fiche (case + icône + infobulle) en haut à droite d'Infos ; coché, le polygone de FM
    prend la place des attributs. État = réglage global REGLAGE_POLYGONE (gardé d'une infobulle à l'autre ; le clic
    ferme l'infobulle, le changement se voit au survol suivant). Éléments recopiés de la fiche d'origine.
    trois (v23) : 3 choix Attr. / Poly. / /90 au lieu de la case (trois_choix)"""
    version = VERSION_TROIS_CHOIX if trois else VERSION_POLYGONE
    if any(version in (t.elem(r).get("m_Classes") or []) for r in named(t, NOM_POLYGONE_INFOBULLE)):
        return []
    if trois:   # v23 : vérifié avant de défaire la version en place (sinon v22 retirée sans rien à la place)
        o = ouvrir(FICHE, depart_original=True)
        s = o and o[3]
        sws = s and next((r for r in s.walk() if typ(s, r) == "SI.Bindable.BindableSwitchElement"
                          and s.binding(r) == "polygonselected"), None)
        if not sws or len(s.children(sws)) != 2 or not any(typ(s, r) == "FM.UI.FMSpiderChart"
                                                            for r in s.walk(s.children(sws)[1])):
            return ["infobulle : polygone de la fiche introuvable (le jeu a changé ?), 3 choix ignorés"]
    tooltip_sans_polygon(t)   # version précédente : refaite
    o = ouvrir(FICHE, depart_original=True)
    src = o and o[3]
    sw_src = src and next((r for r in src.walk() if typ(src, r) == "SI.Bindable.BindableSwitchElement"
                           and src.binding(r) == "polygonselected"), None)
    case = src and next((r for r in src.walk() if typ(src, r) == "SI.Bindable.SICheckBox"
                         and (src.sd(r).get("SelectionBinding") or {}).get("m_path") == "polygonselected"), None)
    attrs = next((r for r in t.walk() if t.binding(r) == "player.IsGoalkeeper"
                  and typ(t, r) == "SI.Bindable.BindableSwitchElement"), None)
    # v23 : « RightBlock » depuis FM 27.2 (avant : « Frame »)
    infos = next((k for k in t.children(t.parent[attrs]) if t.name(k) in ("Frame", "RightBlock")), None) \
        if attrs else None
    tete = infos and next((r for r in t.walk(infos)
                           if "justify-content-space-between" in (t.elem(r).get("m_Classes") or [])), None)
    if None in (sw_src, case, attrs, tete) or len(src.children(sw_src)) != 2:
        return ["infobulle : aiguillage / bouton du polygone ou en-tête Infos introuvable (le jeu a changé ?), ignoré"]
    if trois:
        return trois_choix(t, src, sw_src, case, attrs, tete)

    # attributs et polygone tous les deux construits à l'ouverture, un seul affiché (SIVisible sur le réglage global
    # REGLAGE_POLYGONE, comme les lignes gardien / joueur de champ de l'infobulle). v4 / v5 : aiguillage de FM
    # (BindableSwitchElement) : rien au départ, puis polygone 1 s et infobulle qui clignote (il construit son enfant
    # après coup : l'infobulle change de taille sous la souris). Variables de l'infobulle : jamais lues (console du mod)
    vis = next((r for r in t.walk() if t.name(r) == "PersonalityVisibleForActualPlayer"), None)
    col_src = src.children(sw_src)[1]
    if vis is None:
        return ["infobulle : modèle d'affichage conditionnel introuvable (le jeu a changé ?), ignoré"]
    p = t.parent[attrs]
    sw = plain(t, p, t.children(p).index(attrs), list(t.elem(attrs).get("m_Classes") or []) + [VERSION_POLYGONE],
               NOM_POLYGONE_INFOBULLE)
    t.elem(sw)["m_RuleIndex"] = -1
    boite = plain(t, sw, None, ["flex-grow-class", "height-100-percent"])
    t.elem(boite)["m_RuleIndex"] = -1
    move(t, attrs, boite)
    t.to_visible(boite, vis, REGLAGE_POLYGONE, invert=True, name="")
    col = t.clone(col_src, sw, None, src=src)
    t.styles.copy_from(src.styles, t, col)
    t.to_visible(col, vis, REGLAGE_POLYGONE, invert=False, name="")
    for x in (boite, col):   # construits dès l'ouverture, même cachés (pas après coup, sous la souris)
        if "AlwaysInstantiate" in t.sd(x):
            t.sd(x)["AlwaysInstantiate"] = 1
    msgs = polygone_colonne(t, col, src, tete, vis)
    if isinstance(msgs, str):
        return [msgs]
    # bouton en haut à droite d'Infos (ligne du titre, déjà « space-between »)
    b = t.clone(case, tete, None, src=src)
    t.styles.copy_from(src.styles, t, b)
    t.sd(b)["SelectionBinding"]["m_path"] = REGLAGE_POLYGONE   # le clic ferme l'infobulle : effet au prochain survol
    # v11 : sans l'infobulle « Analyse des attributs » de la case (infobulle dans l'infobulle ; v10 en jeu : le joueur
    # cliqué ne rouvrait plus la sienne avant un changement d'écran)
    for k in [r for r in t.walk(b) if typ(t, r) == "SI.Bindable.Tooltip"]:
        t.remove(k)
    used = {src.elem(x).get("m_TemplateAlias") for x in list(src.walk(sw_src)) + list(src.walk(case))} - {None, ""}
    for u in src.tt.get("m_Usings") or []:
        if u.get("alias") in used and not any(v.get("alias") == u["alias"] for v in t.tt["m_Usings"]):
            t.tt["m_Usings"].append(dict(u))
    return ["bouton du polygone en haut à droite d'Infos : polygone à la place des attributs"] + msgs


def polygone_colonne(t, col, src, tete, vis):
    """colonne du polygone recopiée de la fiche (col) : mise en page de la bulle (v5-v22) ; messages ou erreur (str)"""
    # colonne du polygone : mise en page de la fiche (flex-grow, contenu centré) sans sa marge droite. v5-v11 : taille
    # fixe 440 x 230 + overflow hidden (contre le clignotement, dû en fait au réglage illisible) → textes mordus, polygone
    # en haut (le joueur, 2026-11-12 : « bien centré, tous les textes comme il faut »)
    t.elem(col)["m_Classes"] = [c for c in t.elem(col).get("m_Classes") or [] if c != "margin-right-global-gap-large"]
    # v16 (le joueur : textes trop proches) : polygone un peu plus petit (rayon en % de sa boîte, FM 34,8)
    for r in [r for r in t.walk(col) if typ(t, r) == "FM.UI.FMSpiderChart"]:
        t.sd(r)["SpiderChartRadiusPercentage"] = float(RAYON_POLYGONE_INFOBULLE)
    if ESSAI_TEXTE_AU_LIEU_DU_POLYGONE:   # essai : la bascule seule, sans le polygone (v2 en jeu : il plantait)
        for k in list(t.children(col)):
            t.remove(k)
        titre = next(r for r in t.walk(tete) if typ(t, r) == "SI.Bindable.SIText")
        t.clone(titre, col)
    return colonne_gauche(t, col, vis, src)


# ---------- 3 bis. v23 : 3 choix Attributs / Polygone / Stats /90 ----------
class _Regles:
    """règles intégrées partagées (mêmes propriétés = même règle : la liste a ~3000 éléments)"""

    def __init__(self, m, st):
        self.m, self.st, self.vu = m, st, {}

    def __call__(self, t, r, css):
        cle = repr(css)
        if cle not in self.vu:
            self.m.regle(self.st, t, r, css)
            self.vu[cle] = t.elem(r)["m_RuleIndex"]
        t.elem(r)["m_RuleIndex"] = self.vu[cle]


def transplanter(t, cible, donneur, nom):
    """cible (gardée à sa place, avec ses enfants, classes et règle) prend le type et les données sérialisées de
    donneur (élément sans enfants, retiré ensuite) ; comme Tree.to_visible"""
    e, d = t.elem(cible), t.elem(donneur)
    ancien = e["m_SerializedData"]["rid"]
    neuf = d["m_SerializedData"]["rid"]
    e["m_FullTypeName"] = d["m_FullTypeName"]
    e["m_SerializedData"] = {"rid": neuf}
    t.refs[neuf]["data"]["uxmlAssetId"] = e["m_Id"]
    t.refs[neuf]["data"]["name"] = nom
    p = t.parent.pop(donneur)
    t.elem(p)["m_Children"] = [k for k in t.elem(p)["m_Children"] if k["rid"] != donneur]
    parti = (t.closure(donneur) - t.closure(neuf)) | t.closure(ancien)
    t.tt["references"]["RefIds"] = [r for r in t.tt["references"]["RefIds"] if r and r["rid"] not in parti]
    for g in parti:
        t.refs.pop(g, None)


def ints(noms_valeurs):
    return [{"m_name": n, "m_scopeValue": {"m_serializedData": f"Int|{v}|"}} for n, v in noms_valeurs]


def trois_choix(t, src, sw_src, case, attrs, tete):
    """v23 : ButtonGroup Attr. / Poly. / /90 à la place de la case ; zone = aiguillage sur VAR_CHOIX (variable de
    session posée sur « Content », devenu BindingSetter) : attributs | polygone v22 | liste Stats /90"""
    import mb_fiche as m   # briques de Moneyball (importées, jamais modifiées)
    srcs, manque = m.sources()
    vis = next((r for r in t.walk() if t.name(r) == "PersonalityVisibleForActualPlayer"), None)
    contenu = t.parent[attrs]
    if manque or vis is None:
        return ["infobulle : modèles de FM introuvables pour les 3 choix (" + ", ".join(manque or ["affichage"])
                + "), ignoré"]
    st = t.styles
    regle = _Regles(m, st)

    # variable du choix sur « Content » (ancêtre commun du bouton d'Infos et de la zone des attributs)
    donneur = m.copie(t, srcs["regleur"], contenu)
    sv = t.sd(donneur)
    sv["ValueVariables"] = [{"m_name": VAR_CHOIX, "m_scopeValue": {
        "m_serializedData": f"Int|0|(Session,Implicit,{{{VAR_CHOIX}}},{{{VAR_CHOIX}}})"}}]
    sv["ValueVariables_UxmlAttributeFlags"] = 1
    sv["BindFunction"] = []
    sv["BindFunction_UxmlAttributeFlags"] = 1
    transplanter(t, contenu, donneur, t.name(contenu))
    t.elem(contenu)["m_Classes"] = list(t.elem(contenu).get("m_Classes") or []) + [CLASSE_VARS_CHOIX]

    # zone : aiguillage sur le choix, à la place des attributs (même conteneur nommé que la v22 : mb_bulle le masque)
    sw = plain(t, contenu, t.children(contenu).index(attrs),
               list(t.elem(attrs).get("m_Classes") or []) + [VERSION_TROIS_CHOIX], NOM_POLYGONE_INFOBULLE)
    t.elem(sw)["m_RuleIndex"] = -1
    aig = m.copie(t, srcs["aiguillage"], sw)
    sd = t.sd(aig)
    sd["Binding"] = copy.deepcopy(sd["Binding"])
    sd["Binding"]["m_kind"] = 1
    sd["Binding"]["m_direct"]["Path"]["m_path"] = VAR_CHOIX
    if "AlwaysInstantiate" in sd:
        sd["AlwaysInstantiate"] = 0
    t.elem(aig)["m_Classes"] = ["flex-grow-class", "height-100-percent"]
    boite = plain(t, aig, None, ["flex-grow-class", "height-100-percent"])          # 0 : attributs
    t.elem(boite)["m_RuleIndex"] = -1
    move(t, attrs, boite)
    col = t.clone(src.children(sw_src)[1], aig, None, src=src)                       # 1 : polygone (v22)
    t.styles.copy_from(src.styles, t, col)
    msgs = polygone_colonne(t, col, src, tete, vis)
    if isinstance(msgs, str):
        return [msgs]
    zone = plain(t, aig, None, ["flex-grow-class", "height-100-percent"], NOM_STATS90)   # 2 : Stats /90
    t.elem(zone)["m_RuleIndex"] = -1
    ancien_sujet = m.SUJET
    m.SUJET = "player."   # chemin des stats dans la bulle (mb_bulle)
    try:
        erreurs = liste_stats90(t, m, srcs, regle, zone, vis)
    finally:
        m.SUJET = ancien_sujet
    m.sans_souris(t, zone)   # décor reconstruit sans souris (piège du clic qui ne marche qu'une fois)

    # bouton : 3 choix à la place de la case, en haut à droite d'Infos
    bas = plain(t, tete, None, ["row-direction-normal"], NOM_CHOIX)
    t.elem(bas)["m_RuleIndex"] = -1
    grp = m.copie(t, srcs["groupe"], bas)
    for k in ("SelectionBinding", "CurrentSelectedIdBinding"):
        t.sd(grp)[k] = {"m_path": VAR_CHOIX}
        t.sd(grp)[k + "_UxmlAttributeFlags"] = 1
    regle(t, grp, {"flex-direction": "row", "flex-shrink": 0})
    for libelle in LIBELLES_CHOIX:
        b = m.copie(t, srcs["bouton"], grp, avec_enfants=True, garder_classes=True)
        t.sd(b)["Events"] = {"m_bytes": []}
        t.sd(b)["name"] = ""
        for c in list(t.children(b)):
            t.remove(c)
        m.texte_fixe(t, srcs["nombre"], b, libelle, ["body-xs-regular", "global-text-primary"])
        regle(t, b, {"margin-left": 2, "padding-left": PADDING_BOUTON_CHOIX, "padding-right": PADDING_BOUTON_CHOIX,
                     "height": HAUT_BOUTON_CHOIX, "justify-content": "center", "align-items": "center"})
    m.sans_souris(t, bas)   # tout sauf le ButtonGroup ignore la souris ; boutons focusable 0
    used = {src.elem(x).get("m_TemplateAlias") for x in src.walk(sw_src)} - {None, ""}
    for u in src.tt.get("m_Usings") or []:
        if u.get("alias") in used and not any(v.get("alias") == u["alias"] for v in t.tt["m_Usings"]):
            t.tt["m_Usings"].append(dict(u))
    out = ["3 choix Attr. / Poly. / /90 en haut à droite d'Infos (variable de session " + VAR_CHOIX + ")"] + msgs
    out.append("liste Stats /90 (3 colonnes, pastilles à l'échelle du poste de base)")
    if erreurs:
        out.append(f"Stats /90 : {erreurs} valeur(s) sans chemin remplacé")
    return out


def chaine_poste(t, m, vars_):
    """variable VAR_BS + "poste" = n° de POSTES du poste de base (player.BestSinglePositionMask), réglée à l'ouverture
    par la chaîne DEPARTS de mb_fiche (d0 -> d1 -> … -> poste ; ne LIT jamais la variable du poste)"""
    sv = t.sd(vars_)
    poste, zero = VAR_BS + "poste", VAR_BS + "zero"
    sv["ValueVariables"] = ints([(poste, 0), (zero, 0)] + [(f"{VAR_BS}d{i}", 0) for i in range(len(m.DEPARTS) - 1)])
    for masque, bouton in m.DEPARTS:
        sv["ValueVariables"] += ints([(f"{VAR_BS}m{masque}", masque), (f"{VAR_BS}b{bouton}", bouton)])
    sv["ValueVariables_UxmlAttributeFlags"] = 1
    modele_fn = next(f for f in sv["BindFunction"] if f["m_target"]["m_guid"] == m.FN_REGLER_SI)
    fns = []
    for i, (masque, bouton) in enumerate(m.DEPARTS):
        sinon = zero if i == 0 else f"{VAR_BS}d{i - 1}"
        dest = poste if i == len(m.DEPARTS) - 1 else f"{VAR_BS}d{i}"
        fn = copy.deepcopy(modele_fn)
        args = m.decode_args(fn["m_inputs"]["m_variable"]["m_argumentBytes"])
        chemins_ = iter([f"{VAR_BS}b{bouton}", sinon, dest, "player.BestSinglePositionMask", f"{VAR_BS}m{masque}"])
        for a in args:
            if a[0].startswith(b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]"):
                a[1] = m._chemin(next(chemins_))
            elif a[0].endswith(b"ComparisonOperator]"):
                a[1] = m.struct.pack("<i", 2)
            elif a[0] == b"SI.VisualScripting.BooleanVisualArg":
                a[1] = b"\x00"
        fn["m_inputs"]["m_variable"]["m_argumentBytes"] = m.encode_args(args)
        fns.append(fn)
    sv["BindFunction"] = fns
    sv["BindFunction_UxmlAttributeFlags"] = 1
    return poste


def liste_stats90(t, m, srcs, regle, zone, vis):
    """liste Stats /90 de mb_fiche (COLONNES_LISTE : titre + lignes libellé | 5 pastilles | valeur), SANS pizza ni
    sélecteur ; pastilles à l'échelle du poste de base (un jeu de pastilles allumées par poste de POSTES, sous un
    aiguillage sur le poste ; libellés, valeurs et pastilles éteintes communs). Renvoie le nb de valeurs sans chemin"""
    vars_ = m.copie(t, srcs["regleur"], zone)
    poste = chaine_poste(t, m, vars_)
    regle(t, vars_, {"flex-grow": 1, "flex-direction": "row", "justify-content": "space-around",
                     "align-items": "flex-start", "padding-top": 6, "padding-left": 4, "padding-right": 4,
                     "overflow": "hidden"})
    erreurs = 0
    for groupes in m.COLONNES_LISTE:
        colonne = plain(t, vars_, None, [])
        regle(t, colonne, {"flex-direction": "column", "flex-grow": 1, "flex-shrink": 1, "min-width": 0,
                           "margin-left": 6, "margin-right": 6})
        seul = GARDIEN_A_LA_PLACE_D_ATTAQUE and {g for g, _ in groupes} == {"Attaque", "Gardien"}
        for n_g, (titre, cles) in enumerate(groupes):
            dans = colonne
            if seul:   # Attaque : joueurs de champ ; Gardien : gardiens (même place)
                dans = plain(t, colonne, None, ["column-direction-normal", "align-self-stretch"])
                t.elem(dans)["m_RuleIndex"] = -1
                t.to_visible(dans, vis, "player.IsGoalkeeper", invert=(titre != "Gardien"), name="")
            erreurs += groupe_stats90(t, m, srcs, regle, dans, titre, cles, n_g > 0 and not seul, poste)
    return erreurs


def groupe_stats90(t, m, srcs, regle, parent, titre, cles, decale, poste):
    """titre à la couleur du genre, puis 3 colonnes de lignes : libellés | pastilles | valeurs"""
    H, n = HAUT_LIGNE_S90, len(cles)
    L = m.LARGEUR_PASTILLES
    trait = {"border-bottom-width": 1, "border-bottom-color": {"r": 1, "g": 1, "b": 1, "a": 0.06}}
    r_, g_, b_ = m.GENRES[m.GENRE[cles[0]] if titre != "Possession" else 1][1]
    tt_ = m.texte_fixe(t, srcs["nombre"], parent, titre.upper(), ["body-sm-strong"])
    props = [(m.P["margin-bottom"][0], "", [(3, m.px(3))]), (65536, "", [(4, {"r": r_, "g": g_, "b": b_, "a": 1.0})])]
    if decale:
        props.append((m.P["margin-top"][0], "", [(3, m.px(10))]))
    t.elem(tt_)["m_RuleIndex"] = t.styles.add_rule(props)
    corps = plain(t, parent, None, [])
    regle(t, corps, {"flex-direction": "row", "height": n * H, "flex-shrink": 0})
    libs = plain(t, corps, None, [])
    regle(t, libs, {"flex-direction": "column", "flex-grow": 1, "flex-shrink": 1, "min-width": 0})
    pts = plain(t, corps, None, [])
    regle(t, pts, {"flex-direction": "column", "width": L, "height": n * H, "flex-shrink": 0, "margin-left": 6,
                   "margin-right": 6})
    vals = plain(t, corps, None, [])
    regle(t, vals, {"flex-direction": "column", "width": LARGEUR_VALEUR_S90, "flex-shrink": 0})

    def rangee(dans, couleur, a):
        rg = plain(t, dans, None, [])
        regle(t, rg, {"flex-direction": "row", "width": L, "height": m.PASTILLE, "flex-shrink": 0})
        for _ in range(m.NB_PASTILLES):
            d = plain(t, rg, None, [])
            regle(t, d, {"width": m.PASTILLE, "height": m.PASTILLE, "margin-right": m.ECART_PASTILLE,
                         "flex-shrink": 0, "background-color": dict(zip("rgba", (*couleur, a))), **m.rond()})

    erreurs = 0
    for cle in cles:
        couleur = m.GENRES[m.GENRE.get(cle, 4)][1]
        lig = plain(t, libs, None, [])
        regle(t, lig, {"flex-direction": "row", "align-items": "center", "height": H, "flex-shrink": 0, **trait})
        lib = m.texte_fixe(t, srcs["nombre"], lig, m.STATS[cle][1].replace("/90", ""),
                           ["body-xs-regular", "global-text-primary", "content-ellipsis"])
        regle(t, lib, {"flex-grow": 1, "flex-shrink": 1, "min-width": 0})
        fond = plain(t, pts, None, [])
        regle(t, fond, {"flex-direction": "row", "align-items": "center", "height": H, "flex-shrink": 0, **trait})
        rangee(fond, couleur, 0.16)
        vr = plain(t, vals, None, [])
        regle(t, vr, {"flex-direction": "row", "align-items": "center", "justify-content": "flex-end", "height": H,
                      "flex-shrink": 0, **trait})
        v, ok = m.valeur_stat(t, srcs, vr, cle)
        t.elem(v)["m_Classes"] = ["body-sm-strong", "global-text-primary"]
        erreurs += 0 if ok else 1
    # pastilles allumées : une colonne par poste de POSTES (aiguillage sur le poste de base), par-dessus les éteintes
    aig = m.copie(t, srcs["aiguillage"], pts)
    sd = t.sd(aig)
    sd["Binding"] = copy.deepcopy(sd["Binding"])
    sd["Binding"]["m_kind"] = 1
    sd["Binding"]["m_direct"]["Path"]["m_path"] = poste
    if "AlwaysInstantiate" in sd:
        sd["AlwaysInstantiate"] = 0
    regle(t, aig, {"position": "absolute", "left": 0, "top": 0, "width": L, "height": n * H})
    for _, stats_poste in m.POSTES:
        maxima = dict(stats_poste)
        cp = plain(t, aig, None, [])
        regle(t, cp, {"flex-direction": "column", "width": L, "height": n * H})
        for cle in cles:
            rg = plain(t, cp, None, [])
            regle(t, rg, {"flex-direction": "row", "align-items": "center", "height": H, "flex-shrink": 0})
            clip = m.copie(t, srcs["echelle"], rg)
            sdc = t.sd(clip)
            args = m.args_de(sdc, "BindFunction")
            for a in args:
                if a[0].startswith(b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]"):
                    a[1] = m._chemin(m.SUJET + m.STATS[cle][0] + m.FIN)
            singles = [a for a in args if a[0] == b"SI.VisualScripting.SingleVisualArg"]
            # taille = Min + (Max - Min) x valeur (mb_fiche.pastilles) ; maximum = celui du poste, sinon celui de la liste
            pente = L / maxima.get(cle, m.MAX_LISTE[cle])
            mini = float(L) if cle in m.MOINS_MIEUX else 0.0
            singles[0][1] = m.struct.pack("<f", mini)
            singles[1][1] = m.struct.pack("<f", mini - pente if cle in m.MOINS_MIEUX else pente)
            for a in args:
                if a[0] == b"SI.VisualScripting.BooleanVisualArg":
                    a[1] = b"\x00"
            m.poser_args(sdc, "BindFunction", args)
            regle(t, clip, {"width": 0, "height": 0, "min-width": 0, "min-height": 0, "flex-shrink": 0,
                            "overflow": "hidden", "flex-direction": "column", "justify-content": "center"})
            rangee(clip, m.GENRES[m.GENRE.get(cle, 4)][1], 1.0)
    return erreurs


def guid_present(guid):
    """le modèle de GUID Addressables guid est-il dans un des bundles de modèles (m_Container) ?"""
    for bundle in nb.BUNDLES:
        env = nb.env_of(bundle)
        ab = next((o for o in env.objects if o.type.name == "AssetBundle"), None)
        if ab is not None and any(g == guid for g, _ in ab.read_typetree()["m_Container"]):
            return True
    return False


def ajouter_usings(t, s, racine):
    """modèles inclus dans le sous-arbre racine de s : déclarés dans t (par leur identifiant)"""
    used = {s.elem(x).get("m_TemplateAlias") for x in s.walk(racine)} - {None, ""}
    for u in s.tt.get("m_Usings") or []:
        if u.get("alias") in used and not any(v.get("alias") == u["alias"] for v in t.tt["m_Usings"]):
            t.tt["m_Usings"].append(dict(u))


def colonne_gauche(t, col, vis, src):
    """v17 (le joueur, 2026-11-11) : dans la vue polygone, rangée colonne gauche | trait | polygone à droite.
    Colonne gauche : en haut Dispo. transfert | Dispo. prêt côte à côte (cadres de PlayerTransferStatusTile_2x2, comme
    l'en-tête de la fiche), au milieu la liste des caractéristiques (PlayerTraitsFrameList de la fiche), en bas les
    2 pieds (joueurs de champ). Sources vérifiées AVANT de toucher à l'arbre ; renvoie les messages ou une erreur (str)"""
    chart = next((r for r in t.walk(col) if typ(t, r) == "FM.UI.FMSpiderChart"), None)
    trait_src = next((r for r in t.walk() if t.elem(r).get("m_TemplateAlias") == "layout-divider-solid-vertical"
                      and t.name(r) == "layout-divider-solid-vertical-1"), None)
    o = ouvrir(STATUT, depart_original=True) or ouvrir(STATUT, depart_original=False)
    s = o and o[3]
    cadres = [s and next((r for r in s.walk() if s.name(r) == n), None) for n in STATUT_CADRES]
    # v19 : modèle des caractéristiques recopié EN LIGNE (pas inclus) : sa liste est « flex-no-shrink » (ne se coupe
    # jamais : 4 longues caractéristiques débordaient, titre mordu) → rendue rétrécissable, FM la coupe en « +N »
    ol = ouvrir(TRAITS, depart_original=False)
    tl = ol and ol[3]
    traits = tl and next((r for r in tl.walk() if typ(tl, r).endswith("BindingExpect")), None)
    if not guid_present(LIGNE_SANS_INFOBULLE[0]):
        traits = None
    if None in (chart, trait_src, traits) or None in cadres:
        return "infobulle : polygone, trait, Dispo. transfert / prêt ou caractéristiques introuvables (le jeu a " \
               "changé ?), vue polygone ignorée"

    def boite(parent, classes, css):
        b = plain(t, parent, None, classes)
        t.elem(b)["m_RuleIndex"] = -1
        t.styles.style(t, b, css)
        return b

    def trait(parent):
        k = t.clone(trait_src, parent)
        t.sd(k)["name"] = ""
        return k

    rangee = boite(col, ["row-direction-normal"], {"flex-grow": 1, "flex-shrink": 1, "align-self": "stretch",
                                                   "min-height": 0})
    gauche = boite(rangee, ["column-direction-normal"], {"flex-grow": 1, "flex-shrink": 1, "flex-basis": 0,
                                                         "min-width": 0, "overflow": "hidden"})
    trait(rangee)
    poly = boite(rangee, ["column-direction-normal", "align-items-center", "justify-content-center"],
                 {"width": {"unit": 2, "value": float(LARGEUR_POLYGONE)}, "flex-shrink": 0, "align-self": "stretch",
                  "margin-right": POLYGONE_DROITE, "padding-left": POLYGONE_DECALAGE})
    move(t, chart, poly)

    # haut : Dispo. transfert | Dispo. prêt, valeur sur une ligne (« … » + texte complet au survol)
    haut = boite(gauche, ["row-direction-normal"], {"flex-shrink": 0, "align-self": "stretch", "margin-bottom": 8})
    cent = {"unit": 2, "value": 100.0}
    for i, titre in enumerate(cadres):
        if i:
            trait(haut)
        hc = boite(haut, ["column-direction-normal", "align-items-start"],
                   {"flex-grow": 1, "flex-shrink": 1, "flex-basis": 0, "min-width": 0, "overflow": "hidden"})
        c = t.clone(s.parent[titre], hc, src=s)
        t.styles.copy_from(s.styles, t, c)
        t.sd(c)["name"] = ""
        ajouter_usings(t, s, s.parent[titre])
        for r in t.walk(c):
            if t.name(r).endswith("-value-text") or t.name(r).endswith("-style-setter"):
                t.styles.style(t, r, {"max-width": cent, "min-width": 0, "flex-shrink": 1, "overflow": "hidden"})
                if typ(t, r).endswith("SIText"):
                    t.styles.style(t, r, {"white-space": "nowrap", "text-overflow": "ellipsis"})
                    for k in ("DisplayTooltipWhenElided", "displayTooltipWhenElided"):
                        t.sd(r)[k], t.sd(r)[k + "_UxmlAttributeFlags"] = 1, 1

    # milieu : caractéristiques (gardiens : retirées, comme dans Infos, si INFOBULLE_GARDIEN_SANS_CARACTERISTIQUES)
    milieu = boite(gauche, ["column-direction-normal"], {"flex-grow": 1, "flex-shrink": 1, "flex-basis": 0,
                                                         "min-height": 0, "overflow": "hidden"})
    # v22 (le joueur) : gardiens aussi (colonne gauche = Dispo. + caractéristiques, sans pieds), même si Infos les
    # retire (INFOBULLE_GARDIEN_SANS_CARACTERISTIQUES ne vaut que pour Infos)
    k = t.clone(traits, milieu, src=tl)
    t.styles.copy_from(tl.styles, t, k)
    ajouter_usings(t, tl, traits)
    # v18 (le joueur : jamais par-dessus les pieds) : cadre limité à la place du milieu, le milieu coupe le reste
    # (overflow hidden) ; pieds en flex-shrink 0, dessinés après. v19 : toute la chaîne jusqu'à la liste rétrécit
    # (titre gardé entier, liste = la place restante : coupée par FM en « +N » s'il y a trop de caractéristiques)
    for r in set([k] + list(t.walk(k))):
        n = t.name(r)
        if r == k or n in ("PlayerTraitsFrame", "PlayerTraitsSwitch", "PlayerTraitsList"):
            t.elem(r)["m_Classes"] = [c for c in t.elem(r).get("m_Classes") or [] if c != "flex-no-shrink-class"]
            css = {"flex-grow": 1, "flex-shrink": 1, "min-height": 0}
            if n == "PlayerTraitsSwitch":
                css["flex-basis"] = 0
            t.styles.style(t, r, css)
        if n == "PlayerTraitsList":
            # v20 (le joueur) : liste qui défile (barre seulement si ça dépasse) au lieu d'être coupée (Truncate ne
            # mettait pas de « +N », dernière ligne mordue). Lignes ignorées par la souris (SetIgnorePickingMode,
            # comme les clubs intéressés de FM) : l'infobulle de chaque caractéristique fermait la nôtre
            # v21 : SetIgnorePickingMode 1 n'a pas suffi (en jeu) → ligne de FM sans infobulle, souris normale
            # (la molette doit atteindre la liste)
            for champ, v in (("Truncate", 0), ("VerticalScrollerVisibility", 0), ("SetIgnorePickingMode", 0)):
                t.sd(r)[champ], t.sd(r)[champ + "_UxmlAttributeFlags"] = v, 1
            t.sd(r)["RowTemplate"]["m_AssetGUID"] = LIGNE_SANS_INFOBULLE[0]
            t.sd(r)["RowParamName"] = LIGNE_SANS_INFOBULLE[1]
            t.sd(r)["RowTemplate_UxmlAttributeFlags"] = t.sd(r)["RowParamName_UxmlAttributeFlags"] = 1

    # bas : les 2 pieds (joueurs de champ ; gardien : meilleur pied déjà dans Infos). v18 (le joueur) : centrés dans
    # la colonne (align-items-center du bloc sous Physique gardé), un peu surélevés
    a_copier = named(t, NOM_DEUX_PIEDS) + named(t, NOM_PIED_PHYSIQUE)
    if a_copier:
        pieds = boite(gauche, ["column-direction-normal", "align-items-center"],
                      {"flex-shrink": 0, "margin-top": 6, "margin-bottom": PIEDS_BAS})
        for r in a_copier:
            k = t.clone(r, pieds)
            t.sd(k)["name"] = ""
        t.to_visible(pieds, vis, "player.IsGoalkeeper", invert=True, name=NOM_PIEDS_POLYGONE)
    return ["vue polygone : Dispo. transfert | prêt, caractéristiques et pieds à gauche, polygone à droite"]


def tooltip_sans_polygon(t):
    """bouton du polygone retiré (en jeu 2026-11-12 : icône invisible, et une fois cliqué l'infobulle ne s'ouvrait
    plus) : attributs sortis de l'aiguillage, case et variable retirées"""
    fait = False
    for sw in named(t, NOM_POLYGONE_INFOBULLE):
        attrs = next(r for r in t.walk(sw) if t.binding(r) == "player.IsGoalkeeper"
                     and typ(t, r) == "SI.Bindable.BindableSwitchElement")
        move(t, attrs, t.parent[sw], t.children(t.parent[sw]).index(sw))
        t.remove(sw)
        fait = True
    for c in [r for r in t.walk() if typ(t, r) == "SI.Bindable.SICheckBox"
              and (t.sd(r).get("SelectionBinding") or {}).get("m_path") in ("polygonselected", REGLAGE_POLYGONE) + REGLAGES_POLYGONE_ANCIENS]:
        t.remove(c)
        fait = True
    for r in t.walk():
        for p in t.elem(r).get("m_Properties") or []:
            for v in (VARIABLE_POLYGONE_V1, VARIABLE_POLYGONE):
                if p["name"] == "value-vars" and v in p["value"]:
                    p["value"] = p["value"].replace(v, "")
                    fait = True
    # v23 : 3 choix (bouton) retirés, « Content » redevenu un VisualElement
    for r in named(t, NOM_CHOIX):
        t.remove(r)
        fait = True
    for r in [r for r in t.walk() if CLASSE_VARS_CHOIX in (t.elem(r).get("m_Classes") or [])]:
        transplanter(t, r, plain(t, t.parent[r], None, []), t.name(r))
        t.elem(r)["m_Classes"] = [c for c in t.elem(r)["m_Classes"] if c != CLASSE_VARS_CHOIX]
        fait = True
    var = next((r for r in t.walk() if typ(t, r) == "SI.Bindable.BindingVariablesComponent"), None)
    comp = t.parent.get(var) if var is not None else None
    remap = next((k for k in t.children(comp) if typ(t, k) == "SI.Bindable.BindingRemapperComponent"), None) \
        if comp is not None else None
    if remap is not None and t.children(comp).index(var) != t.children(comp).index(remap) + 1:   # ordre de FM (v3)
        kids = [k for k in t.children(comp) if k != var]
        move(t, var, comp, kids.index(remap) + 1)   # move retire d'abord var : index compté sans lui
        fait = True
    return ["bouton du polygone retiré de l'infobulle"] if fait else []


def ligne_puce(t):
    """ligne de caractéristique de la vue polygone : logo (image à sa taille native, énorme) remplacé par la puce de
    la fiche (#IconFrame de PlayerTraitsRow12px), centrée sur le texte"""
    racine = next((r for r in t.walk() if typ(t, r).endswith("BindingExpect")), None)
    if racine is None or VERSION_LIGNE in (t.elem(racine).get("m_Classes") or []):
        return []
    icone = next((r for r in t.walk() if t.name(r) == "TraitIcon"), None)
    o = ouvrir(PUCE_SOURCE, depart_original=True) or ouvrir(PUCE_SOURCE, depart_original=False)
    s = o and o[3]
    cadre = s and next((r for r in s.walk() if s.name(r) == "IconFrame"), None)
    if icone is None or cadre is None:
        return [f"{LIGNE} : logo ou puce introuvable (le jeu a changé ?), inchangé"]
    i = t.children(racine).index(icone)
    t.remove(icone)
    k = t.clone(cadre, racine, i, src=s)
    t.styles.copy_from(s.styles, t, k)
    cl = t.elem(racine).setdefault("m_Classes", [])
    cl += [c for c in ("align-items-center", VERSION_LIGNE) if c not in cl]
    return ["caractéristiques : puce au lieu du logo"]


# ---------- commandes ----------
def cmd_appliquer():
    title = sm_fiche.find_title_binding() if STYLE_MEDIATIQUE else None
    trois = stats90_actif()   # v23 : 3 choix (sinon case du polygone v22)

    def travail(model, t):
        if model == LIGNE:
            return ligne_puce(t)
        msgs = []
        if STYLE_MEDIATIQUE:
            msgs += sm_fiche.add_media(t, title)
        if sm_fiche.REPUTATION_EN_BAS:
            msgs += sm_fiche.reputation_last(t)
        return msgs + tooltip_foot(t) + (tooltip_polygon(t, trois) if INFOBULLE_BOUTON_POLYGONE
                                         else tooltip_sans_polygon(t))
    sm_fiche.appliquer_modeles([INFOBULLE] + ([LIGNE] if INFOBULLE_BOUTON_POLYGONE else []), travail, MARKER)


def cmd_etat():
    _, _, tt = nb.find_vta(INFOBULLE)
    if tt is None:
        print(f"{INFOBULLE} : introuvable")
    else:
        t = Tree(tt)
        bits = ["style médiatique : " + ("oui" if has_media(t) else "non"),
                "sous Physique : " + ("pied gauche + pied droit" if named(t, NOM_DEUX_PIEDS)
                                      else "meilleur pied" if named(t, NOM_PIED_PHYSIQUE) else "rien"),
                "gardiens sans caractéristiques : " + ("oui" if named(t, NOM_CHAMP_SEUL) else "non"),
                "bouton : " + ("3 choix Attr. / Poly. / /90" if named(t, NOM_CHOIX) else "polygone")]
        print(f"{INFOBULLE} : " + ", ".join(bits))
    print("réapplication automatique après mise à jour (menu, choix 1) :", "oui" if os.path.exists(MARKER) else "non")


def main(argv):
    argv = [a for a in argv if a != "--dry-run"]
    op = argv[0] if argv else ""
    if op == "appliquer":
        cmd_appliquer()
    elif op == "retirer":
        lancer.retirer_par_restauration(MARKER)
    elif op == "etat":
        cmd_etat()
    elif op == "si-actif":
        if os.path.exists(MARKER):
            cmd_appliquer()
        else:
            print("pieds de l'infobulle : non activé, rien à faire")
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
