"""ESSAI (hors mode Moneyball) : fiche joueur, 3e choix « Stats /90 » à côté d'Attributs / Polygone.

Fiche (PlayerAttributesLargeBlock), Large / Medium / Small. FM a un aiguillage attributs / polygone (BindableSwitchElement
sur polygonselected, choix gardé chez chacun) et son bouton dans l'en-tête d'Infos (caché par le skin).
v1 (2026-12-12, demande du joueur : trois choix distincts, le moins de place possible) :
  - sélecteur compact Attributs | Polygone | Stats /90 (ButtonGroup de FM) à la place du bouton de FM, à droite du
    titre « Infos » (en-tête d'Infos, vide à droite) : rien de pris aux attributs ; l'en-tête passe à la ligne si la
    colonne est étroite (Large : Infos 170 px), au lieu de déborder. Bouton de FM (polygonselected) caché, pas retiré
    (polygon_visible et la vue Guru copient sa liaison).
  - variable de SESSION uipickerficheaffichage (0 Attributs, 1 Polygone, 2 Stats /90 ; gardée d'une fiche à l'autre),
    portée par un BindingSetter de FM posé autour de l'ExpandableContentElement (seul parent commun de l'en-tête
    d'Infos et de l'aiguillage) ; l'aiguillage de FM lit cette variable au lieu de polygonselected (+ 3e enfant).
  - Stats /90 = la liste en 3 colonnes du mode Moneyball (briques de mb_fiche : STATS, COLONNES_LISTE, valeurs),
    sans pizza ni sélecteur de postes ; pastilles à l'échelle du poste de base du joueur (person.BestSinglePositionMask,
    chaîne DEPARTS de mb_fiche, sans jamais lire la variable du poste) : un aiguillage par stat dont le maximum change
    d'un poste à l'autre.
v3 (2026-12-12, le joueur : « des logos parlants », puis « enlève le polygone des choix ») : 3 choix Attributs | Pizza |
  Stats /90, boutons à icône de FM (FMImages) au lieu du texte. Pizza = celle du mode Moneyball (mb_fiche.pizza_modes :
  sélecteur de postes, un affichage par taille). Enfants de l'aiguillage : 0 attributs, 1 pizza, 2 stats, 3 polygone de
  FM (gardé, sans bouton).
Textes en français seulement (essai). Mode FM Guru : pas concerné ; mode Moneyball : fonction coupée.
Usage : fiche_stats90.py appliquer [--dry-run] | retirer [--dry-run] | etat | si-actif
"""
import copy
import os
import struct
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "commun"))
import chemins  # noqa: E402,F401  (dossiers des catégories : les scripts s'importent entre eux)
import mb_fiche as mb  # noqa: E402  (briques de la liste Stats /90, jamais modifiées ici)
import langue  # noqa: E402
import notes_au_lieu_des_libelles as nb  # noqa: E402
import sauvegarde_originaux as backup  # noqa: E402
from arbre import Styles, polygon_visible, polygon_button  # noqa: E402
from elements import typ, src_tree, plain, move  # noqa: E402
from notes_installations import decode_args, encode_args  # noqa: E402

MODELE = mb.MODELE                       # PlayerAttributesLargeBlock
VERSION = 8   # v8 : curseur de FM sur les boutons ; v7 : Infos par-dessus le polygone de droite en Large ; v6 : bouton de FM caché aussi sur la fiche de l'app (Rust) ; v2 : libellés coupés = texte entier au survol ; v3 : + Pizza, boutons à icône ; v4 : pizza (feuille
# attachée), panneau de la pizza qui prend la souris ; v5 : gabarit = taille des attributs, boutons de nouveau à droite
CLASSE = f"uipicker-fiche-stats90-v{VERSION}{langue.SUFFIXE}"   # autre langue : refait (textes traduits)
NOM = "UIPickerStats90"                  # BindingSetter autour de l'ExpandableContentElement (variables)
NOM_VUE = "UIPickerStats90Vue"           # dernier enfant de l'aiguillage (Stats /90)
NOM_PIZZA = "UIPickerStats90Pizza"       # v3 : 2e enfant de l'aiguillage (Pizza)
REPERE = "--uipicker-stats90"            # v3 : propriété perso de nos règles à sélecteur (bandes de la pizza)
NOM_CHOIX = "UIPickerStats90Choix"       # sélecteur, dans l'en-tête d'Infos
NOM_CACHE_FM = "UIPickerStats90BoutonFM"  # conteneur jamais affiché autour du bouton de FM
CLASSE_AIG = "uipicker-stats90-aiguillage"   # aiguillage de FM relié à notre variable (rendu au retrait)
PREF_ENTETE = "uipicker-stats90-entete-r"    # + règle d'origine de l'en-tête d'Infos (rendue au retrait)
CHOIX_FM = "polygonselected"
PRE = "uipickers90"
VAR_VUE = "uipickerficheaffichage"
VAR_POSTE = PRE + "poste"
# v3 : (nom, icône de FM 16 px) dans l'ordre des enfants de l'aiguillage ; le polygone de FM (dernier enfant) n'a
# plus de bouton (le joueur : « enlève le polygone des choix »)
CHOIX = (("Attributs", "game-concepts-attributes_small"),
         ("Pizza", "data_display_radial-stepper_6_small_level-4"),
         ("Stats /90", "game-concepts-stats_small"))
