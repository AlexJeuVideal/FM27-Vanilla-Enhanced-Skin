"""ESSAI Moneyball : infobulle du joueur (PlayerAttributesTooltipBlock) — pizza des stats /90 à la place des attributs.

Mode Moneyball (le joueur, 2026-12-10) : plus aucun attribut, des stats à la place ; polygone retiré.
v1 (2026-12-10) : le bloc des attributs (et le polygone d'infobulle_pieds, UIPickerPolygoneInfobulle) masqué, la case
du polygone en haut à droite d'Infos masquée ; pizza « Tous » (12 stats) à leur place, mêmes briques que la fiche
(essai_moneyball_fiche : secteurs, légendes, séparateurs, 5 paliers). SANS sélecteur de postes : dans une infobulle un
clic la ferme, ses BindingVariables ne sont pas lues et un aiguillage s'y construit en retard (infobulle_pieds).
L'arc des secteurs : variable de la racine (value-vars, comme {positionmask}), seule forme lue dans l'infobulle.
Données : player.<Stat>.PropertyValue (la fiche : person.) ; sonde « person » en bas pour comparer.
v2 (2026-12-10) : v1 VUE : valeurs OK (player.), AUCUN secteur (variable de la racine pas lue) ; le joueur veut le
sélecteur -> même construction que la fiche (pizza_postes : BindingVariables par poste pour l'arc, aiguillage,
sélecteur en haut, départ sur le poste). Risques : clic qui ferme l'infobulle, aiguillage construit en retard.
v3 (2026-12-10) : v2 VUE : pizza + sélecteur OK, mais la bulle ne grandit pas (tuiles de taille fixe placées par le
jeu, aucun modèle n'inclut celui-ci ; min-height sans effet) : la rangée du bas passe dessus -> pizza tassée dans la
place d'origine (diamètre 150, ellipse 250 x 98, légendes 120 px), plus de hauteur mini.
v4 (2026-12-10) : la bulle = grille PlayerReportTooltipGridComposition (ui-tileslayouts) : attributs 10x4 en y 2,
rangée du bas (Rapport, Bonheur, Polyvalence) en y 6. Bloc des attributs passé à 10 x (4 + RANGEES_EN_PLUS), rangée du
bas descendue d'autant (composition seule, pas la description : elle sert aussi à la fiche Small) ; pizza de la v2.
v5 (2026-12-10) : v4 VUE : taille OK ! Mais un clic de poste marche, puis plus rien. Test : sans le départ automatique
sur le poste (BindingSetter sans fonctions, départ sur Tous) pour voir si c'est lui qui reprend la main.
v6 (2026-12-10) : v5 VUE : toujours bloqué après 1 clic (limite de FM : après un clic la bulle ne prend plus la
souris). Le joueur : « faut que le sélecteur marche vraiment ». Cause probable : nos boutons (copiés de la fiche) ont
focusable 1, toutes les cases cliquables des bulles de FM ont 0 -> le 1er clic prend le focus et la bulle se croit
quittée. Boutons passés à focusable 0 ; départ sur le poste rétabli.
v7 (2026-12-10) : le joueur : « LE PROBLÈME C'EST LA HITBOX DES BOUTONS » -> tout sauf le ButtonGroup en
pickingMode 1 (Ignore) : plus rien ne recouvre la zone de clic des boutons.
v9 (2026-12-10) : pieds (crans de couleur) de tous les joueurs dans Infos, juste au-dessus des caractéristiques
(copie du bloc gardien d'infobulle_pieds, original masqué).
v8 (2026-12-10) : v7 VU : sélecteur OK ! Départ sur le poste de base pour tous les postes (DEPARTS de la fiche).
v15 (2026-12-12, retour testeur) : bouton Pizza / Stats /90 de la fiche (pizza_postes liste=True, même variable de
session uipickermbvue) ; bouton calé en bas à droite hors mise en page (rien ne bouge), lignes de la liste 22 px.
v16 (2026-12-12) : bouton sur « Gardien » -> légende des genres + bouton sur une rangée centrée en bas (en flux).
Menu Outils FM.bat (jeu fermé) : 124. Usage : essai_moneyball_bulle.py appliquer [--dry-run] | retirer [--dry-run]
"""
import copy
import os
import sys

