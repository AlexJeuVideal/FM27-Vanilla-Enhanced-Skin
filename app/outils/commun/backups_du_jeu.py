"""Tests du 124 / 125 (UI PICKER seulement) : quel dossier backups\\ connaît l'état actuel du jeu ?

Le skin peut avoir été posé par l'app d'APP TEST Club, l'app installée (Programs\\FM27 Vanilla Enhanced Skin) ou
UI PICKER : on prend le dossier dont les *.written.sha256 correspondent au plus de fichiers du jeu (ses originaux sont
alors les bons, même après une MAJ de FM). Égalité ou aucun : APP TEST Club (comme avant).
2026-12-15 : le 124 refusait (« impossible de sauvegarder les originaux ») après un skin posé par l'app installée.
Usage : backups_du_jeu.py  -> affiche le dossier
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import chemins  # noqa: E402,F401
import sauvegarde_originaux as backup  # noqa: E402
import notes_au_lieu_des_libelles as nb  # noqa: E402

BUREAU = os.path.join(os.path.expanduser("~"), "Desktop")
CANDIDATS = [
    os.path.join(BUREAU, "APP TEST Club", "backups"),   # par défaut
    os.path.join(os.environ.get("LOCALAPPDATA", ""), "Programs", "FM27 Vanilla Enhanced Skin", "backups"),
    os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), "backups"),
]


def score(dossier):
    n = 0
    for nom in backup.FICHIERS:
        jeu = os.path.join(nb.AA, nom)
        ecrit = os.path.join(dossier, nom + ".written.sha256")
        if os.path.exists(jeu) and os.path.exists(ecrit):
            with open(ecrit, encoding="utf-8") as f:
                if f.read().strip() == backup._sha(jeu):
                    n += 1
    return n


def choisir():
    scores = [(score(d), -i, d) for i, d in enumerate(CANDIDATS) if os.path.isdir(d)]
    return max(scores)[2] if scores and max(scores)[0] > 0 else CANDIDATS[0]


if __name__ == "__main__":
    print(choisir())