ICONE = 16
SRC_AIGUILLAGE_SECOURS = "AttributesTableTemplate"   # #IsGoalkeeper (si la copie Large du skin n'est pas là)
CLASSE_MIN = "player-attributes-block-min-width"     # largeur mini du tableau de FM (gardée en Stats, hors Large)
MARKER = os.path.join(backup.BACKUP_DIR, "fiche_stats90.actif")
HAUT_BOUTON = 24   # v4 : 20 -> 24 (boutons à icône plus faciles à cliquer)

P = dict(mb.P, **{"flex-wrap": (131086, 7), "max-width": (131095, 3), "display": (131081, 1)})


def regle(st, t, r, css):
    props = []
    for k, v in css.items():
        pid, ty = P[k]
        if ty == 3 and not isinstance(v, dict):
            v = mb.px(v)
        props.append((pid, "", [(ty, v)]))
    t.elem(r)["m_RuleIndex"] = st.add_rule(props)


# ---------- sources ----------
BESOINS = ("echelle", "nombre", "pourcent", "groupe", "bouton", "regleur", "aiguillage", "jauge", "variables")


def sources():
    out, _ = mb.sources()
    if not out.get("aiguillage") or out["aiguillage"][1] is None:
        s = src_tree(SRC_AIGUILLAGE_SECOURS)
        out["aiguillage"] = s and (s, mb.trouver(s, lambda r: typ(s, r).endswith("BindableSwitchElement")
                                                 and s.name(r) == "IsGoalkeeper"))
    return out, [k for k in BESOINS if not out.get(k) or out[k][1] is None]


def aiguillage_fm(t):
    return next((r for r in t.walk() if typ(t, r).endswith("BindableSwitchElement")
                 and (t.binding(r) or "").lower() == CHOIX_FM), None)


def notre_aiguillage(t):
    return next((r for r in t.walk() if CLASSE_AIG in (t.elem(r).get("m_Classes") or [])), None)


def entete_infos(t):
    return next((r for r in t.walk() if t.name(r) == "InfoBlockHeaderFrame"), None)


def bouton_fm(t, entete):
    """enfant de l'en-tête d'Infos qui contient le bouton de FM (SICheckBox sur polygonselected)"""
    for k in t.children(entete):
        if any(typ(t, r).endswith("SICheckBox") and ((t.sd(r).get("SelectionBinding") or {}).get("m_path") or "")
               .lower() == CHOIX_FM for r in t.walk(k)):
            return k
        # v6 (le joueur, Large : « le bas du bouton Stats incliquable ») : fiche posée par l'app (Rust), le bouton de FM
        # est dans un SIVisible du skin (uipicker-si-polygone / uipicker-cache-bouton-large) invisible mais cliquable,
        # par-dessus le bas de nos boutons
        if any(c in (t.elem(k).get("m_Classes") or []) for c in ("uipicker-si-polygone", "uipicker-cache-bouton-large")):
            return k
    return None