import UnityPy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mb_fiche as m  # noqa: E402  (briques de la pizza ; importe aussi chemins / commun)
import langue  # noqa: E402
import notes_au_lieu_des_libelles as nb  # noqa: E402
import feliciter_coches as fc  # noqa: E402
import sauvegarde_originaux as backup  # noqa: E402
from arbre import Styles  # noqa: E402
from elements import typ, plain  # noqa: E402

MODELE = "PlayerAttributesTooltipBlock"
VERSION = 19   # v19 : curseur de FM sur les boutons (mb_fiche v40) ; v18 : bouton Pizza / Stats en icônes (mb_fiche v39) ; v17 : libellés coupés de la liste = texte entier au survol (mb_fiche v38)
NOM = "UIPickerMoneyballBulle"
CLASSE_INFOS = "uipicker-mb-infos-aere"   # v13 : marge sous chaque ligne de la colonne Infos
NOM_TRAIT = "UIPickerMoneyballTraitPiedsBulle"   # v13 : trait entre pieds et caractéristiques
NOM_PIEDS = "UIPickerMoneyballPiedsBulle"   # v9 : pieds de tous les joueurs dans Infos, au-dessus des caractéristiques
CLASSE = f"uipicker-essai-moneyball-bulle-v{VERSION}{langue.SUFFIXE}"   # autre langue : refait (textes traduits)
VAR_RACINE = "{uipickermbarc}{Int|%d|}"      # ajoutée aux value-vars de la racine (BindingVariablesComponent)
POSTE = 0                                     # préréglage de essai_moneyball_fiche.POSTES : 0 = Tous

# dessin de la bulle (zone des attributs ~ 650 x 290)
# v13 (le joueur : « réduis un peu la taille du texte, faut que ça tienne dans les carrés ») : textes 13 / 11 px,
# pastilles un peu plus larges
GEO = dict(DIAMETRE=210, RX_LIBELLE=250, RY_LIBELLE=140, LARGEUR_LIB=150, HAUTEUR_LIB=34, TAILLE_VALEUR=13,
           TAILLE_LIBELLE=11)
# v4 : grille de la bulle (ui-tileslayouts)
TUILES_GRILLE = os.path.join(nb.AA, "ui-tileslayouts_assets_all.bundle")
COMPOSITION = "PlayerReportTooltipGridComposition"
BLOC = "PlayerAttributesBlock"
RANGEES_EN_PLUS = 2
DEPART_AUTO = True    # v5 : coupé pour test (pas la cause) ; v6 : rétabli
CLASSE_HAUTE = "uipicker-mb-bulle-haute"     # v2 (le joueur : « agrandir le tooltip de haut en bas ») : hauteur mini
HAUTEUR_MINI = 0                             # px du bloc contenu (attributs d'origine ~ 290)
GEO["LARGEUR_GRAPHE"] = int(2 * (GEO["RX_LIBELLE"] + GEO["LARGEUR_LIB"] / 2)) + 8
GEO["HAUTEUR_GRAPHE"] = int(2 * (GEO["RY_LIBELLE"] + GEO["HAUTEUR_LIB"] / 2)) + 8
SUJET = "player."
# v15 : liste Stats /90 (vue_liste de la fiche) : lignes un peu plus basses (colonne Attaque + Gardien = 13 lignes,
# doit tenir dans la hauteur de la pizza) ; bouton Pizza / Stats compact
HAUT_LIGNE_LISTE = 22
PADDING_BOUTON_VUE = 6
LISTE = True   # False = sans bouton ni liste (ce que l'app pose encore : Rust v14)


def vars_racine(t):
    return next((r for r in t.walk() if typ(t, r).endswith("BindingVariablesComponent")
                 and any(p.get("name") == "value-vars" for p in t.elem(r).get("m_Properties") or [])), None)


def retirer_ecran(t):
    fait = False
    for r in [r for r in t.walk() if t.name(r) in (NOM, NOM_PIEDS, NOM_TRAIT)]:
        t.remove(r)
        fait = True
    for r in t.walk():
        cl = t.elem(r).get("m_Classes") or []
        if m.CLASSE_MASQUE in cl or CLASSE_HAUTE in cl or CLASSE_INFOS in cl:
            t.elem(r)["m_Classes"] = [c for c in cl if c not in (m.CLASSE_MASQUE, CLASSE_HAUTE, CLASSE_INFOS)]
            fait = True
        for p in t.elem(r).get("m_Properties") or []:
            if p.get("name") == "value-vars" and ",{uipickermbarc}" in p["value"]:
                v = p["value"]
                i = v.index(",{uipickermbarc}")
                j = v.index("}", v.index("{Int|", i)) + 1
                p["value"] = v[:i] + v[j:]
                fait = True
    return fait


