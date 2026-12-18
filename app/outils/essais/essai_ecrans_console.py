"""ESSAI (2026-12-17) : écrans de FM Console ouverts aussi sur PC.

Les menus du haut (bundle ui-globalnavigation, objets *Subtabs) marquent chaque entrée par produit
(m_validForProductType : -1 = tous, 1 = PC, 6 = Console). Certaines entrées « 6 » ouvrent des écrans qu'aucune entrée
PC n'ouvre, alors que leur maquette est dans le jeu PC. Ce script en recopie une copie marquée PC (1) :
- Effectif > Dynamique : rapport de dynamique (Console), Principes, Tempéraments de l'effectif ;
- Recrutement > Planificateur : profondeur de l'effectif (Console) ;
- Entraînement : Planning d'entraînement, Préparation du prochain match (entrées du haut) ;
- Club / Nation : Staff (Console), juste après Staff.
Libellés = textes de FM (déjà traduits). Les entrées Console d'origine restent telles quelles.

v1 (2026-12-17) : essai. v2 (2026-12-17) : seulement Effectif > Dynamique (le reste ne marchait pas, voir PLAN).

Données touchées : SquadSubtabs, RecruitmentSubtabs, TrainingSubtabs, ClubSubtabs, NationSubtabs
(ui-globalnavigation_assets_all.bundle). SquadSubtabs est aussi écrit par essai_tactiques_jeunes (qui repart de
l'original) : ce script travaille sur l'état actuel et ne touche que ses entrées (debug_name NOM) ; au 124 il passe
après lui.

Menu Outils FM.bat (jeu fermé) : 124. Usage : appliquer [--dry-run] | retirer [--dry-run] | etat
"""
import copy
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "commun"))
import chemins  # noqa: E402,F401
import notes_au_lieu_des_libelles as nb  # noqa: E402
import sauvegarde_originaux as backup  # noqa: E402

MENU = os.path.join(nb.AA, "ui-globalnavigation_assets_all.bundle")
NOM = "UIPicker Console v2"
PC = 1
MARKER = os.path.join(backup.BACKUP_DIR, "essai_ecrans_console.actif")

# (objet, entrée Console du haut, enfants à recopier ou None = l'entrée du haut elle-même, entrée PC de destination
#  (enfants ajoutés à la fin) ou None = nouvelle entrée du haut juste après `apres`, apres)
PLAN = [
    ("SquadSubtabs", "Dynamic FMC", ("Dynamic FMC", "Principles", "Squad Mindsets"), "Dynamics", None),
]
# v1 posait aussi (vu en jeu 2026-12-17, ne marchent pas) : SquadDepthCard dans Planificateur (croix au milieu),
# Staff Console dans Club / Nation (n'ouvre rien), Planning / Préparation du match dans Entraînement (introuvables).
# Objets encore nettoyés au retrait / à la pose :
OBJETS = ("SquadSubtabs", "RecruitmentSubtabs", "TrainingSubtabs", "ClubSubtabs", "NationSubtabs")


def _nous(d):
    return (d or {}).get("debug_name", "").startswith("UIPicker Console")


def objets():
    noms = set(OBJETS)
    res = {}
    for o in nb.env_of(MENU).objects:
        if o.type.name != "MonoBehaviour":
            continue
        try:
            n = o.peek_name()
        except Exception:
            continue
        if n in noms:
            res[n] = o
    return res


def enlever(tt):
    """retire nos entrées de tt ; renvoie le nombre retiré"""
    refs = tt["references"]["RefIds"]
    nos = {r["rid"] for r in refs if _nous(r.get("data"))}
    n = len(nos)
    tt["references"]["RefIds"] = [r for r in refs if r["rid"] not in nos]
    avant = len(tt["m_submenus"])
    tt["m_submenus"] = [s for s in tt["m_submenus"] if not _nous(s)]
    n += avant - len(tt["m_submenus"])
    for s in tt["m_submenus"]:
        if s.get("ChildList"):
            s["ChildList"] = [c for c in s["ChildList"] if c["rid"] not in nos]
    return n


