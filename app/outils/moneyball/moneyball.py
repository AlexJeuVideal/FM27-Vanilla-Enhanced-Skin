"""Mode Moneyball : les stats /90 du joueur (pizza par poste, liste Stats /90) au lieu des attributs, partout.

Le joueur (2026-12-10) : mode à part, « le skin n'est plus modulaire, il n'a QUE ce mode » ; passe par-dessus les
autres affichages (fiche joueur, infobulle) ; coupe le tempérament (fiche, infobulle, colonne) et tout ce qui va avec.
Posé en dernier (fin d'ORDRE_SKIN). Scripts : mb_fiche (fiche), mb_bulle (infobulle), mb_role (rôle), mb_partout
(rapports, comparaison d'effectif, entraînement individuel...), mb_comparaison (comparaison de joueurs), bandeau (rapport
du recruteur : bandeau, colonnes).
Usage (jeu fermé) : appliquer [--dry-run] | retirer [--dry-run] | etat | si-actif
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mb_fiche  # noqa: E402  (importe chemins / commun)
import mb_bulle  # noqa: E402
import mb_role  # noqa: E402
import mb_partout  # noqa: E402
import mb_comparaison  # noqa: E402
import mb_bandeau  # noqa: E402
import mb_grille  # noqa: E402
import sauvegarde_originaux as backup  # noqa: E402
import notes_au_lieu_des_libelles as nb  # noqa: E402

MARKER = os.path.join(backup.BACKUP_DIR, "moneyball.actif")
# fonctions coupées par le mode (catalogue.BLOQUES_MONEYBALL) : retirées en l'appliquant
COUPEES = ("temperament_infos", "colonne_temperament", "fiche_stats90",
           "kinito_entete_large")   # 2026-12-12 : sa bande Large a un polygone ; la fiche du skin de base à la place
# 2026-12-12 (le joueur : « la fiche joueur doit toujours être la même ») : en mode Moneyball, options de la fiche =
# options.FICHE_BASE (en-tête gomez : Progression + Efficacité tactique, jamais le polygone) ; ces scripts qui les
# lisent sont refaits en entrant / sortant du mode quand une valeur change
REFAITES = ("entete_fiche", "fiche_joueur_plus")
# mb_bandeau après mb_partout ; mb_grille (2026-12-12) : grille de la fiche imposée (une tuile par place, pas de ⌄,
# PlayerReport non personnalisable : une disposition gardée par FM ne passe plus devant), après fiche_ordre_tuiles
ETAPES = (mb_fiche, mb_bulle, mb_role, mb_partout, mb_comparaison, mb_bandeau, mb_grille)


def couper():
    """tempérament (fiche, infobulle, colonne) retiré s'il était posé"""
    import lancer
    for nom in COUPEES:
        if lancer.actif(nom):
            if nb.DRY_RUN:
                print(f"{nom} serait retirée (coupée en mode Moneyball)")
            else:
                lancer.lancer(nom, "retirer")


REGLAGES = {k: v for k, v in vars(mb_fiche).items() if k.isupper() and isinstance(v, (int, float, str, type(None)))}


def remettre():
    """réglages de mb_fiche remis (mb_bulle / mb_partout / mb_comparaison les changent : chaque étape repart de ceux
    d'origine, comme quand chacune tournait seule)"""
    vars(mb_fiche).update(REGLAGES)


def options_fiche(avec):
    """valeurs des options de la fiche avec / sans le mode Moneyball"""
    import options
    garde = os.environ.get("UIPICKER_MONEYBALL")
    os.environ["UIPICKER_MONEYBALL"] = "1" if avec else "0"
    try:
        return {n: options.get(n) for n in options.FICHE_BASE}
    finally:
        if garde is None:
            del os.environ["UIPICKER_MONEYBALL"]
        else:
            os.environ["UIPICKER_MONEYBALL"] = garde


def refaire_fiche(avec):
    """scripts de la fiche refaits avec les options du mode (avec = True) ou celles du joueur, si elles diffèrent"""
    import lancer
    if options_fiche(True) == options_fiche(False):
        return []
    os.environ["UIPICKER_MONEYBALL"] = "1" if avec else "0"   # hérité par les scripts relancés
    try:
        for nom in REFAITES:
            if lancer.actif(nom):
                lancer.lancer(nom, "si-actif", *(["--dry-run"] if nb.DRY_RUN else []))
    finally:
        del os.environ["UIPICKER_MONEYBALL"]
    return ["fiche refaite avec les options " + ("du mode (fiche du skin de base)" if avec else "du joueur")]


def appliquer():
    couper()
    msgs = refaire_fiche(True)
    for e in ETAPES:
        remettre()
        msgs += e.appliquer()
    remettre()
    msgs += mb_bulle.grille(False)   # grille de l'infobulle (ui-tileslayouts) : attributs plus hauts
    if not nb.DRY_RUN:
        with open(MARKER, "w", encoding="utf-8") as f:
            json.dump({"actif": True}, f)
    return msgs


def retirer():
    msgs = []
    for e in reversed(ETAPES):
        remettre()
        msgs += e.retirer()
    remettre()
    msgs += mb_bulle.grille(True)
    if not nb.DRY_RUN and os.path.exists(MARKER):
        os.remove(MARKER)
    msgs += refaire_fiche(False)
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
        print("mode Moneyball :", "activé" if os.path.exists(MARKER) else "coupé")
    elif op == "si-actif":
        if os.path.exists(MARKER):
            print("\n".join(appliquer()) or "rien à faire")
        else:
            print("mode Moneyball coupé : rien à faire")
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