def masquer(t, r):
    cl = t.elem(r).get("m_Classes") or []
    if m.CLASSE_MASQUE not in cl:
        t.elem(r)["m_Classes"] = cl + [m.CLASSE_MASQUE]


def construire(t, st):
    m.neutraliser_regles(st)
    retirer_ecran(t)
    for k, v in GEO.items():            # les briques de la fiche lisent ces réglages du module
        setattr(m, k, v)
    m.SUJET = SUJET
    attrs = next((r for r in t.walk() if t.binding(r) == "player.IsGoalkeeper"
                  and typ(t, r).endswith("BindableSwitchElement")), None)
    rv = vars_racine(t)
    if attrs is None or rv is None:
        return ["attributs (player.IsGoalkeeper) ou variables de la racine introuvables"]
    # bloc à remplacer : le polygone d'infobulle_pieds s'il est là (il contient les attributs), sinon les attributs
    bloc = next((r for r in t.walk() if t.name(r) == "UIPickerPolygoneInfobulle"), None) or attrs
    contenu = t.parent[bloc]
    src, manque = m.sources()
    if manque:
        return ["modèles de FM introuvables : " + ", ".join(manque)]
    m.regle_classe(st, m.CLASSE_MASQUE, [(m.DISPLAY, "", [(1, 6)])])
    masquer(t, bloc)
    # case du polygone (en haut à droite d'Infos)
    for r in t.walk():
        if typ(t, r).endswith("SICheckBox") and ((t.sd(r).get("SelectionBinding") or {}).get("m_path") or "") \
                .startswith("game.gamecurrentmanager"):
            masquer(t, r)
    m.attacher_feuille(t, contenu)
    for r in t.walk(t.parent[contenu] if contenu in t.parent else contenu):
        if t.name(r) == "InfoHeader":
            m.attacher_feuille(t, r)
    for i, c in enumerate(m.COULEURS):
        m.regle_classe(st, f"uipicker-mb-bande-{i}", [
            (-1, "--track-width", [(2, m.DIAMETRE * (m.BORNES[i] - (m.BORNES[i - 1] if i else 0)) / 2)]),
            (-1, "--track-colour", [(4, {"r": 0, "g": 0, "b": 0, "a": 0})]),
            (-1, "--current-colour", [(4, dict(zip("rgba", (*c, 1.0))))]),
            (-1, "--line-width", [(2, 0.0)]), (-1, "--line-colour", [(4, {"r": 0, "g": 0, "b": 0, "a": 0})])])
    racine = plain(t, contenu, t.children(contenu).index(bloc), [CLASSE], NOM)
    m.attacher_feuille(t, racine)
    m.regle(st, t, racine, {"flex-grow": 1, "flex-direction": "column"})
    if HAUTEUR_MINI and CLASSE_HAUTE not in (t.elem(contenu).get("m_Classes") or []):
        t.elem(contenu)["m_Classes"] = (t.elem(contenu).get("m_Classes") or []) + [CLASSE_HAUTE]
    m.HAUT_LIGNE_LISTE = HAUT_LIGNE_LISTE
    # v15 (retour testeur) : bouton Pizza / Stats /90 + liste, comme la fiche (même variable de session VAR_VUE)
    erreurs = m.pizza_postes(t, st, src, racine, depart=DEPART_AUTO, liste=LISTE)
    vue_ok = bouton_vue_compact(t, st, racine)
    # v6 : boutons sans focus (comme les cases des bulles de FM) : le focus du 1er clic coupait la souris de la bulle
    for r in t.walk(racine):
        if typ(t, r).endswith("SIButton"):
            t.sd(r)["focusable"] = 0
            t.sd(r)["focusable_UxmlAttributeFlags"] = 0   # v2 : comme la fiche (sélecteur en haut, départ sur le poste)
    # v13 : sonde « person » retirée (place)
    # v7 (le joueur : « le problème c'est la hitbox des boutons ») : tout ce qui n'est pas le sélecteur ignore la
    # souris (pickingMode 1) : graphe, légendes, préréglages de l'aiguillage ne passent plus devant les boutons
    m.sans_souris(t, racine)
    pieds_ok = pieds_dans_infos(t)
    # v13 (le joueur : « mieux espacer les infos ») : chaque ligne de la colonne Infos un peu plus aérée
    droite = next((r for r in t.walk() if t.name(r) == "RightBlock"), None)
    if droite is not None:
        m.regle_classe(st, CLASSE_INFOS, [(m.P["margin-bottom"][0], "", [(3, m.px(10))])])
        m.attacher_feuille(t, droite)
        for r in t.children(droite):
            if "divider" not in (t.elem(r).get("m_TemplateAlias") or ""):
                t.elem(r)["m_Classes"] = (t.elem(r).get("m_Classes") or []) + [CLASSE_INFOS]
    msg = [f"pizza Moneyball v{VERSION} ({len(m.POSTES)} postes, sélecteur en haut, bouton Pizza / Stats /90) à la "
           f"place des attributs, case du polygone masquée"]
    msg.append("pieds dans Infos au-dessus des caractéristiques" if pieds_ok
               else "pieds : bloc des gardiens d'infobulle_pieds absent (laissés tels quels)")
    if not vue_ok:
        msg.append("bouton Pizza / Stats introuvable (laissé sous la pizza)")
    if erreurs:
        msg.append(f"{erreurs} valeur(s) sans chemin remplacé")
    return msg


