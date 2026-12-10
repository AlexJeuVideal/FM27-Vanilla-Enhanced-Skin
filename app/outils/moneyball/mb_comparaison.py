"""ESSAI Moneyball : comparaison de deux joueurs (fiche > Comparaison) sans attributs, deux pizzas à la place.

Le joueur (2026-12-10) : « dans comparaison il y a les attributs, enlève-les (sinon ça spoile) ; dans Vue d'ensemble,
les 2 pizzas, une par joueur, avec leur sélecteur, bien réparties, comme les polygones avant » ; Moneyball uniquement.
v1 (2026-12-10) :
- OnThePitchComparisonAttributesTab (onglet Attributs) : tables d'attributs, clé (HighlightKeySwitch) et moyennes
  masquées ; Meilleur pied / Taille (#generic-container) gardés ;
- PlayerAttributesComparison (Vue d'ensemble, bloc Attributs) : case du polygone masquée ; dessous, une rangée avec la
  pizza de chaque joueur (essai_moneyball_fiche.pizza_postes : sélecteur en haut, départ sur son poste de base) sur
  selectedleftplayer. / selectedrightplayer.
Seul écrivain de ces deux modèles (retiré d'essai_moneyball_partout).
Menu Outils FM.bat (jeu fermé) : 124. Usage : essai_moneyball_comparaison.py appliquer [--dry-run] | retirer [--dry-run]
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mb_fiche as m  # noqa: E402  (briques de la pizza ; importe aussi chemins / commun)
import notes_au_lieu_des_libelles as nb  # noqa: E402
import feliciter_coches as fc  # noqa: E402
from arbre import Styles  # noqa: E402
from elements import typ, plain  # noqa: E402

VERSION = 9
NOM = "UIPickerMoneyballComparaison"
NOM_ENVELOPPE = "UIPickerMoneyballComparaisonVue"
CLASSE = f"uipicker-essai-moneyball-comparaison-v{VERSION}"
ONGLET = "OnThePitchComparisonAttributesTab"
ENSEMBLE = "PlayerAttributesComparison"
MODELES = [ONGLET, ENSEMBLE]
JOUEURS = ["selectedleftplayer.", "selectedrightplayer."]
# v2 : pizza réduite selon l'affichage (Large, Medium, Small) : débordait en Grand
# v5 (le joueur : Grand OK, « en Moyen ça remplit pas l'espace vide, en Petit adapte la taille ») : plus grandes
# v7 (le joueur, v6 vue : « en Moyen y a de la place dessous, agrandis ; Petit pareil ; bien dans sa zone et
# centré ») : Moyen 1.0 -> 1.18, Petit 1.3 -> 1.48 (limite = largeur de chaque moitié, mesurée sur ses captures)
MODES = [(0.66, False), (1.18, False), (1.48, False)]
CLASSE_GRANDIT = "uipicker-mb-grandit"   # v7 : #Frame prend la hauteur du cadre (pizzas centrées en hauteur)
CLASSE_FIXE = "uipicker-mb-fixe"   # v5 : pied / taille de FM (#Frame) ne rétrécissent plus (textes l'un sur l'autre en Grand)
GEO = dict(DIAMETRE=260, RX_LIBELLE=300, RY_LIBELLE=180, LARGEUR_LIB=150, HAUTEUR_LIB=38)
GEO["LARGEUR_GRAPHE"] = int(2 * (GEO["RX_LIBELLE"] + GEO["LARGEUR_LIB"] / 2)) + 8
GEO["HAUTEUR_GRAPHE"] = int(2 * (GEO["RY_LIBELLE"] + GEO["HAUTEUR_LIB"] / 2)) + 8


def masquer(t, r):
    m.attacher_feuille(t, r)
    cl = t.elem(r).get("m_Classes") or []
    if m.CLASSE_MASQUE not in cl:
        t.elem(r)["m_Classes"] = cl + [m.CLASSE_MASQUE]


def nettoyer(t):
    from elements import move
    fait = False
    for env in [r for r in t.walk() if t.name(r) == NOM_ENVELOPPE]:   # v9 : #Left / #Right remis dans #Frame
        p = t.parent[env]
        i = t.children(p).index(env)
        for k in list(t.children(env)):
            move(t, k, p, i)
            i += 1
        t.remove(env)
        fait = True
    for r in [r for r in t.walk() if t.name(r) in (NOM, m.NOM_BOUTON_VUE)]:
        t.remove(r)
        fait = True
    for r in t.walk():
        cl = t.elem(r).get("m_Classes") or []
        garde = [c for c in cl if c not in (m.CLASSE_MASQUE, CLASSE_FIXE, CLASSE_GRANDIT)
                 and not c.startswith("uipicker-mb-sans-polygone-v")]
        if garde != cl:
            t.elem(r)["m_Classes"] = garde
            fait = True
    return fait


def onglet(t, st):
    """enfants des deux SIVisible gardien / joueur de champ masqués, sauf le bas (pieds / taille) ; dans le bas
    (SIVisible #breakpoint-visible), tout sauf #generic-container"""
    n = 0
    for sv in [r for r in t.walk() if typ(t, r).endswith("SIVisible") and t.name(r).startswith("is-")]:
        for k in t.children(sv):
            if t.name(k) == "breakpoint-visible":
                for kk in t.children(k):
                    if t.name(kk) != "generic-container":
                        masquer(t, kk)
                        n += 1
            else:
                masquer(t, k)
                n += 1
    # repère de version (pour « déjà fait »)
    gauche = next((r for r in t.walk() if t.name(r) == "is-left-player-goalkeeper"), None)
    if gauche is None:
        return ["#is-left-player-goalkeeper introuvable"]
    plain(t, t.parent[gauche], None, [CLASSE], NOM)   # repère vide
    return [f"onglet Attributs : {n} blocs d'attributs masqués (pied / taille gardés)"]


def bouton_sur_le_cote(t, st, src, fr, rangee):
    """v9 (le joueur, Grand : « le bouton est en dehors, mets-le sur le côté sous Taille ») : en Grand, le bouton Pizza
    / Stats de chaque joueur va dans #Left / #Right (sous Taille). Hors des pizzas, il lit la vue dans une enveloppe
    (variables) autour de #Left, pizzas, #Right ; la vue n'est plus déclarée dans les pizzas (une seule variable)."""
    from elements import move
    gauche = next(k for k in t.children(fr) if t.name(k) == "Left")
    droite = next(k for k in t.children(fr) if t.name(k) == "Right")
    env = m.copie(t, src["regleur"], fr, t.children(fr).index(gauche))
    sd = t.sd(env)
    sd["name"] = NOM_ENVELOPPE
    sd["ValueVariables"] = [{"m_name": m.VAR_VUE, "m_scopeValue": {
        "m_serializedData": f"Int|0|(Session,Implicit,{{{m.VAR_VUE}}},{{{m.VAR_VUE}}})"}}]
    sd["ValueVariables_UxmlAttributeFlags"] = 1
    sd["BindFunction"] = []
    sd["BindFunction_UxmlAttributeFlags"] = 1
    t.elem(env)["m_Classes"] = [CLASSE]
    m.regle(st, t, env, {"flex-direction": "row", "flex-grow": 1, "flex-shrink": 1, "min-width": 0})
    for k in (gauche, rangee, droite):
        move(t, k, env)
    for r in t.walk(rangee):
        vv = t.sd(r).get("ValueVariables")
        if vv and any(v.get("m_name") == m.VAR_VUE for v in vv):
            t.sd(r)["ValueVariables"] = [v for v in vv if v.get("m_name") != m.VAR_VUE]
    # mode Grand = 1er enfant de l'aiguillage des affichages de chaque joueur
    for cote, col in zip((gauche, droite), t.children(rangee)):
        sw = t.children(col)[0]
        grand = t.children(sw)[0]
        bas = next((r for r in t.walk(grand) if t.name(r) == m.NOM_BOUTON_VUE), None)
        if bas is None:
            continue
        move(t, bas, cote)
        m.attacher_feuille(t, bas)
        m.regle(st, t, bas, {"flex-direction": "row", "flex-shrink": 0, "margin-top": 14,
                             "justify-content": "flex-start" if cote == gauche else "flex-end"})


def ensemble(t, st, src):
    cadre = next((r for r in t.walk() if t.name(r) == "Attributes-frame"), None)
    poly = next((r for r in t.walk() if typ(t, r).endswith("FMSpiderChart")), None)
    if cadre is None:
        return ["#Attributes-frame introuvable"]
    if poly is not None:   # la case du polygone : enfant de #Attributes-frame qui le contient
        case = next((k for k in t.children(cadre) if poly in set(t.walk(k))), None)
        if case is not None:
            masquer(t, case)
    for i, c in enumerate(m.COULEURS):
        m.regle_classe(st, f"uipicker-mb-bande-{i}", [
            (-1, "--track-width", [(2, m.DIAMETRE * (m.BORNES[i] - (m.BORNES[i - 1] if i else 0)) / 2)]),
            (-1, "--track-colour", [(4, {"r": 0, "g": 0, "b": 0, "a": 0})]),
            (-1, "--current-colour", [(4, dict(zip("rgba", (*c, 1.0))))]),
            (-1, "--line-width", [(2, 0.0)]), (-1, "--line-colour", [(4, {"r": 0, "g": 0, "b": 0, "a": 0})])])
    m.attacher_feuille(t, cadre)
    # v5 (le joueur : « la taille et le pied sont bugués, en Grand seulement ») : notre rangée (flex-shrink 0) écrasait
    # #Frame de FM (pied / taille) : lui et tout son contenu ne rétrécissent plus
    m.regle_classe(st, CLASSE_FIXE, [(m.P["flex-shrink"][0], "", [(2, 0.0)])])
    fr = next((k for k in t.children(cadre) if t.name(k) == "Frame"), None)
    for r in (list(t.walk(fr)) if fr is not None else []):
        t.elem(r)["m_Classes"] = (t.elem(r).get("m_Classes") or []) + [CLASSE_FIXE]
    # v6 (le joueur : « espace vide de ouf en haut, en Grand ça sort du cadre ») : #Frame (pied / taille à gauche
    # et à droite) prenait une rangée entière au-dessus des pizzas -> pizzas DANS #Frame, entre #Left et #Right
    droite = fr is not None and next((k for k in t.children(fr) if t.name(k) == "Right"), None)
    if droite:
        m.regle_classe(st, CLASSE_GRANDIT, [(m.P["flex-grow"][0], "", [(2, 1.0)])])
        t.elem(fr)["m_Classes"] = (t.elem(fr).get("m_Classes") or []) + [CLASSE_GRANDIT]
        rangee = plain(t, fr, t.children(fr).index(droite), [CLASSE], NOM)
        m.attacher_feuille(t, fr)
        m.regle(st, t, rangee, {"flex-direction": "row", "justify-content": "space-around", "flex-grow": 1,
                                "flex-shrink": 1, "min-width": 0})
    else:
        rangee = plain(t, cadre, None, [CLASSE], NOM)
        m.regle(st, t, rangee, {"flex-direction": "row", "justify-content": "space-around", "margin-top": 12,
                                "flex-shrink": 0})
    m.attacher_feuille(t, rangee)
    erreurs = 0
    for sujet in JOUEURS:
        m.SUJET = sujet
        col = plain(t, rangee, None, ["flex-basis-0"])   # classe de FM : deux moitiés égales
        m.regle(st, t, col, {"flex-grow": 1, "flex-direction": "column", "align-items": "center",
                             "justify-content": "center"})
        # v8 (le joueur : « le bouton Stats /90 dans les comparaisons aussi ») : même variable de session que la fiche
        erreurs += m.pizza_modes(t, st, src, col, MODES, liste=True)
    m.sans_souris(t, rangee)
    if droite:
        bouton_sur_le_cote(t, st, src, fr, rangee)
    msg = ["Vue d'ensemble : polygone masqué, 2 pizzas (joueur de gauche / de droite) avec leur sélecteur"]
    if erreurs:
        msg.append(f"{erreurs} valeur(s) sans chemin remplacé")
    return msg


def appliquer():
    src, manque = m.sources()
    if manque:
        return ["modèles de FM introuvables : " + ", ".join(manque)]
    for k, v in GEO.items():
        setattr(m, k, v)
    msgs, ecrit = [], False
    for nom in MODELES:
        o = fc.ouvrir(nom)
        if o is None:
            msgs.append(f"{nom} introuvable")
            continue
        bundle, obj, tt, t = o
        if any(CLASSE in (t.elem(r).get("m_Classes") or []) for r in t.walk() if t.name(r) == NOM):
            continue
        st = Styles(bundle, tt)
        m.neutraliser_regles(st)
        nettoyer(t)
        m.regle_classe(st, m.CLASSE_MASQUE, [(m.DISPLAY, "", [(1, 6)])])
        res = onglet(t, st) if nom == ONGLET else ensemble(t, st, src)
        msgs += [f"{nom} : {x}" for x in res]
        if any("introuvable" in x for x in res):
            continue
        st.save()
        fc.enregistrer(*o)
        ecrit = True
    if ecrit:
        nb.save_all()
    return msgs


def retirer():
    msgs = []
    for nom in MODELES:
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
        msgs.append(f"{nom} : attributs / polygone de retour")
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
