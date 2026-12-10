"""ESSAI Moneyball : panneau du rôle (Tactiques, choix du rôle d'un poste) sans les attributs-clés.

Mode Moneyball (le joueur, 2026-12-10) : plus aucun attribut. v1 (2026-12-10) : dans PlayerInstructionRoleDetailsBlock
et PlayerInstructionRoleSimplifiedDetailsBlock, le bloc #KeyAttributes (titre « Attributs-clé » + liste) et le trait
juste au-dessus masqués (display: none) ; la description du rôle (flex-grow) prend la place.
Menu Outils FM.bat (jeu fermé) : 124. Usage : essai_moneyball_role.py appliquer [--dry-run] | retirer [--dry-run]
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mb_fiche as m  # noqa: E402  (règles de classe ; importe aussi chemins / commun)
import notes_au_lieu_des_libelles as nb  # noqa: E402
import feliciter_coches as fc  # noqa: E402
from arbre import Styles  # noqa: E402

MODELES = ["PlayerInstructionRoleDetailsBlock", "PlayerInstructionRoleSimplifiedDetailsBlock"]
VERSION = 1
CLASSE = f"uipicker-essai-moneyball-role-v{VERSION}"
BLOC = "KeyAttributes"


def a_masquer(t):
    """#KeyAttributes et, s'il le précède, le trait de séparation (modèle layout-divider-…)"""
    bloc = next((r for r in t.walk() if t.name(r) == BLOC), None)
    if bloc is None:
        return []
    out = [bloc]
    freres = t.children(t.parent[bloc])
    i = freres.index(bloc)
    if i and "divider" in (t.elem(freres[i - 1]).get("m_TemplateAlias") or ""):
        out.insert(0, freres[i - 1])
    return out


def nettoyer(t):
    fait = False
    for r in t.walk():
        cl = t.elem(r).get("m_Classes") or []
        garde = [c for c in cl if c != m.CLASSE_MASQUE and not c.startswith("uipicker-essai-moneyball-role-v")]
        if garde != cl:
            t.elem(r)["m_Classes"] = garde
            fait = True
    return fait


def appliquer():
    msgs = []
    for modele in MODELES:
        o = fc.ouvrir(modele)
        if o is None:
            msgs.append(f"{modele} introuvable")
            continue
        bundle, obj, tt, t = o
        cibles = a_masquer(t)
        if not cibles:
            msgs.append(f"{modele} : #{BLOC} introuvable")
            continue
        if CLASSE in (t.elem(cibles[-1]).get("m_Classes") or []):
            continue
        st = Styles(bundle, tt)
        m.neutraliser_regles(st)
        nettoyer(t)
        m.regle_classe(st, m.CLASSE_MASQUE, [(m.DISPLAY, "", [(1, 6)])])   # display: none
        for r in cibles:
            m.attacher_feuille(t, r)
            t.elem(r)["m_Classes"] = (t.elem(r).get("m_Classes") or []) + [m.CLASSE_MASQUE, CLASSE]
        st.save()
        fc.enregistrer(*o)
        msgs.append(f"{modele} : attributs-clés masqués (v{VERSION})")
    if any("masqués" in x for x in msgs):
        nb.save_all()
    return msgs


def retirer():
    msgs = []
    for modele in MODELES:
        o = fc.ouvrir(modele)
        if o is None:
            continue
        bundle, obj, tt, t = o
        if not nettoyer(t):
            continue
        st = Styles(bundle, tt)
        m.neutraliser_regles(st)
        st.save()
        fc.enregistrer(*o)
        msgs.append(f"{modele} : attributs-clés de retour")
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