# ---------- variables : choix (session) + poste de base ----------
def enveloppe(t, st, src, exp):
    """BindingSetter de FM autour de l'ExpandableContentElement : variable du choix (session) et du poste de base,
    réglée en chaîne depuis person.BestSinglePositionMask (comme mb_fiche : la variable du poste n'est jamais LUE)"""
    p = t.parent[exp]
    env = mb.copie(t, src["regleur"], p, t.children(p).index(exp))
    sv = t.sd(env)
    sv["name"] = NOM
    sv["ValueVariables"] = [
        {"m_name": VAR_VUE, "m_scopeValue": {"m_serializedData": f"Int|0|(Session,Implicit,{{{VAR_VUE}}},{{{VAR_VUE}}})"}},
        {"m_name": VAR_POSTE, "m_scopeValue": {"m_serializedData": "Int|0|"}},
        {"m_name": PRE + "zero", "m_scopeValue": {"m_serializedData": "Int|0|"}}]
    for i in range(len(mb.DEPARTS) - 1):
        sv["ValueVariables"].append({"m_name": f"{PRE}d{i}", "m_scopeValue": {"m_serializedData": "Int|0|"}})
    for masque, bouton in mb.DEPARTS:
        sv["ValueVariables"] += [{"m_name": f"{PRE}m{masque}", "m_scopeValue": {"m_serializedData": f"Int|{masque}|"}},
                                 {"m_name": f"{PRE}b{bouton}", "m_scopeValue": {"m_serializedData": f"Int|{bouton}|"}}]
    sv["ValueVariables_UxmlAttributeFlags"] = 1
    modele_fn = next(f for f in sv["BindFunction"] if f["m_target"]["m_guid"] == mb.FN_REGLER_SI)
    fns = []
    for i, (masque, bouton) in enumerate(mb.DEPARTS):
        sinon = PRE + "zero" if i == 0 else f"{PRE}d{i - 1}"
        dest = VAR_POSTE if i == len(mb.DEPARTS) - 1 else f"{PRE}d{i}"
        fn = copy.deepcopy(modele_fn)
        args = decode_args(fn["m_inputs"]["m_variable"]["m_argumentBytes"])
        chemins_ = iter([f"{PRE}b{bouton}", sinon, dest, mb.SUJET + "BestSinglePositionMask", f"{PRE}m{masque}"])
        for a in args:
            if a[0].startswith(b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]"):
                a[1] = mb._chemin(next(chemins_))
            elif a[0].endswith(b"ComparisonOperator]"):
                a[1] = struct.pack("<i", 2)
            elif a[0] == b"SI.VisualScripting.BooleanVisualArg":
                a[1] = b"\x00"
        fn["m_inputs"]["m_variable"]["m_argumentBytes"] = encode_args(args)
        fns.append(fn)
    sv["BindFunction"] = fns
    sv["BindFunction_UxmlAttributeFlags"] = 1
    t.elem(env)["m_Classes"] = ["flex-grow-class", "align-self-stretch", CLASSE]
    regle(st, t, env, {"flex-grow": 1, "flex-direction": "column", "min-width": 0, "min-height": 0})
    move(t, exp, env)
    return env


# ---------- gabarit (v5) ----------
def gabarit(t, st, sw, vue):
    """v5 (le joueur : « force la même taille que les attributs, sur la pizza ET les stats ») : copie invisible de la
    vue attributs de FM (1er enfant de l'aiguillage, styles gardés : même modèle) dans la vue : même largeur et même
    hauteur que les attributs, rien ne bouge au changement de choix (en Large, la colonne rétrécissait : les boutons
    partaient sous la souris)"""
    g = t.clone(t.children(sw)[0], vue, 0)
    ri = t.elem(g).get("m_RuleIndex", -1)
    props = [p for p in (st.values(ri) if ri >= 0 else []) if p[0] not in (mb.VISIBILITE, mb.OPACITE)]
    t.elem(g)["m_RuleIndex"] = st.add_rule(props + [(mb.VISIBILITE, "", [(7, "hidden")]),
                                                    (mb.OPACITE, "", [(2, 0.0)])])
    for r in t.walk(g):
        if t.sd(r) is not None:
            t.sd(r)["pickingMode"] = 1
            t.sd(r)["pickingMode_UxmlAttributeFlags"] = 1
    return g


def empreinte(t, racine):
    """forme d'un sous-arbre : (type, nom, classes) de chaque élément, dans l'ordre"""
    return [(typ(t, r), t.name(r), tuple(t.elem(r).get("m_Classes") or [])) for r in t.walk(racine)]


def gabarits_a_jour(t, st):
    """2026-12-13 : gabarit de Pizza / Stats différent de la vue attributs actuelle (fiche_joueur_plus refaite après
    nous) -> recopié ; nombre de vues refaites"""
    sw = notre_aiguillage(t)
    if sw is None:
        return 0
    kids = t.children(sw)
    attributs = kids[0]
    voulu = empreinte(t, attributs)
    n = 0
    for vue in [k for k in kids if t.name(k) in (NOM_VUE, NOM_PIZZA)]:
        ancien = t.children(vue)[0] if t.children(vue) else None
        if ancien is not None and empreinte(t, ancien) == voulu:
            continue
        if ancien is not None:
            t.remove(ancien)
        gabarit(t, st, sw, vue)
        n += 1
    return n


# ---------- liste Stats /90 (pastilles à l'échelle du poste de base) ----------
def maxima(cle):
    """maximum de la stat pour chaque bouton de mb.POSTES (0 = Tous) ; hors de la liste du poste : celui de la liste"""
    return [dict(stats).get(cle, mb.MAX_LISTE[cle]) for _, stats in mb.POSTES]