def bouton_vue_compact(t, st, racine):
    """v15 : bouton calé en bas à droite hors mise en page. v16 (le joueur : il coupait « Gardien ») : la légende des
    genres sort de la vue Pizza et rejoint le bouton sur UNE rangée centrée en bas, en flux (rien ne recouvre rien ;
    hors de l'aiguillage : visible aussi en vue Stats, où les pastilles ont la couleur du genre ; pas reconstruite au
    clic). Pas de rangée de grille en plus (bulle déjà à 10 rangées)"""
    from elements import move
    bas = next((r for r in t.walk(racine) if t.name(r) == m.NOM_BOUTON_VUE), None)
    if bas is None:
        return False
    lib = next((r for r in t.walk(racine) if t.sd(r).get("text") == m.GENRES[0][0]), None)
    genres = t.parent[t.parent[lib]] if lib is not None else None
    if genres is not None and len(t.children(genres)) == len(m.GENRES):
        move(t, genres, bas, 0)
        m.regle(st, t, genres, {"flex-direction": "row", "align-items": "center", "flex-shrink": 0,
                                "margin-right": 10})
        for item in t.children(genres):
            m.regle(st, t, item, {"flex-direction": "row", "align-items": "center", "margin-left": 4,
                                  "margin-right": 4})
    m.regle(st, t, bas, {"flex-direction": "row", "justify-content": "center", "align-items": "center",
                         "flex-shrink": 0, "margin-top": 2, "margin-bottom": 4})
    for r in t.walk(bas):
        if typ(t, r).endswith("SIButton"):
            m.regle(st, t, r, {"margin-right": 3, "padding-left": PADDING_BOUTON_VUE,
                               "padding-right": PADDING_BOUTON_VUE})
    return True


def pieds_dans_infos(t):
    """v9 (le joueur : « les pieds à droite dans la barre, juste au-dessus des carac, avec la couleur, comme sur la
    fiche ») : le bloc des pieds d'infobulle_pieds, réservé aux gardiens (#UIPickerGardienSeulement), recopié pour
    tous juste avant les caractéristiques ; l'original masqué (pas de doublon chez les gardiens)"""
    droite = next((r for r in t.walk() if t.name(r) == "RightBlock"), None)
    gk = next((r for r in t.walk() if t.name(r) == "UIPickerGardienSeulement"), None)
    if droite is None or gk is None or not t.children(gk) or gk not in t.children(droite):
        return False
    bloc = t.children(gk)[0]
    carac = next((r for r in t.children(droite) if any(t.name(k) == "TraitsIcon" for k in t.walk(r))), None)
    index = t.children(droite).index(carac) if carac is not None else None
    p = m.copie(t, (t, bloc), droite, index, avec_enfants=True, garder_classes=True)
    t.sd(p)["name"] = NOM_PIEDS
    t.elem(p)["m_Classes"] = [c for c in t.elem(p)["m_Classes"] if c != m.CLASSE_MASQUE] + ["align-self-stretch"]
    # v13 (le joueur : « un séparateur entre les pieds et les carac ») : trait de FM de la colonne Infos, recopié
    div = next((r for r in t.walk(droite) if "divider" in (t.elem(r).get("m_TemplateAlias") or "")), None)
    if carac is not None and div is not None:
        tr = m.copie(t, (t, div), droite, t.children(droite).index(p) + 1, avec_enfants=True, garder_classes=True)
        t.sd(tr)["name"] = NOM_TRAIT
    masquer(t, bloc)
    return True


