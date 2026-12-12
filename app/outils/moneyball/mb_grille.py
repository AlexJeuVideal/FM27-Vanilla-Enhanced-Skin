"""Mode Moneyball : grille de la fiche joueur (Vue d'ensemble) imposée, plus de tuile au choix (2026-12-12, le joueur :
« la fiche joueur doit TOUJOURS être la même, pas au choix des joueurs » ; un testeur gardait le polygone de FM).

Où : ui-tileslayouts, compositions de PlayerReportOverviewCompositionSet (Standard = Moyen, Small = Petit, Large et
Large-FMC = Grand, Phone_Landscape) ; grille de l'écran = ScalableBindableGridLayoutElement du modèle PlayerReport
(bundle des modèles du jeu), qui pointe sur cet ensemble.
1. Chaque place garde SEULEMENT les tuiles posées par le skin : ses descriptions jusqu'à la 1re sans règle de
   visibilité (m_gridElementVisiblityFunctions de PlayerReport ; les tuiles à règle, ex. Éligibilité / Blessures /
   Prêt / Agent selon le joueur, restent devant comme les a posées fiche_ordre_tuiles) ; les autres (choix du ⌄)
   retirées, configs avec.
2. TYPE_BLOC : configs en Type 1 (« bloc », pas de ⌄ ni proposées aux autres places ; technique.md § Grilles).
3. Grille de la fiche non personnalisable : IsCustomisable 0 + drapeau 1 (« écrit dans l'UXML », comme FM le fait pour
   FMMenu, les cartes du portail...). Sans le drapeau (FM d'origine) = valeur par défaut = personnalisable.
4. CHANGER_VERSION : m_compositionVersion = REPERE (FM : 1). FM compare la version d'une disposition gardée
   (CustomGridCompositions\\<composition>) à celle du jeu (CompositionVersion / CurrentCompositionVersion) : une
   disposition d'une autre version ne devrait plus passer devant. Sert aussi de repère (déjà appliqué / quelle version).
Les fichiers du joueur (LocalLow\\...\\CustomGridCompositions) ne sont jamais touchés.

À lancer APRÈS fiche_ordre_tuiles (écrit ces compositions) et tuile_blessures (règles de PlayerReport) : part de
l'état laissé par le skin. Retrait : état d'avant rendu (gardé dans BACKUP_DIR\\mb_grille.json ; à blanc : en mémoire) ;
sans lui (bundles changés entre-temps), compositions de FM remises + message (relancer fiche_ordre_tuiles).
v1 (2026-12-12) : première version.
Usage (jeu fermé) : mb_grille.py appliquer [--dry-run] | retirer [--dry-run] | etat
"""
import copy
import json
import os
import sys

import UnityPy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mb_fiche  # noqa: E402,F401  (importe chemins / commun)
import notes_au_lieu_des_libelles as nb  # noqa: E402
import sauvegarde_originaux as backup  # noqa: E402

VERSION = 1
REPERE = 100 + VERSION          # m_compositionVersion posé (100-199 = mb_grille, FM : 1)
CHANGER_VERSION = True          # périme les dispositions gardées par FM (et sert de repère)
TYPE_BLOC = True                # places en « bloc » (Type 1) : pas de ⌄
NON_PERSONNALISABLE = True      # IsCustomisable 0 sur la grille de PlayerReport
TUILES = os.path.join(nb.AA, "ui-tileslayouts_assets_all.bundle")
ENSEMBLE = "PlayerReportOverviewCompositionSet"
ECRAN = "PlayerReport"
ETAT = os.path.join(backup.BACKUP_DIR, "mb_grille.json")
CHAMPS = ("m_configDescriptions", "m_gridElementConfigs")

_env = None      # bundle des tuiles gardé en mémoire (essai à blanc : appliquer puis retirer dans le même passage)
_avant = None    # état d'avant (compositions), même rôle
_ecrits = {}     # path_id -> typetree déjà réécrit (read_typetree rend celui d'avant save_typetree, voir nb._ecrits)


def env_tuiles():
    global _env
    if _env is None:
        _env = UnityPy.load(TUILES)
    return _env


def lire_avant():
    global _avant
    if _avant is None:
        try:
            with open(ETAT, encoding="utf-8") as f:
                _avant = json.load(f)
        except (OSError, ValueError):
            _avant = {}
    return _avant


def ecrire_avant():
    if nb.DRY_RUN:
        return
    if _avant:
        with open(ETAT, "w", encoding="utf-8") as f:
            json.dump(_avant, f)
    elif os.path.exists(ETAT):
        os.remove(ETAT)


def objets(env):
    return {o.path_id: o for o in env.objects if o.type.name == "MonoBehaviour"}