def rangee(t, st, dans, couleur, a):
    r_, g_, b_ = couleur
    rg = plain(t, dans, None, [])
    regle(st, t, rg, {"flex-direction": "row", "width": mb.LARGEUR_PASTILLES, "height": mb.PASTILLE, "flex-shrink": 0})
    for _ in range(mb.NB_PASTILLES):
        d = plain(t, rg, None, [])
        regle(st, t, d, {"width": mb.PASTILLE, "height": mb.PASTILLE, "margin-right": mb.ECART_PASTILLE,
                         "flex-shrink": 0, "background-color": {"r": r_, "g": g_, "b": b_, "a": a}, **mb.rond()})
    return rg


def pastilles_allumees(t, st, src, parent, cle, maximum, couleur):
    """carré découpé dont le côté suit la valeur (même fonction de FM que mb_fiche.pastilles), pour un maximum"""
    clip = mb.copie(t, src["echelle"], parent)
    sd = t.sd(clip)
    args = mb.args_de(sd, "BindFunction")
    for a in args:
        if a[0].startswith(b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]"):
            a[1] = mb._chemin(mb.SUJET + mb.STATS[cle][0] + mb.FIN)
    singles = [a for a in args if a[0] == b"SI.VisualScripting.SingleVisualArg"]
    pente = mb.LARGEUR_PASTILLES / maximum
    mini = float(mb.LARGEUR_PASTILLES) if cle in mb.MOINS_MIEUX else 0.0
    singles[0][1] = struct.pack("<f", mini)
    singles[1][1] = struct.pack("<f", mini - pente if cle in mb.MOINS_MIEUX else pente)
    for a in args:
        if a[0] == b"SI.VisualScripting.BooleanVisualArg":
            a[1] = b"\x00"
    mb.poser_args(sd, "BindFunction", args)
    regle(st, t, clip, {"width": 0, "height": 0, "min-width": 0, "min-height": 0, "flex-shrink": 0,
                        "overflow": "hidden", "flex-direction": "column", "justify-content": "center"})
    rangee(t, st, clip, couleur, 1.0)


def pastilles_poste(t, st, src, parent, cle, couleur):
    """5 pastilles éteintes + allumées ; maximum qui change selon le poste -> aiguillage de FM sur VAR_POSTE"""
    pts = plain(t, parent, None, [])
    regle(st, t, pts, {"width": mb.LARGEUR_PASTILLES, "height": mb.PASTILLE + 4, "flex-direction": "row",
                       "align-items": "center", "flex-shrink": 0, "margin-left": 8, "margin-right": 8})
    fond = rangee(t, st, pts, couleur, 0.16)
    regle(st, t, fond, {"position": "absolute", "left": 0, "top": 2, "width": mb.LARGEUR_PASTILLES,
                        "height": mb.PASTILLE, "flex-direction": "row"})
    mx = maxima(cle)
    if len(set(mx)) == 1:
        pastilles_allumees(t, st, src, pts, cle, mx[0], couleur)
        return 0
    sw = mb.copie(t, src["aiguillage"], pts)
    sd = t.sd(sw)
    sd["Binding"] = copy.deepcopy(sd["Binding"])
    sd["Binding"]["m_kind"] = 1
    sd["Binding"]["m_direct"]["Path"]["m_path"] = VAR_POSTE
    if "AlwaysInstantiate" in sd:
        sd["AlwaysInstantiate"] = 0
    regle(st, t, sw, {"flex-direction": "row", "align-items": "center", "width": mb.LARGEUR_PASTILLES,
                      "height": mb.PASTILLE + 4, "flex-shrink": 0})
    for m in mx:
        pastilles_allumees(t, st, src, sw, cle, m, couleur)
    return 1