def appliquer():
    o = fc.ouvrir(MODELE)
    if o is None:
        return [f"{MODELE} introuvable"]
    bundle, obj, tt, t = o
    if any(CLASSE in (t.elem(r).get("m_Classes") or []) for r in t.walk() if t.name(r) == NOM):
        return []
    st = Styles(bundle, tt)
    msg = construire(t, st)
    if any("introuvable" in x for x in msg):
        return [f"{MODELE} : {x}" for x in msg]
    st.save()
    fc.enregistrer(*o)
    nb.save_all()
    return [f"{MODELE} : {x}" for x in msg]


def retirer():
    o = fc.ouvrir(MODELE)
    if o is None:
        return []
    bundle, obj, tt, t = o
    st = Styles(bundle, tt)
    if not retirer_ecran(t):
        return []
    m.neutraliser_regles(st)
    st.save()
    fc.enregistrer(*o)
    nb.save_all()
    return [f"{MODELE} : pizza Moneyball de l'infobulle retirée"]


def grille_voulue(orig):
    """composants de la bulle : attributs plus hauts, tout ce qui est dessous descendu d'autant ; None si autre forme"""
    comps = copy.deepcopy(orig["m_gridComponents"])
    bloc = next((c for c in comps if c["m_elementID"] == BLOC), None)
    if bloc is None:
        return None
    bas = bloc["m_location"]["y"] + bloc["m_location"]["height"]
    for c in comps:
        if c is bloc:
            continue
        if c["m_location"]["y"] >= bas:
            c["m_location"]["y"] += RANGEES_EN_PLUS
    bloc["m_location"]["height"] += RANGEES_EN_PLUS
    bloc["m_minSize"]["y"] += RANGEES_EN_PLUS
    for g in bloc["m_gridElementConfigs"]:
        g["Size"]["y"] += RANGEES_EN_PLUS
    return comps


def grille(retirer_):
    env = UnityPy.load(TUILES_GRILLE)
    src = backup.backup_path(TUILES_GRILLE)
    orig_env = UnityPy.load(src if os.path.exists(src) else TUILES_GRILLE)
    orig = next((o.read_typetree() for o in orig_env.objects
                 if o.type.name == "MonoBehaviour" and o.peek_name() == COMPOSITION), None)
    obj = next((o for o in env.objects if o.type.name == "MonoBehaviour" and o.peek_name() == COMPOSITION), None)
    if orig is None or obj is None:
        return [f"{COMPOSITION} : introuvable, bulle pas agrandie"]
    tt = obj.read_typetree()
    comps = orig["m_gridComponents"] if retirer_ else grille_voulue(orig)
    if comps is None:
        return [f"{COMPOSITION} : autre forme, laissée"]
    if tt["m_gridComponents"] == comps:
        return []
    tt["m_gridComponents"] = copy.deepcopy(comps)
    obj.save_typetree(tt)
    data = env.file.save(packer="original")
    msg = f"{COMPOSITION} : " + ("d'origine" if retirer_ else f"attributs +{RANGEES_EN_PLUS} rangées, bas descendu")
    if nb.DRY_RUN:
        return [msg, f"(essai à blanc : rien écrit, {os.path.basename(TUILES_GRILLE)} ferait {len(data) / 1e6:.2f} Mo)"]
    backup.write_bundle(TUILES_GRILLE, data)
    return [msg]


def main(argv):
    if "--dry-run" in argv:
        nb.DRY_RUN = True
    argv = [a for a in argv if a != "--dry-run"]
    fn = {"appliquer": appliquer, "retirer": retirer}.get(argv[0] if argv else "")
    if fn is None:
        sys.exit(__doc__)
    msgs = fn() + grille(fn is retirer)
    print("\n".join(msgs) or "rien à faire")


if __name__ == "__main__":
    main(sys.argv[1:])