def ajouter(nom_obj, tt):
    msgs = []
    for obj, src, enfants, dest, apres in PLAN:
        if obj != nom_obj:
            continue
        haut = {s.get("debug_name"): s for s in tt["m_submenus"]}
        if src not in haut:
            msgs.append(f"{obj} : « {src} » introuvable, sauté")
            continue
        if enfants is None:
            if apres not in haut:
                msgs.append(f"{obj} : « {apres} » introuvable, sauté")
                continue
            e = copy.deepcopy(haut[src])
            e["debug_name"] = NOM
            e["PropertyValue"]["m_validForProductType"] = PC
            if e.get("ChildList"):
                msgs.append(f"{obj} : « {src} » a des sous-entrées, sauté")
                continue
            i = tt["m_submenus"].index(haut[apres])
            tt["m_submenus"].insert(i + 1, e)
            msgs.append(f"{obj} : « {src} » ajouté après « {apres} »")
            continue
        if dest not in haut:
            msgs.append(f"{obj} : « {dest} » introuvable, sauté")
            continue
        refs = {r["rid"]: r for r in tt["references"]["RefIds"]}
        rid = max(refs) + 1
        for c in haut[src].get("ChildList") or []:
            r = refs.get(c["rid"])
            if r is None or (r.get("data") or {}).get("debug_name") not in enfants:
                continue
            nr = copy.deepcopy(r)
            nom_src = nr["data"]["debug_name"]
            nr["rid"] = rid
            nr["data"]["debug_name"] = NOM
            nr["data"]["PropertyValue"]["m_validForProductType"] = PC
            tt["references"]["RefIds"].append(nr)
            haut[dest]["ChildList"].append({"rid": rid})
            rid += 1
            msgs.append(f"{obj} : « {nom_src} » ajouté dans « {dest} »")
    return msgs


def cmd_appliquer():
    objs = objets()
    msgs = []
    ecrit = False
    for nom_obj in OBJETS:
        o = objs.get(nom_obj)
        if o is None:
            msgs.append(f"{nom_obj} introuvable (renommé par une mise à jour ?), sauté")
            continue
        avant = o.read_typetree()
        tt = copy.deepcopy(avant)
        enlever(tt)
        msgs += ajouter(nom_obj, tt)
        if tt != avant:
            o.save_typetree(tt)
            ecrit = True
    if not ecrit:
        return [m for m in msgs if "ajouté" not in m] + ["déjà appliqué"]
    nb._dirty.add(MENU)
    nb.save_all()
    return msgs


def cmd_retirer():
    objs = objets()
    n = 0
    for o in objs.values():
        tt = o.read_typetree()
        k = enlever(tt)
        if k:
            o.save_typetree(tt)
            n += k
    if not n:
        return ["rien à retirer"]
    nb._dirty.add(MENU)
    nb.save_all()
    return [f"{n} entrée(s) retirée(s), menus remis comme avant"]


def cmd_etat():
    n = 0
    for o in objets().values():
        tt = o.read_typetree()
        n += sum(1 for r in tt["references"]["RefIds"] if _nous(r.get("data")))
        n += sum(1 for s in tt["m_submenus"] if _nous(s))
    print(f"Écrans Console : {n} entrée(s) ajoutée(s)" + (" (appliqué)" if n else " (d'origine)"))
    print("réapplication automatique après mise à jour (menu, choix 1) :", "oui" if os.path.exists(MARKER) else "non")


def main(argv):
    if "--dry-run" in argv:
        nb.DRY_RUN = True
    argv = [a for a in argv if a != "--dry-run"]
    op = argv[0] if argv else ""
    if op == "si-actif" and not os.path.exists(MARKER):
        print("Écrans Console : non activé, rien à faire")
        return
    if op in ("appliquer", "si-actif"):
        msgs = cmd_appliquer()
        for m in msgs:
            print(f"Écrans Console : {m}")
        if not nb.DRY_RUN and not any("introuvable" in m for m in msgs):
            with open(MARKER, "w", encoding="utf-8") as f:
                f.write("1")
    elif op == "retirer":
        if os.path.exists(MARKER) and not nb.DRY_RUN:
            os.remove(MARKER)
        for m in cmd_retirer():
            print(f"Écrans Console : {m}")
    elif op == "etat":
        cmd_etat()
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
