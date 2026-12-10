"""ESSAI : caractéristiques de la fiche joueur écrasées en Grand (texte sur Suspensions).

Le joueur (2026-12-10, capture Large) : sous Réputation, « Caractéristiques » passe sur Suspensions. FM 27.2 a mis
`flex-grow-class flex-basis-0` sur l'INSTANCE #PlayerTraitsFrameList de PlayerAttributesLargeBlock (fiche_joueur_plus
traits-defil v4 ne remet les classes d'avant que dans le modèle PlayerTraitsFrameList) : le bloc reçoit une part de la
place au lieu de sa hauteur. v1 : sur chaque instance (alias PlayerTraitsFrameList) de la fiche, flex-grow-class /
flex-basis-0 -> flex-no-shrink-class (classes d'avant 27.2). Tous les modes, pas seulement Moneyball.
Menu Outils FM.bat (jeu fermé) : 124. Usage : essai_traits_fiche.py appliquer [--dry-run] | retirer [--dry-run]
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "moneyball"))
import mb_fiche as m  # noqa: E402,F401  (importe chemins / commun)
import notes_au_lieu_des_libelles as nb  # noqa: E402
import feliciter_coches as fc  # noqa: E402

MODELE = "PlayerAttributesLargeBlock"
ALIAS = "PlayerTraitsFrameList"
VERSION = 1
CLASSE = f"uipicker-essai-traits-fiche-v{VERSION}"
PREFIXE = "uipicker-essai-traits-fiche-v"
NOUVELLES = ("flex-grow-class", "flex-basis-0")      # FM 27.2
AVANT = "flex-no-shrink-class"                        # FM d'avant


def instances(t):
    return [r for r in t.walk() if (t.elem(r).get("m_TemplateAlias") or "") == ALIAS]


def appliquer():
    o = fc.ouvrir(MODELE)
    if o is None:
        return [f"{MODELE} introuvable"]
    t = o[3]
    rs = instances(t)
    if not rs:
        return [f"{MODELE} : #{ALIAS} introuvable"]
    if all(CLASSE in (t.elem(r).get("m_Classes") or []) for r in rs):
        return []
    for r in rs:
        cl = [c for c in (t.elem(r).get("m_Classes") or []) if not c.startswith(PREFIXE)]
        if any(c in NOUVELLES for c in cl):   # repère des classes retirées (pour les remettre)
            cl = [c for c in cl if c not in NOUVELLES] + [AVANT, CLASSE + "-avait-27-2"]
        t.elem(r)["m_Classes"] = cl + [CLASSE]
    fc.enregistrer(*o)
    nb.save_all()
    return [f"{MODELE} : caractéristiques à leur hauteur ({len(rs)} bloc(s), classes d'avant 27.2, v{VERSION})"]


def retirer():
    o = fc.ouvrir(MODELE)
    if o is None:
        return []
    t = o[3]
    fait = False
    for r in instances(t):
        cl = t.elem(r).get("m_Classes") or []
        if not any(c.startswith(PREFIXE) for c in cl):
            continue
        avait = any(c.endswith("-avait-27-2") for c in cl)
        cl = [c for c in cl if not c.startswith(PREFIXE)]
        if avait:
            cl = [c for c in cl if c != AVANT] + list(NOUVELLES)
        t.elem(r)["m_Classes"] = cl
        fait = True
    if not fait:
        return []
    fc.enregistrer(*o)
    nb.save_all()
    return [f"{MODELE} : caractéristiques comme FM 27.2"]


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