def groupe(t, st, src, colonne, titre_col, cles, decale):
    """comme mb_fiche.groupe_liste, pastilles à l'échelle du poste ; renvoie (valeurs sans chemin, aiguillages)"""
    erreurs = aig = 0
    r_, g_, b_ = mb.GENRES[mb.GENRE[cles[0]] if titre_col != "Possession" else 1][1]
    tt_ = mb.texte_fixe(t, src["nombre"], colonne, titre_col.upper(), ["body-sm-strong"])
    for cle in cles:
        couleur = mb.GENRES[mb.GENRE.get(cle, 4)][1]
        ligne = plain(t, colonne, None, [])
        regle(st, t, ligne, {"flex-direction": "row", "align-items": "center", "height": mb.HAUT_LIGNE_LISTE,
                             "flex-shrink": 0, "border-bottom-width": 1,
                             "border-bottom-color": {"r": 1, "g": 1, "b": 1, "a": 0.06}})
        lib = mb.texte_fixe(t, src["nombre"], ligne, mb.STATS[cle][1].replace("/90", ""),
                            ["body-sm", "global-text-primary", "content-ellipsis"])
        regle(st, t, lib, {"flex-grow": 1, "flex-shrink": 1, "min-width": 0})
        mb.survol_entier(t, lib)   # v2 : libellé coupé « … » -> texte entier au survol
        aig += pastilles_poste(t, st, src, ligne, cle, couleur)
        boite_v = plain(t, ligne, None, [])
        regle(st, t, boite_v, {"width": mb.LARGEUR_VALEUR_LISTE, "flex-shrink": 0, "align-items": "flex-end"})
        v, ok = mb.valeur_stat(t, src, boite_v, cle)
        t.elem(v)["m_Classes"] = ["body-sm-strong", "global-text-primary"]
        erreurs += 0 if ok else 1
    props = [(P["margin-bottom"][0], "", [(3, mb.px(6))]), (65536, "", [(4, {"r": r_, "g": g_, "b": b_, "a": 1.0})])]
    if decale:
        props.append((P["margin-top"][0], "", [(3, mb.px(16))]))
    t.elem(tt_)["m_RuleIndex"] = st.add_rule(props)
    return erreurs, aig


def vue_stats(t, st, src, sw):
    """3e enfant de l'aiguillage : liste en 3 colonnes, posée en absolu (ne change pas la hauteur du bloc)"""
    vue = plain(t, sw, 1, ["flex-grow-class"], NOM_VUE)   # v3 : avant le polygone de FM (qui n'a plus de bouton)
    regle(st, t, vue, {"flex-grow": 1, "flex-direction": "column", "min-width": 0, "min-height": 0})
    gabarit(t, st, sw, vue)   # v5 : taille des attributs (v1-v4 : largeur mini hors Large, rien en Large)
    panneau = plain(t, vue, None, [])
    regle(st, t, panneau, {"position": "absolute", "left": 0, "top": 0, "right": 0, "bottom": 0,
                           "flex-direction": "row", "justify-content": "space-around", "align-items": "flex-start",
                           "padding-top": 6, "padding-left": 4, "padding-right": 4, "overflow": "hidden"})
    erreurs = aig = 0
    for groupes in mb.COLONNES_LISTE:
        colonne = plain(t, panneau, None, [])
        regle(st, t, colonne, {"flex-direction": "column", "flex-grow": 1, "flex-shrink": 1, "min-width": 0,
                               "margin-left": 8, "margin-right": 8})
        for n_g, (titre_col, cles) in enumerate(groupes):
            e, a = groupe(t, st, src, colonne, titre_col, cles, n_g > 0)
            erreurs, aig = erreurs + e, aig + a
    for r in t.walk(vue):   # rien à cliquer dans la liste
        if t.sd(r):
            t.sd(r)["pickingMode"] = 1
            t.sd(r)["pickingMode_UxmlAttributeFlags"] = 1
    return erreurs, aig


# ---------- Pizza (v3) ----------
def regle_classe(st, classe, props):
    """règle « .classe { … } » repérée par REPERE (neutralisée au retrait / à la pose suivante)"""
    idx = st.add_rule(list(props) + [(-1, REPERE, [(2, float(VERSION))])])
    st.sh["m_Rules"][idx]["m_ComplexSelectors"] = [{"m_Specificity": 11, "ruleIndex": idx, "m_Selectors": [
        {"m_Parts": [{"m_Value": classe, "m_Type": 3}], "m_PreviousRelationship": 0}]}]


def neutraliser_regles(st):
    """nos règles à sélecteur d'avant : sans sélecteur = sans effet (pas de renumérotation de la feuille)"""
    fait = False
    for rg in st.sh["m_Rules"]:
        if any(p.get("m_CustomName") == REPERE for p in rg["m_Properties"]) and rg.get("m_ComplexSelectors"):
            rg["m_ComplexSelectors"] = []
            st.changed = fait = True
    return fait


