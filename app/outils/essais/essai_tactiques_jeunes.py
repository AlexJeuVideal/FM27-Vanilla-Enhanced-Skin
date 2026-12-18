"""ESSAI (2026-12-17) : Effectif, entrée « Tactiques » dans le menu de chaque équipe de jeunes / réserve (Nantes 2,
U19...), comme celle de l'équipe première.

Le menu Effectif n'est pas fabriqué par le code : il est décrit dans les données SquadSubtabs (bundle
ui-globalnavigation). L'équipe première a une entrée « Tactics » (écran tactique, team = human.Team, tactic =
human.team.Tactic) ; les menus « Youth Team 1 / 2 / 3 » n'en ont pas. Ce script recopie l'entrée de l'équipe
première dans chacun, juste après la 1re entrée (Effectif de l'équipe), avec l'équipe de ce menu (celle que passe
son entrée « Squad ») et la même condition d'affichage (équipe existante). Libellé = texte de FM (déjà traduit).

v1 (2026-12-17) : essai.

Données touchées (seul propriétaire ; appliquer repart toujours de l'original sauvegardé) :
- SquadSubtabs (ui-globalnavigation_assets_all.bundle). Même bundle que kinito_calendrier_rencontres (PortalSubtabs,
  autre objet : aucun ne touche l'objet de l'autre).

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

MENU = os.path.join(nb.AA, "ui-globalnavigation_assets_all.bundle")
DONNEES = "SquadSubtabs"
PREMIERE = "First Team"              # entrée de l'équipe première (debug_name)
SOURCE = "Tactics"                   # son entrée « Tactiques »
JEUNES = ("Youth Team 1", "Youth Team 2", "Youth Team 3")
EQUIPE_ADULTE = "human.team"         # chemin de l'équipe première dans l'entrée recopiée (casse ignorée)
NOM = "UIPicker Tactics v1"          # debug_name de nos entrées (repère)
MARKER = os.path.join(backup.BACKUP_DIR, "essai_tactiques_jeunes.actif")


def objet_menu():
    for o in nb.env_of(MENU).objects:
        if o.type.name != "MonoBehaviour":
            continue
        try:
            if o.peek_name() == DONNEES:
                return o
        except Exception:
            continue
    return None


def original(obj):
    p = backup.backup_path(MENU)
    if not os.path.exists(p):
        return None
    o = next((x for x in UnityPy.load(p).objects if x.path_id == obj.path_id), None)
    return o.read_typetree() if o is not None else None


def _refs(tt):
    return {r["rid"]: r for r in tt["references"]["RefIds"]}


def _enfants(tt, entree):
    refs = _refs(tt)
    return [refs[c["rid"]]["data"] for c in entree.get("ChildList") or [] if c["rid"] in refs]


def nos_entrees(tt):
    return [r for r in tt["references"]["RefIds"] if (r.get("data") or {}).get("debug_name", "").startswith("UIPicker")]


def _equipe(entree):
    """chemin de l'équipe passée par l'action d'une entrée (argument « team »)"""
    for a in entree["PropertyValue"]["m_openEvent"].get("m_argumentBindings") or []:
        if a.get("name", "").lower() == "team":
            return a["path"]["m_path"]
    return None


def _rechemin(p, equipe):
    """human.Team / human.team.X -> <equipe> / <equipe>.X"""
    if p.lower() == EQUIPE_ADULTE:
        return equipe
    if p.lower().startswith(EQUIPE_ADULTE + "."):
        return equipe + p[len(EQUIPE_ADULTE):]
    return p