def ensemble(env):
    """(path_id de l'ensemble, {nom: (objet, typetree)} de ses compositions) ; (None, {}) si introuvable"""
    objs = objets(env)
    for pid, o in objs.items():
        try:
            if o.peek_name() != ENSEMBLE:
                continue
        except Exception:
            continue
        out = {}
        for e in o.read_typetree().get("m_gridBreakpointCompositionData", {}).get("m_values", []):
            for r in e["m_value"]:
                if r["m_FileID"] == 0 and r["m_PathID"] in objs:
                    deja = _ecrits.get(r["m_PathID"]) if env is _env else None
                    tt = copy.deepcopy(deja) if deja is not None else objs[r["m_PathID"]].read_typetree()
                    out[tt["m_Name"]] = (objs[r["m_PathID"]], tt)
        return pid, out
    return None, {}


def ids_descriptions(env):
    """{path_id: <ID>} des descriptions de tuiles du bundle"""
    out = {}
    for pid, o in objets(env).items():
        try:
            tt = o.read_typetree()
        except Exception:
            continue
        if "<ID>k__BackingField" in tt:
            out[pid] = tt["<ID>k__BackingField"]
    return out


def grille_ecran(tt, pid_ensemble):
    """données (dict) de la grille de PlayerReport qui pointe sur l'ensemble de la Vue d'ensemble ; None sinon"""
    for r in (tt or {}).get("references", {}).get("RefIds", []):
        d = r.get("data") or {}
        b = d.get("Bindings")
        if isinstance(b, dict) and (b.get("m_gridCompositionSet") or {}).get("m_PathID") == pid_ensemble \
                and "IsCustomisable" in d:
            return d
    return None


def avec_regle(d):
    """ID des tuiles qui ont une vraie règle de visibilité dans la grille de l'écran (FM : fonction vide = toujours
    visible, tuile_blessures.etat_esprit_hors_club)"""
    out = set()

    def walk(x):
        if isinstance(x, dict):
            v = x.get("m_gridElementVisiblityFunctions")
            if isinstance(v, list):
                out.update(e.get("m_itemA") for e in v if isinstance(e, dict)
                           and ((e.get("m_itemB") or {}).get("m_target") or {}).get("m_guid"))
            for y in x.values():
                walk(y)
        elif isinstance(x, list):
            for y in x:
                walk(y)
    walk(d)
    return out


def imposer(c, ids, regles):
    """place c (modifiée) : descriptions jusqu'à la 1re sans règle, configs de celles-là, Type 1 ; texte du choix"""
    garde = []
    for d in c["m_configDescriptions"]:
        garde.append(dict(d))
        cle = ids.get(d["m_PathID"]) if d.get("m_FileID", 0) == 0 else None
        if cle not in regles:     # sans règle (ou description d'un autre fichier) : toujours affichée -> fin
            break
    confs = [copy.deepcopy(g) for g in c["m_gridElementConfigs"] if g["Description"] in garde]
    if TYPE_BLOC:
        for g in confs:
            g["Type"] = 1
    c["m_configDescriptions"], c["m_gridElementConfigs"] = garde, confs
    return "/".join(ids.get(d["m_PathID"], "?") for d in garde)


def marquee(tt):
    return 100 <= tt.get("m_compositionVersion", 0) < 200


def rendre(tt, pre):
    """remet une composition dans l'état d'avant (pre = {"version", "places": {id: {champs}}})"""
    tt["m_compositionVersion"] = pre["version"]
    for c in tt["m_gridComponents"]:
        p = pre["places"].get(c["m_elementID"])
        if p is not None:
            for k in CHAMPS:
                c[k] = copy.deepcopy(p[k])


def origine_fm():
    src = backup.backup_path(TUILES)
    return ensemble(UnityPy.load(src if os.path.exists(src) else TUILES))[1]


def fm_comme_avant(nom, orig):
    """état d'avant de secours : la composition de FM (sauvegarde)"""
    if nom not in orig:
        return None
    tt = orig[nom][1]
    return {"version": tt["m_compositionVersion"],
            "places": {c["m_elementID"]: {k: copy.deepcopy(c[k]) for k in CHAMPS} for c in tt["m_gridComponents"]}}


def ecrire_tuiles(env, msgs):
    global _env
    data = env.file.save(packer="original")
    if nb.DRY_RUN:
        msgs.append(f"(essai à blanc : rien écrit, {os.path.basename(TUILES)} ferait {len(data) / 1e6:.2f} Mo)")
    else:
        backup.write_bundle(TUILES, data)
        _env = None   # relu du disque au prochain passage (un autre script peut écrire ce bundle entre-temps)
        _ecrits.clear()