def vue_pizza(t, st, src, sw):
    """2e enfant de l'aiguillage : la pizza du mode Moneyball (sélecteur de postes, un affichage par taille), posée
    en absolu comme la liste ; renvoie les valeurs sans chemin"""
    for i, c in enumerate(mb.COULEURS):   # bandes des secteurs (classes de mb_fiche, règles à nous)
        regle_classe(st, f"uipicker-mb-bande-{i}", [
            (-1, "--track-width", [(2, mb.DIAMETRE * (mb.BORNES[i] - (mb.BORNES[i - 1] if i else 0)) / 2)]),
            (-1, "--track-colour", [(4, {"r": 0, "g": 0, "b": 0, "a": 0})]),
            (-1, "--current-colour", [(4, dict(zip("rgba", (*c, 1.0))))]),
            (-1, "--line-width", [(2, 0.0)]), (-1, "--line-colour", [(4, {"r": 0, "g": 0, "b": 0, "a": 0})])])
    vue = plain(t, sw, 1, ["flex-grow-class"], NOM_PIZZA)
    # v4 (le joueur : « la pizza est chelou ») : feuille du modèle attachée, sinon les règles .uipicker-mb-bande-i ne
    # s'appliquent pas (jauges de FM par défaut = anneaux fins au lieu de secteurs pleins)
    mb.attacher_feuille(t, vue)
    regle(st, t, vue, {"flex-grow": 1, "flex-direction": "column", "min-width": 0, "min-height": 0})
    gabarit(t, st, sw, vue)   # v5 : taille des attributs
    panneau = plain(t, vue, None, [])
    regle(st, t, panneau, {"position": "absolute", "left": 0, "top": 0, "right": 0, "bottom": 0,
                           "flex-direction": "column", "overflow": "hidden"})
    erreurs = mb.pizza_modes(t, st, src, panneau, mb.MODES)
    mb.sans_souris(t, vue)   # seul le sélecteur de postes prend la souris
    # v4 (le joueur : « la hitbox est calamiteuse ») : comme mb_fiche v32, le panneau prend la souris sur toute sa
    # surface : rien de FM derrière ne reçoit plus un clic
    t.sd(panneau)["pickingMode"] = 0
    t.sd(panneau)["pickingMode_UxmlAttributeFlags"] = 1
    return erreurs


# ---------- sélecteur ----------
def selecteur(t, st, src, entete):
    """Attributs | Pizza | Polygone | Stats /90 (v3 : icônes), compact, à droite du titre « Infos » ; en-tête qui passe
    à la ligne"""
    regle_avant = t.elem(entete).get("m_RuleIndex", -1)
    # v5 (le joueur : « remets les boutons à droite d'Infos, ça rendait mieux ») : à droite comme en v3 (v4 : collés
    # au titre)
    props = [p for p in (st.values(regle_avant) if regle_avant >= 0 else []) if p[0] != P["flex-wrap"][0]]
    t.elem(entete)["m_RuleIndex"] = st.add_rule(props + [(P["flex-wrap"][0], "", [(7, "wrap")])])
    t.elem(entete)["m_Classes"] = (t.elem(entete).get("m_Classes") or []) + [f"{PREF_ENTETE}{regle_avant}"]
    zone = plain(t, entete, None, [], NOM_CHOIX)
    regle(st, t, zone, {"flex-direction": "row", "flex-shrink": 1, "min-width": 0, "max-width": mb.pc(100),
                        "margin-left": 6})
    grp = mb.copie(t, src["groupe"], zone)
    for k in ("SelectionBinding", "CurrentSelectedIdBinding"):
        t.sd(grp)[k] = {"m_path": VAR_VUE}
        t.sd(grp)[k + "_UxmlAttributeFlags"] = 1
    regle(st, t, grp, {"flex-direction": "row", "flex-wrap": "wrap", "flex-shrink": 1, "min-width": 0})
    for i, (_nom, icone) in enumerate(CHOIX):
        b = mb.copie(t, src["bouton"], grp, avec_enfants=True, garder_classes=True)
        t.sd(b)["Events"] = {"m_bytes": []}
        t.sd(b)["name"] = ""
        t.sd(b)["focusable"] = 0
        t.sd(b)["focusable_UxmlAttributeFlags"] = 0
        for c in list(t.children(b)):
            t.remove(c)
        # v3 : icône de FM (FMImages) au lieu du texte. v8 (le joueur : « au clic la souris se décale à gauche, sur nos
        # boutons seulement ») : curseur de FM comme sur ses boutons (texte « sitext-hover-cursor », qui prend la
        # souris : main au survol, flèche une fois actif)
        ic = plain(t, b, None, [icone, "sitext-hover-cursor"])
        regle(st, t, ic, {"width": ICONE, "height": ICONE, "flex-shrink": 0})
        regle(st, t, b, {"height": HAUT_BOUTON, "min-height": 0, "padding-left": 8, "padding-right": 8,
                         "padding-top": 0, "padding-bottom": 0, "margin-left": 0 if i == 0 else 2,
                         "justify-content": "center", "align-items": "center", "flex-shrink": 0})


LIGNE_POLYGONE = "UIPickerLignePolygone"    # fiche_joueur_plus (Large) : rangée Infos | polygone
PREF_LIGNE = "uipicker-stats90-ligne-r"     # + règle d'origine de la rangée (rendue au retrait)


