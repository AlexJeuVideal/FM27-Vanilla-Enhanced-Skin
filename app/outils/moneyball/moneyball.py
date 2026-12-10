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
import sauvegarde_originaux as backup  # noqa: E402
import notes_au_lieu_des_libelles as nb  # noqa: E402

MARKER = os.path.join(backup.BACKUP_DIR, "moneyball.actif")
# fonctions coupées par le mode (catalogue.BLOQUES_MONEYBALL) : retirées en l'appliquant
COUPEES = ("temperament_infos", "colonne_temperament")
ETAPES = (mb_fiche, mb_bulle, mb_role, mb_partout, mb_comparaison, mb_bandeau)   # mb_bandeau après mb_partout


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


def appliquer():
    couper()
    msgs = []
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