def ecran(retirer_, pid_ensemble):
    """IsCustomisable de la grille de PlayerReport (bundle des modèles) ; messages"""
    bundle, obj, tt = nb.find_vta(ECRAN)
    d = grille_ecran(tt, pid_ensemble)
    if d is None:
        return [f"{ECRAN} : grille de la Vue d'ensemble introuvable (le jeu a changé ?), laissée personnalisable"]
    if retirer_ or not NON_PERSONNALISABLE:
        src = backup.backup_path(bundle)
        o_src = next((o for o in UnityPy.load(src if os.path.exists(src) else bundle).objects
                      if o.type.name == "MonoBehaviour" and o.path_id == obj.path_id), None)
        d_o = grille_ecran(o_src.read_typetree(), pid_ensemble) if o_src is not None else None
        voulu = (d_o or {}).get("IsCustomisable", 0), (d_o or {}).get("IsCustomisable_UxmlAttributeFlags", 0)
    else:
        voulu = 0, 1
    if (d["IsCustomisable"], d.get("IsCustomisable_UxmlAttributeFlags", 0)) == voulu:
        return []
    d["IsCustomisable"], d["IsCustomisable_UxmlAttributeFlags"] = voulu
    obj.save_typetree(tt)
    nb._ecrits[(bundle, obj.path_id)] = tt
    nb._dirty.add(bundle)
    nb.save_all()
    return [f"{ECRAN} : grille de la fiche " + ("personnalisable (d'origine)" if voulu[1] == 0 else
                                                "non personnalisable (IsCustomisable 0)")]


def regles_ecran(pid_ensemble):
    _, _, tt = nb.find_vta(ECRAN)
    d = grille_ecran(tt, pid_ensemble)
    return avec_regle(d) if d is not None else None


def appliquer():
    env = env_tuiles()
    pid, comps = ensemble(env)
    if not comps:
        return [f"{ENSEMBLE} introuvable (renommé par une mise à jour ?), grille de la fiche laissée au choix"]
    regles = regles_ecran(pid)
    if regles is None:
        return [f"{ECRAN} : grille introuvable (le jeu a changé ?), grille de la fiche laissée au choix"]
    ids = ids_descriptions(env)
    avant = lire_avant()
    orig = None
    msgs, change = [], False
    for nom, (o, tt) in comps.items():
        if tt.get("m_compositionVersion") == REPERE and nom in avant:
            msgs.append(f"{nom} : déjà imposée (v{VERSION})")
            continue
        if marquee(tt):   # autre version de mb_grille : repartir de l'état d'avant
            pre = avant.get(nom)
            if pre is None:
                orig = orig if orig is not None else origine_fm()
                pre = fm_comme_avant(nom, orig)
                msgs.append(f"{nom} : état d'avant perdu, composition de FM reprise (relancer fiche_ordre_tuiles)")
            if pre is None:
                continue
            rendre(tt, pre)
        pre = {"version": tt["m_compositionVersion"],
               "places": {c["m_elementID"]: {k: copy.deepcopy(c[k]) for k in CHAMPS} for c in tt["m_gridComponents"]}}
        faits = [f"{c['m_elementID']}={imposer(c, ids, regles)}" for c in tt["m_gridComponents"]]
        if CHANGER_VERSION:
            tt["m_compositionVersion"] = REPERE
        o.save_typetree(tt)
        _ecrits[o.path_id] = copy.deepcopy(tt)
        avant[nom] = pre
        change = True
        msgs.append(f"{nom} : " + " | ".join(faits))
    if change:
        ecrire_tuiles(env, msgs)
        ecrire_avant()
    return msgs + ecran(False, pid)


def retirer():
    env = env_tuiles()
    pid, comps = ensemble(env)
    if not comps:
        return []
    avant = lire_avant()
    orig = None
    msgs, change = [], False
    for nom, (o, tt) in comps.items():
        pre = avant.get(nom)
        if pre is None and not marquee(tt):
            continue
        if pre is None:
            orig = orig if orig is not None else origine_fm()
            pre = fm_comme_avant(nom, orig)
            if pre is None:
                continue
            msgs.append(f"{nom} : état d'avant perdu, composition de FM remise (relancer fiche_ordre_tuiles)")
        rendre(tt, pre)
        o.save_typetree(tt)
        _ecrits[o.path_id] = copy.deepcopy(tt)
        avant.pop(nom, None)
        change = True
        msgs.append(f"{nom} : rendue au choix (état d'avant)")
    if change:
        ecrire_tuiles(env, msgs)
        ecrire_avant()
    return msgs + ecran(True, pid)


def etat():
    env = env_tuiles()
    pid, comps = ensemble(env)
    for nom, (_, tt) in comps.items():
        v = tt.get("m_compositionVersion")
        print(f"{nom} : " + (f"imposée (v{v - 100})" if marquee(tt) else "au choix (skin / FM)"))
    _, _, tt = nb.find_vta(ECRAN)
    d = grille_ecran(tt, pid)
    print(f"{ECRAN} : " + ("introuvable" if d is None else "non personnalisable" if
                           (d["IsCustomisable"], d.get("IsCustomisable_UxmlAttributeFlags", 0)) == (0, 1) else
                           "personnalisable"))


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
        etat()
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