def infos_devant(t, st):
    """v7 (le joueur, Large : « le bouton Stats trop dur à cliquer ») : dans la rangée Infos | polygone de
    fiche_joueur_plus, le polygone (overflow visible : étiquettes qui débordent) est construit APRÈS Infos et prend la
    souris par-dessus le bas de nos boutons. Infos passe en dernier enfant, rangée en row-reverse : même affichage
    (Infos à gauche), Infos par-dessus pour les clics"""
    row = next((r for r in t.walk() if t.name(r) == LIGNE_POLYGONE), None)
    if row is None:
        return False
    info = next((k for k in t.children(row) if t.name(k) == "InfoBlockFrame"), None)
    if info is None or t.children(row)[-1] == info:
        return False
    ri = t.elem(row).get("m_RuleIndex", -1)
    props = [p for p in (st.values(ri) if ri >= 0 else []) if p[0] != P["flex-direction"][0]]
    t.elem(row)["m_RuleIndex"] = st.add_rule(props + [(P["flex-direction"][0], "", [(7, "row-reverse")])])
    t.elem(row)["m_Classes"] = (t.elem(row).get("m_Classes") or []) + [f"{PREF_LIGNE}{ri}"]
    kids = t.children(row)
    i = kids.index(info)
    # ordre inverse des enfants (row-reverse les remet dans le même ordre à l'écran), Infos en dernier
    for k in reversed(kids):
        move(t, k, row)
    return i


def infos_remettre(t):
    for row in [r for r in t.walk() if t.name(r) == LIGNE_POLYGONE]:
        cl = t.elem(row).get("m_Classes") or []
        avant = [c for c in cl if c.startswith(PREF_LIGNE)]
        if not avant:
            continue
        t.elem(row)["m_RuleIndex"] = int(avant[0][len(PREF_LIGNE):])
        t.elem(row)["m_Classes"] = [c for c in cl if not c.startswith(PREF_LIGNE)]
        for k in reversed(list(t.children(row))):
            move(t, k, row)
        return True
    return False


def cacher_bouton_fm(t, st, entete):
    k = bouton_fm(t, entete)
    if k is None:
        return False
    cache = plain(t, entete, t.children(entete).index(k), [], NOM_CACHE_FM)
    regle(st, t, cache, {"display": 6})   # display none
    move(t, k, cache)
    return True


# ---------- pose / retrait ----------
def deballer(t, r):
    """retire le conteneur r en remettant ses enfants à sa place"""
    p = t.parent[r]
    i = t.children(p).index(r)
    for k in list(t.children(r)):
        move(t, k, p, i)
        i += 1
    t.remove(r)


def retirer_ecran(t):
    fait = False
    sw = notre_aiguillage(t)
    if sw is not None:
        for k in list(t.children(sw)):
            if t.name(k) in (NOM_VUE, NOM_PIZZA):
                t.remove(k)
        sd = t.sd(sw)
        sd["Binding"] = copy.deepcopy(sd["Binding"])
        sd["Binding"]["m_direct"]["Path"]["m_path"] = CHOIX_FM
        t.elem(sw)["m_Classes"] = [c for c in t.elem(sw)["m_Classes"] if c != CLASSE_AIG]
        fait = True
    for r in [r for r in t.walk() if t.name(r) in (NOM_VUE, NOM_PIZZA, NOM_CHOIX)]:
        t.remove(r)
        fait = True
    for r in [r for r in t.walk() if t.name(r) in (NOM_CACHE_FM, NOM)]:
        deballer(t, r)
        fait = True
    if infos_remettre(t):
        fait = True
    for r in t.walk():
        cl = t.elem(r).get("m_Classes") or []
        avant = [c for c in cl if c.startswith(PREF_ENTETE)]
        if avant:
            t.elem(r)["m_RuleIndex"] = int(avant[0][len(PREF_ENTETE):])
            t.elem(r)["m_Classes"] = [c for c in cl if not c.startswith(PREF_ENTETE)]
            fait = True
    return fait


