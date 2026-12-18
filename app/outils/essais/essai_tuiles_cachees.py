"""ESSAI (2026-12-17) : tuiles finies de FM qu'aucun écran ne propose, ajoutées aux choix ⌄ de leur écran.

Relevé du 2026-12-17 (ui-tileslayouts) : descriptions de tuiles complètes (titre, maquettes présentes) citées par
aucune liste de choix (GridElementSet) ni aucune grille, et dont l'ID n'est repris nulle part. Le menu ⌄ d'une grille
est rempli par le code du jeu depuis la liste de choix de l'écran : la tuile y est ajoutée (PPtr en fin de liste).
- Page d'une compétition (CompetitionSiteTileSet) : Moyenne de points (CompetitionSiteAveragePoints, titre 28118),
  Liste des blessés (CompetitionSiteStatsInjuryList, 28122).
- Portail (PortalTileSet, qui a « Competitions » de l'équipe première) : compétitions de la 2e et de la 3e équipe
  (Competitions2ndTeam / Competitions3rdTeam, 24516).
- Effectif (SquadTileSet, SquadTileSetNoYouthCandidates) : développement des jeunes, réserve seule
  (YouthDevelopmentSimplified, 20816).

v1 (2026-12-17) : essai.

Données touchées (aucune autre fonction ne les écrit ; appliquer repart toujours de l'original sauvegardé) : les 4
listes ci-dessus (ui-tileslayouts_assets_all.bundle).

Menu Outils FM.bat (jeu fermé) : 124. Usage : appliquer [--dry-run] | retirer [--dry-run] | etat
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "commun"))
import chemins  # noqa: E402,F401
import notes_au_lieu_des_libelles as nb  # noqa: E402
import sauvegarde_originaux as backup  # noqa: E402

import UnityPy  # noqa: E402

BUNDLE = os.path.join(nb.AA, "ui-tileslayouts_assets_all.bundle")
# liste de choix -> tuiles ajoutées (noms des descriptions)
AJOUTS = {
    "CompetitionSiteTileSet": ["CompetitionSiteAveragePointsTileDescription",
                               "CompetitionSiteStatsInjuryListTileDescription"],
    "PortalTileSet": ["Competitions2ndTeamTileDescription", "Competitions3rdTeamTileDescription"],
    "SquadTileSet": ["SquadYouthDevelopmentReservesOnlyTileDescription"],
    "SquadTileSetNoYouthCandidates": ["SquadYouthDevelopmentReservesOnlyTileDescription"],
}
MARKER = os.path.join(backup.BACKUP_DIR, "essai_tuiles_cachees.actif")


def _nom(o):
    try:
        return o.peek_name()
    except Exception:
        return None


def objets():
    """(listes de choix voulues par nom, path_id des descriptions voulues par nom)"""
    voulues = {d for v in AJOUTS.values() for d in v}
    listes, descs = {}, {}
    for o in nb.env_of(BUNDLE).objects:
        if o.type.name != "MonoBehaviour":
            continue
        n = _nom(o)
        if n in AJOUTS:
            listes[n] = o
        elif n in voulues:
            descs.setdefault(n, []).append(o.path_id)
    return listes, descs


def originaux():
    p = backup.backup_path(BUNDLE)
    if not os.path.exists(p):
        return {}
    return {o.path_id: o for o in UnityPy.load(p).objects if o.type.name == "MonoBehaviour"}


def cmd_appliquer():
    listes, descs = objets()
    for d in {d for v in AJOUTS.values() for d in v}:
        if len(descs.get(d, [])) != 1:
            return [f"tuile {d} : {len(descs.get(d, []))} trouvée(s) au lieu d'une, rien enregistré (introuvable)"]
    origs = originaux()
    if not origs:
        return ["pas d'original sauvegardé, rien enregistré (introuvable)"]
    msgs, a_ecrire = [], []
    for liste, tuiles in AJOUTS.items():
        o = listes.get(liste)
        if o is None or o.path_id not in origs:
            return [f"liste {liste} introuvable (renommée par une mise à jour ?), rien enregistré"]
        tt = origs[o.path_id].read_typetree()
        deja = {p["m_PathID"] for p in tt["m_gridElementDescriptions"] if p.get("m_FileID", 0) == 0}
        ajout = [t for t in tuiles if descs[t][0] not in deja]
        for t in ajout:
            tt["m_gridElementDescriptions"].append({"m_FileID": 0, "m_PathID": descs[t][0]})
        if o.read_typetree() != tt:
            a_ecrire.append((o, tt))
        msgs.append(f"{liste} : + {', '.join(t.replace('TileDescription', '') for t in ajout) or 'rien (déjà là)'}")
    if not a_ecrire:
        return ["déjà appliqué"]
    for o, tt in a_ecrire:
        o.save_typetree(tt)
    nb._dirty.add(BUNDLE)
    nb.save_all()
    return msgs


def _modifiees():
    listes, _ = objets()
    origs = originaux()
    return [o for o in listes.values() if o.path_id in origs
            and o.read_typetree()["m_gridElementDescriptions"] != origs[o.path_id].read_typetree()["m_gridElementDescriptions"]], origs


def cmd_retirer():
    a_remettre, origs = _modifiees()
    if not a_remettre:
        return ["rien à retirer"]
    for o in a_remettre:
        o.save_typetree(origs[o.path_id].read_typetree())
    nb._dirty.add(BUNDLE)
    nb.save_all()
    return [f"{', '.join(_nom(o) for o in a_remettre)} remis d'origine"]


def cmd_etat():
    mod, _ = _modifiees()
    print(f"listes de choix modifiées : {len(mod)} / {len(AJOUTS)}" + (" (appliqué)" if mod else " (d'origine)"))


def main(argv):
    if "--dry-run" in argv:
        nb.DRY_RUN = True
    argv = [a for a in argv if a != "--dry-run"]
    op = argv[0] if argv else ""
    if op == "appliquer":
        msgs = cmd_appliquer()
        for m in msgs:
            print(f"Tuiles cachées : {m}")
        if not nb.DRY_RUN and not any("introuvable" in m or "rien enregistré" in m for m in msgs):
            with open(MARKER, "w", encoding="utf-8") as f:
                f.write("1")
    elif op == "retirer":
        if os.path.exists(MARKER) and not nb.DRY_RUN:
            os.remove(MARKER)
        for m in cmd_retirer():
            print(f"Tuiles cachées : {m}")
    elif op == "etat":
        cmd_etat()
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
