"""Mode Moneyball (ex-essai_rapport_bandeau) : bandeau du recruteur (Recrutement > Rapports, rapport façon FM24) sur une ligne.

Le joueur (2026-12-10) : « la barre du haut en Grand, bien épaisse pour rien, on devrait pouvoir tout mettre sur une
ligne ». Actions / Ignorer le rapport / Conserver le rapport (modèle ScoutingCentreActionsButtons, rangée de FM en
flex-wrap) passaient à la ligne : la rangée se laissait rétrécir. v1 : chaque instance du modèle dans
PlayerRecommendationsMainBlock et sa rangée parente en flex-shrink 0 (règle de classe), sans reconstruire le rapport
(rapport_recrutement_fm24 ne trouve plus le polygone dans la fiche d'origine 27.2 : port à faire à la validation).
À lancer APRÈS essai_moneyball_partout (qui neutralise les règles de classe de ce modèle quand il se réapplique).
Menu Outils FM.bat (jeu fermé) : 124. Usage : essai_rapport_bandeau.py appliquer [--dry-run] | retirer [--dry-run]
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mb_fiche as m  # noqa: E402  (règles de classe ; importe aussi chemins / commun)
import notes_au_lieu_des_libelles as nb  # noqa: E402
import feliciter_coches as fc  # noqa: E402
from arbre import Styles  # noqa: E402

MODELE = "PlayerRecommendationsMainBlock"
ACTIONS = "ScoutingCentreActionsButtons"
# v2 (le joueur, rapport dans un mail en Grand : « la barre à droite sort ») : le bandeau (#ScoutInfo) passe à la ligne
# quand la place manque (flex-wrap) ; les boutons restent groupés, calés à droite
# v3 (le joueur, Grand et Moyen : « c'est le truc à droite qui doit bouger, redonne-lui de la place ») : colonne de
# gauche (pizza + Infos) flex-grow 2 -> 1 : moitié / moitié avec la colonne de droite (Superbe, transferts, comparaison)
# v4 (le joueur, Grand : la liste Stats /90 déborde à gauche sur la moitié gauche) : la chaîne de la colonne de gauche
# jusqu'à la racine Moneyball se laisse rétrécir (flex-shrink 1, min-width 0) : les libellés de la liste s'abrègent
# v5 (le joueur : toujours en Grand) : flex-shrink ne joue pas en largeur dans une colonne : max-width 100 % sur la
# chaîne et les conteneurs de la racine Moneyball (sauf largeur fixe / absolus)
VERSION = 5
CLASSE_RETRECI = f"uipicker-essai-bandeau-v{VERSION}-retreci"
NOM_MB = "UIPickerMoneyballPartout"
CLASSE = f"uipicker-essai-bandeau-v{VERSION}"
CLASSE_GAUCHE = f"uipicker-essai-bandeau-v{VERSION}-gauche"
GROW_GAUCHE = (2, 1)   # (FM, essai)
CLASSE_BANDEAU = f"uipicker-essai-bandeau-v{VERSION}-ligne"
PREFIXE = "uipicker-essai-bandeau-v"
FLEX_SHRINK = m.P["flex-shrink"][0]
FLEX_WRAP = 131086
JUSTIFY = m.P["justify-content"][0]


def cibles(t):
    out = []
    for r in t.walk():
        if (t.elem(r).get("m_TemplateAlias") or "") == ACTIONS:
            out.append(r)
            if r in t.parent:
                out.append(t.parent[r])
    return out


def bandeaux(t):
    return [t.parent[t.parent[r]] for r in t.walk() if (t.elem(r).get("m_TemplateAlias") or "") == ACTIONS
            and r in t.parent and t.parent[r] in t.parent]


def gauches(t):
    """1re colonne de la rangée du rapport (sous #ScoutInfo et son séparateur), flex-grow 2 chez FM"""
    out = []
    for b in bandeaux(t):
        haut = t.parent.get(b)
        if haut is None:
            continue
        kids = t.children(haut)
        apres = kids[kids.index(b) + 1:]
        rangee = next((k for k in apres if "row-direction-normal" in (t.elem(k).get("m_Classes") or [])), None)
        if rangee is not None and t.children(rangee):
            out.append(t.children(rangee)[0])
    return out


def a_la_regle(st):
    vus = {p.get("m_Value") for rg in st.sh["m_Rules"] for cs in rg.get("m_ComplexSelectors") or []
           for s in cs["m_Selectors"] for p in s["m_Parts"]}
    return CLASSE in vus and CLASSE_BANDEAU in vus


def nettoyer(t, st=None):
    fait = False
    for r in t.walk():
        cl = t.elem(r).get("m_Classes") or []
        if st is not None and any(c.startswith(PREFIXE) and c.endswith("-gauche") for c in cl):
            st.style(t, r, {"flex-grow": GROW_GAUCHE[0]})
        if st is not None and any(c.startswith(PREFIXE) and c.endswith("-retreci") for c in cl):
            st.style(t, r, {"flex-shrink": 0})
        garde = [c for c in cl if not c.startswith(PREFIXE)]
        if garde != cl:
            t.elem(r)["m_Classes"] = garde
            fait = True
    return fait


def appliquer():
    o = fc.ouvrir(MODELE)
    if o is None:
        return [f"{MODELE} introuvable"]
    bundle, obj, tt, t = o
    cs = cibles(t)
    if not cs:
        return [f"{MODELE} : #{ACTIONS} introuvable"]
    st = Styles(bundle, tt)
    regle = a_la_regle(st)
    bs = bandeaux(t)
    poses = all(CLASSE in (t.elem(r).get("m_Classes") or []) for r in cs) \
        and all(CLASSE_BANDEAU in (t.elem(r).get("m_Classes") or []) for r in bs) \
        and all(CLASSE_GAUCHE in (t.elem(r).get("m_Classes") or []) for r in gauches(t)) \
        and all(CLASSE_RETRECI in (t.elem(r).get("m_Classes") or []) for r in t.walk() if t.name(r) == NOM_MB)
    if regle and poses:
        return []
    nettoyer(t, st)
    if not regle:   # pas de neutraliser_regles ici : les règles de essai_moneyball_partout vivent dans ce modèle
        m.regle_classe(st, CLASSE, [(FLEX_SHRINK, "", [(2, 0.0)]), (JUSTIFY, "", [(7, "flex-end")])])
        m.regle_classe(st, CLASSE_BANDEAU, [(FLEX_WRAP, "", [(7, "wrap")])])
    for r in cs:
        m.attacher_feuille(t, r)
        t.elem(r)["m_Classes"] = (t.elem(r).get("m_Classes") or []) + [CLASSE]
    for r in bs:
        m.attacher_feuille(t, r)
        t.elem(r)["m_Classes"] = (t.elem(r).get("m_Classes") or []) + [CLASSE_BANDEAU]
    gs = gauches(t)
    n_retreci = 0
    for r in gs:   # style intégré (passe avant les classes)
        st.style(t, r, {"flex-grow": GROW_GAUCHE[1]})
        t.elem(r)["m_Classes"] = (t.elem(r).get("m_Classes") or []) + [CLASSE_GAUCHE]
        racine = next((k for k in t.walk(r) if t.name(k) == NOM_MB), None)
        a = racine
        n_retreci += racine is not None
        if racine is not None:
            for k in list(t.walk(racine))[1:]:
                ids = {p[0] for p in st.values(t.elem(k).get("m_RuleIndex", -1))} if t.elem(k).get("m_RuleIndex", -1) >= 0 else set()
                if not ids & {m.P["width"][0], 131102} and len(t.children(k)):
                    st.style(t, k, {"max-width": {"unit": 2, "value": 100.0}, "min-width": 0})
        while a is not None and a != r:
            st.style(t, a, {"flex-shrink": 1, "min-width": 0, "max-width": {"unit": 2, "value": 100.0}})
            t.elem(a)["m_Classes"] = (t.elem(a).get("m_Classes") or []) + [CLASSE_RETRECI]
            a = t.parent.get(a)
    st.save()
    fc.enregistrer(*o)
    nb.save_all()
    return [f"{MODELE} : bandeau du recruteur sur une ligne ({len(cs) // 2} bandeau(x)), colonne de droite élargie ({len(gs)}), liste rétrécissable ({n_retreci}), v{VERSION}"]


def retirer():
    o = fc.ouvrir(MODELE)
    if o is None:
        return []
    bundle, obj, tt, t = o
    st = Styles(bundle, tt)
    if not nettoyer(t, st):
        return []
    st.save()
    fc.enregistrer(*o)
    nb.save_all()
    return [f"{MODELE} : bandeau du recruteur d'origine"]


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