def construire(t, st):
    defait = retirer_ecran(t)
    neutraliser_regles(st)
    sw = aiguillage_fm(t)
    exp = next((r for r in t.walk() if typ(t, r).endswith("ExpandableContentElement")), None)
    entete = entete_infos(t)
    if sw is None or exp is None or entete is None or len(t.children(sw)) != 2:
        return ["aiguillage attributs / polygone, bloc ou en-tête d'Infos introuvable (le jeu a changé ?)"]
    src, manque = sources()
    if manque:
        return ["modèles de FM introuvables : " + ", ".join(manque)]
    enveloppe(t, st, src, exp)
    sd = t.sd(sw)
    sd["Binding"] = copy.deepcopy(sd["Binding"])
    sd["Binding"]["m_direct"]["Path"]["m_path"] = VAR_VUE
    t.elem(sw)["m_Classes"] = (t.elem(sw).get("m_Classes") or []) + [CLASSE_AIG]
    erreurs, aig = vue_stats(t, st, src, sw)
    erreurs += vue_pizza(t, st, src, sw)
    cache = cacher_bouton_fm(t, st, entete)
    selecteur(t, st, src, entete)
    devant = infos_devant(t, st)
    msg = [f"choix Attributs / Pizza / Stats /90 (icônes) v{VERSION} dans l'en-tête d'Infos"
           + (" (version précédente retirée)" if defait else ""),
           f"pizza : {len(mb.POSTES)} postes, {sum(len(s) for _, s in mb.POSTES)} secteurs par taille d'affichage",
           f"liste Stats /90 : {sum(len(c) for g in mb.COLONNES_LISTE for _, c in g)} stats, "
           f"{aig} à l'échelle du poste de base",
           "bouton de FM (liste / polygone) caché" if cache else "bouton de FM absent (déjà retiré ?)",
           "Large : Infos par-dessus le polygone de droite (clics)" if devant is not False
           else "Large : rangée Infos | polygone absente (fiche_joueur_plus sans polygone en Large ?)"]
    if erreurs:
        msg.append(f"{erreurs} valeur(s) sans chemin remplacé (texte du modèle de FM changé ?)")
    return msg


def enregistrer(bundle, obj, tt, t, st):
    t.finish()
    st.save()
    obj.save_typetree(tt)
    nb._ecrits[(bundle, obj.path_id)] = tt   # relu tel quel par la suite du même passage
    nb._dirty.add(bundle)


def appliquer():
    o = mb.fc.ouvrir(MODELE)
    if o is None:
        return [f"{MODELE} introuvable"]
    bundle, obj, tt, t = o
    if any(CLASSE in (t.elem(r).get("m_Classes") or []) for r in t.walk() if t.name(r) == NOM):
        msgs = [f"{MODELE} : déjà appliqué"]
        # 2026-12-13 (le joueur : « bouton Stats en Large encore dur à cliquer ») : fiche_joueur_plus refaite après
        # nous (sa rangée Infos | polygone repart de zéro) = Infos de nouveau sous le polygone : remis devant
        st = Styles(bundle, tt)
        a_ecrire = False
        if infos_devant(t, st) is not False:
            a_ecrire = True
            msgs.append(f"{MODELE} : Large : Infos remis par-dessus le polygone de droite (clics)")
        # 2026-12-13 (le joueur : « en Large, le bloc attributs n'a pas la même taille que les 2 autres ») : gabarit
        # recopié d'une vue attributs d'avant (fiche_joueur_plus refaite depuis) : refait
        n = gabarits_a_jour(t, st)
        if n:
            a_ecrire = True
            msgs.append(f"{MODELE} : gabarit (taille des attributs) refait dans {n} vue(s)")
        if a_ecrire:
            enregistrer(bundle, obj, tt, t, st)
            nb.save_all()
    else:
        st = Styles(bundle, tt)
        m = construire(t, st)
        if any("introuvable" in x for x in m):
            return [f"{MODELE} : {x}" for x in m]
        enregistrer(bundle, obj, tt, t, st)
        nb.save_all()
        msgs = [f"{MODELE} : {x}" for x in m]
    if not nb.DRY_RUN:
        with open(MARKER, "w", encoding="utf-8") as f:
            f.write('{"actif": true}')
    return msgs


def retirer():
    msgs = []
    o = mb.fc.ouvrir(MODELE)
    if o is not None:
        bundle, obj, tt, t = o
        st = Styles(bundle, tt)
        if retirer_ecran(t) | neutraliser_regles(st):
            enregistrer(bundle, obj, tt, t, st)
            nb.save_all()
            msgs.append(f"{MODELE} : choix Stats /90 retiré (attributs / polygone de FM rendus)")
    if not nb.DRY_RUN and os.path.exists(MARKER):
        os.remove(MARKER)
    return msgs


def main(argv):
    if "--dry-run" in argv:
        nb.DRY_RUN = True
    argv = [a for a in argv if a != "--dry-run"]
    op = argv[0] if argv else ""
    if op == "appliquer":
        print("\n".join(appliquer()) or "rien à faire")
    elif op == "retirer":
        print("\n".join(retirer()) or "rien à retirer")
    elif op == "etat":
        print("fiche Stats /90 :", "activée" if os.path.exists(MARKER) else "coupée")
    elif op == "si-actif":
        if os.path.exists(MARKER):
            print("\n".join(appliquer()) or "rien à faire")
        else:
            print("fiche Stats /90 : non activée, rien à faire")
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