def ajouter(tt):
    """ajoute nos entrées dans tt (typetree d'origine) ; renvoie (messages, erreur)"""
    entrees = {s.get("debug_name"): s for s in tt.get("m_submenus") or []}
    if PREMIERE not in entrees:
        return [], f"entrée « {PREMIERE} » introuvable"
    src = next((c for c in _enfants(tt, entrees[PREMIERE]) if c.get("debug_name") == SOURCE), None)
    if src is None:
        return [], f"« {SOURCE} » introuvable dans « {PREMIERE} »"
    src_ref = next(r for r in tt["references"]["RefIds"] if r.get("data") is src)
    rid = max(r["rid"] for r in tt["references"]["RefIds"]) + 1
    msgs = []
    for nom in JEUNES:
        e = entrees.get(nom)
        if e is None:
            msgs.append(f"« {nom} » introuvable, sauté")
            continue
        enfants = _enfants(tt, e)
        if any(c.get("debug_name") == SOURCE for c in enfants):
            msgs.append(f"« {nom} » a déjà une entrée « {SOURCE} », sauté")
            continue
        modele = enfants[0] if enfants else e
        equipe = _equipe(modele)
        if not equipe:
            msgs.append(f"« {nom} » : équipe introuvable, sauté")
            continue
        r = copy.deepcopy(src_ref)
        r["rid"] = rid
        d = r["data"]
        d["debug_name"] = NOM
        pv = d["PropertyValue"]
        for a in pv["m_openEvent"]["m_argumentBindings"]:
            a["path"]["m_path"] = _rechemin(a["path"]["m_path"], equipe)
        pv["m_objectUniqueIDBindingPath"]["m_path"] = equipe + ".UniqueId"
        pv["m_conditionGates"] = copy.deepcopy(modele["PropertyValue"].get("m_conditionGates") or [])
        tt["references"]["RefIds"].append(r)
        e["ChildList"].insert(1 if e["ChildList"] else 0, {"rid": rid})
        rid += 1
        msgs.append(f"« {nom} » : Tactiques ajouté (équipe {equipe})")
    return msgs, None


def cmd_appliquer():
    obj = objet_menu()
    if obj is None:
        return [f"données {DONNEES} introuvables (renommées par une mise à jour ?), rien enregistré"]
    tt = original(obj)
    if tt is None:
        return [f"{DONNEES} : pas d'original sauvegardé, rien enregistré"]
    msgs, err = ajouter(tt)
    if err:
        return [f"{err} : rien enregistré (introuvable)"]
    if obj.read_typetree() == tt:
        return ["déjà appliqué"]
    obj.save_typetree(tt)
    nb._dirty.add(MENU)
    nb.save_all()
    return msgs


def cmd_retirer():
    obj = objet_menu()
    if obj is None or not nos_entrees(obj.read_typetree()):
        return ["rien à retirer"]
    orig = original(obj)
    if orig is None:
        return [f"{DONNEES} : pas de sauvegarde d'origine, rien fait (vérification des fichiers Steam)"]
    obj.save_typetree(orig)
    nb._dirty.add(MENU)
    nb.save_all()
    return [f"{DONNEES} remis d'origine (plus de Tactiques dans les menus des équipes de jeunes)"]


def cmd_etat():
    obj = objet_menu()
    if obj is None:
        print(f"{DONNEES} : introuvable")
    else:
        n = len(nos_entrees(obj.read_typetree()))
        print(f"{DONNEES} : {n} entrée(s) Tactiques ajoutée(s)" + (" (appliqué)" if n else " (d'origine)"))
    print("réapplication automatique après mise à jour (menu, choix 1) :", "oui" if os.path.exists(MARKER) else "non")


def main(argv):
    if "--dry-run" in argv:
        nb.DRY_RUN = True
    argv = [a for a in argv if a != "--dry-run"]
    op = argv[0] if argv else ""
    if op == "si-actif" and not os.path.exists(MARKER):
        print("Tactiques des équipes de jeunes : non activé, rien à faire")
        return
    if op in ("appliquer", "si-actif"):
        msgs = cmd_appliquer()
        for m in msgs:
            print(f"Tactiques des équipes de jeunes : {m}")
        if not nb.DRY_RUN and not any("introuvable" in m or "rien enregistré" in m for m in msgs):
            with open(MARKER, "w", encoding="utf-8") as f:
                f.write("1")
    elif op == "retirer":
        if os.path.exists(MARKER) and not nb.DRY_RUN:
            os.remove(MARKER)
        for m in cmd_retirer():
            print(f"Tactiques des équipes de jeunes : {m}")
    elif op == "etat":
        cmd_etat()
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
