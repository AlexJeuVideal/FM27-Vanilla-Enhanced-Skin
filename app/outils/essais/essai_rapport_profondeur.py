"""ESSAI (2026-12-17) : page d'un club / d'une sélection > Rapport d'équipe ▾ : entrée « Profondeur de l'effectif ».

Le rapport d'équipe (modèle TeamReportSite) a 6 onglets : Vue d'ensemble, Analyse de la formation, Analyse des buts,
Coups de pied arrêtés, Analyse de l'équipe, Profondeur de l'effectif (SquadDepth-Content, visible seulement avec un
rapport demandé : TeamRequestingReport.HasTeamReport, comme Coups de pied arrêtés). L'écran TeamReportSquadDepth
(ui-panelids) existe, mais aucun menu ne l'ouvre : les menus des pages (ClubEntitySubtabs, NationalTeamEntitySubtabs,
bundle gamemodules_assets_gameworld) s'arrêtent à « Team Analysis » (selectedTabIndex const.Four). Ce script recopie
cette entrée juste après, vers TeamReportSquadDepth, onglet const.Five, texte = titre de l'écran (39791).

v1 (2026-12-17) : essai.

Données touchées (seul propriétaire ; appliquer repart toujours de l'original sauvegardé) : ClubEntitySubtabs et
NationalTeamEntitySubtabs (gamemodules_assets_gameworld.bundle).

Menu Outils FM.bat (jeu fermé) : 124. Usage : appliquer [--dry-run] | retirer [--dry-run] | etat
"""
import copy
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "commun"))
import chemins  # noqa: E402,F401
import notes_au_lieu_des_libelles as nb  # noqa: E402
import sauvegarde_originaux as backup  # noqa: E402

import UnityPy  # noqa: E402

MENU = os.path.join(nb.AA, "gamemodules_assets_gameworld.bundle")
DONNEES = ("ClubEntitySubtabs", "NationalTeamEntitySubtabs")
SOURCE = "c96dcfb35ffe9974ea5215f25cd54dc3"   # écran TeamReportTeamAnalysis (entrée recopiée)
CIBLE = "73c92a4a9a1881640b63843a7ec91d50"    # écran TeamReportSquadDepth
CIBLE_UID = 1222066432                         # son m_id (ui-panelids)
TEXTE = 39791                                  # son titre
ONGLET = "const.Five"                          # 6e onglet de TeamReportSite (SquadDepth-Content)
NOM = "UIPicker Squad Depth v1"
MARKER = os.path.join(backup.BACKUP_DIR, "essai_rapport_profondeur.actif")


def objets():
    out = {}
    for o in nb.env_of(MENU).objects:
        if o.type.name != "MonoBehaviour":
            continue
        try:
            n = o.peek_name()
        except Exception:
            continue
        if n in DONNEES:
            out[n] = o
    return out


def originaux():
    p = backup.backup_path(MENU)
    if not os.path.exists(p):
        return {}
    return {o.path_id: o for o in UnityPy.load(p).objects if o.type.name == "MonoBehaviour"}


def nos_entrees(tt):
    return [r for r in tt["references"]["RefIds"] if (r.get("data") or {}).get("debug_name", "").startswith("UIPicker")]


def ajouter(tt):
    """ajoute l'entrée dans tt (typetree d'origine) ; renvoie (n ajoutées, erreur)"""
    refs = {r["rid"]: r for r in tt["references"]["RefIds"]}
    rid = max(refs) + 1
    n = 0
    for s in tt.get("m_submenus") or []:
        enfants = s.get("ChildList") or []
        for i, c in enumerate(enfants):
            r = refs.get(c["rid"])
            pv = ((r or {}).get("data") or {}).get("PropertyValue") or {}
            if pv.get("m_panelIDRef", {}).get("m_AssetGUID") != SOURCE:
                continue
            if any(((refs.get(x["rid"]) or {}).get("data") or {}).get("PropertyValue", {}).get("m_panelIDRef", {})
                   .get("m_AssetGUID") == CIBLE for x in enfants):
                return 0, f"« {s['debug_name']} » a déjà la Profondeur de l'effectif"
            nr = copy.deepcopy(r)
            nr["rid"] = rid
            d = nr["data"]
            d["debug_name"] = NOM
            p = d["PropertyValue"]
            p["m_displayValue"]["GameID"] = TEXTE
            p["m_panelIDRef"]["m_AssetGUID"] = CIBLE
            p["m_openEvent"]["m_panelReference"]["asset"]["m_AssetGUID"] = CIBLE
            p["m_panelUID"] = CIBLE_UID
            onglet = [a for a in p["m_openEvent"]["m_argumentBindings"] if a["name"].lower() == "selectedtabindex"]
            if len(onglet) != 1:
                return 0, "argument selectedTabIndex introuvable"
            onglet[0]["path"]["m_path"] = ONGLET
            tt["references"]["RefIds"].append(nr)
            enfants.insert(i + 1, {"rid": rid})
            rid += 1
            n += 1
            break
    if not n:
        return 0, "entrée « Team Analysis » introuvable"
    return n, None


def cmd_appliquer():
    objs = objets()
    origs = originaux()
    if not origs:
        return ["pas d'original sauvegardé, rien enregistré (introuvable)"]
    msgs, a_ecrire = [], []
    for nom in DONNEES:
        o = objs.get(nom)
        if o is None or o.path_id not in origs:
            return [f"{nom} introuvable (renommé par une mise à jour ?), rien enregistré"]
        tt = origs[o.path_id].read_typetree()
        n, err = ajouter(tt)
        if err:
            return [f"{nom} : {err}, rien enregistré (introuvable)"]
        if o.read_typetree() != tt:
            a_ecrire.append((o, tt))
        msgs.append(f"{nom} : Profondeur de l'effectif ajoutée ({n} menu)")
    if not a_ecrire:
        return ["déjà appliqué"]
    for o, tt in a_ecrire:
        o.save_typetree(tt)
    nb._dirty.add(MENU)
    nb.save_all()
    return msgs


def cmd_retirer():
    objs = objets()
    origs = originaux()
    a_remettre = [o for o in objs.values() if nos_entrees(o.read_typetree())]
    if not a_remettre:
        return ["rien à retirer"]
    if not origs:
        return ["pas de sauvegarde d'origine, rien fait (vérification des fichiers Steam)"]
    for o in a_remettre:
        o.save_typetree(origs[o.path_id].read_typetree())
    nb._dirty.add(MENU)
    nb.save_all()
    return [f"{', '.join(o.peek_name() for o in a_remettre)} remis d'origine"]


def cmd_etat():
    for nom, o in objets().items():
        n = len(nos_entrees(o.read_typetree()))
        print(f"{nom} : {n} entrée(s) ajoutée(s)" + (" (appliqué)" if n else " (d'origine)"))


def main(argv):
    if "--dry-run" in argv:
        nb.DRY_RUN = True
    argv = [a for a in argv if a != "--dry-run"]
    op = argv[0] if argv else ""
    if op == "appliquer":
        msgs = cmd_appliquer()
        for m in msgs:
            print(f"Profondeur de l'effectif (rapport d'équipe) : {m}")
        if not nb.DRY_RUN and not any("introuvable" in m or "rien enregistré" in m for m in msgs):
            with open(MARKER, "w", encoding="utf-8") as f:
                f.write("1")
    elif op == "retirer":
        if os.path.exists(MARKER) and not nb.DRY_RUN:
            os.remove(MARKER)
        for m in cmd_retirer():
            print(f"Profondeur de l'effectif (rapport d'équipe) : {m}")
    elif op == "etat":
        cmd_etat()
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
