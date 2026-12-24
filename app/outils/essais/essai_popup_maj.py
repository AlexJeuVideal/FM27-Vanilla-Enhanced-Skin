"""ESSAI (2026-12-24) : popup « mise à jour du skin disponible » au menu principal de FM, sans mod.

Principe : FM ne sait pas comparer deux versions, donc c'est l'ADRESSE qui porte la version installée. Le catalogue de FM
(aa\\catalog.bin) reçoit une entrée EN PLUS : une image rangée dans <ADRESSE>/<version>.bundle. Ce fichier n'est mis en
ligne que quand une version plus récente existe. Pas de fichier (skin à jour, pas d'internet) = pas d'image.
La popup prend la taille de cette image (débordement caché) : pas d'image = popup de taille 0, ni vue ni cliquable.

- Menu principal (MainMenu, bundle introvisualtreeassetpreload, écrit par cet essai seulement) : popup au milieu,
  « Continuer sans la mise à jour » (la cache) et « Quitter et mettre à jour » (ouvre APP_MAJ puis ferme FM).
- catalog.bin : ajouts en FIN de fichier + adresse de la table des clés (octets 8 à 11) ; empreinte du bundle du menu à 0.
  Les emplacements de FM ne bougent pas (catalogue_crc.rs les retrouve toujours).
FM refuse http (insecureHttpOption = 1, développement seulement) : https obligatoire, pas de serveur local possible.

v1 (2026-12-24) : essai, texte FR. VU sans le fichier : FM demande bien l'adresse (404), menu normal, mais un point blanc.
v2 (2026-12-24) : bords de l'image rognés (MARGE) : la petite image que FM met à la place d'une absente ne se voit plus.
  VU avec le fichier (v2.99) : popup, « Quitter et mettre à jour » OK.
v3 (2026-12-24) : voile sombre de FM derrière la popup, qui bloque aussi les clics sur le menu.
v4 (2026-12-24) : la fenêtre « Quitter sans sauvegarder » de FM recopiée (QuitWithoutSavingDialog) : ses classes, donc les
  couleurs des thèmes (fond = menus, bouton principal = accent). L'image distante est transparente : un simple signal.
  VU : fenêtre, voile, couleurs du thème OK.
v5 (2026-12-24) : version disponible affichée (l'image distante ne contient que son numéro, écrit avec la police de FM ;
  le libellé reste un texte de FM) ; « Quitter et mettre à jour » ouvre l'app par l'adresse fm27skin:// (registre de
  l'utilisateur, HKCU, posé par « appliquer » et ôté par « retirer » ; Windows seulement).
  VU : l'app s'ouvre ; mais FM demandait encore confirmation, et le numéro (image) jurait à côté du texte.
v6 (2026-12-24) : fermeture directe (fermeture_directe) ; deux colonnes Installée -> Disponible, les deux numéros dans l'image.

Menu Outils FM.bat (jeu fermé) : 124. Usage : appliquer [--dry-run] | retirer [--dry-run] | etat
Claude : fabriquer <version disponible> <fichier.bundle> (le fichier à mettre en ligne)
"""
import copy
import hashlib
import json
import os
import re
import struct
import sys
import zlib

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "commun"))
import chemins  # noqa: E402,F401
import notes_au_lieu_des_libelles as nb  # noqa: E402
import sauvegarde_originaux as backup  # noqa: E402
from arbre import PROPRIETES, Styles, Tree, make_visible, no_styles  # noqa: E402
from elements import copy_usings, first, plain, src_tree, typ, types_ref_manquants  # noqa: E402

import UnityPy  # noqa: E402

for _k, _v in {"width": (131105, 3), "height": (131087, 3), "position": (131102, 7), "left": (131089, 3),
               "top": (131104, 3), "right": (131103, 3), "bottom": (131080, 3), "flex-direction": (131083, 7),
               "justify-content": (131088, 7), "align-items": (131073, 7), "-unity-text-align": (65546, 7), "white-space": (65552, 7),
               "opacity": (458767, 2),
               "margin-top": (131093, 3), "margin-left": (131091, 3), "margin-right": (131092, 3)}.items():
    PROPRIETES.setdefault(_k, _v)

DEPOT = "AlexJeuVideal/FM27-Vanilla-Enhanced-Skin"
ADRESSE = f"https://raw.githubusercontent.com/{DEPOT}/essai-popup/maj6"   # nouveau dossier à chaque changement de l'image (cache de FM)
SCHEMA = "fm27skin"
APP_MAJ = f"{SCHEMA}://maj"
CLE = hashlib.md5(b"uipicker-popup-maj").hexdigest()       # une référence d'image de FM doit avoir la forme d'un GUID
LARGEUR, HAUTEUR = 1200, 560   # image distante : place réservée, la fenêtre de FM (484 px de large) est au milieu
NUM_L, NUM_H, COLONNE = 280, 30, 110   # bloc des numéros (image à moitié taille = nette en 4K, bloc à gauche au milieu)
MARGE = 16   # rogné sur chaque bord de l'image : une image de moins de 32 px donne une popup de taille 0
NOM_BUNDLE = "ui-visualtreeassets_assets_introvisualtreeassetpreload.bundle"
MODELE = "MainMenu"
FENETRE, PRINCIPAL = "QuitWithoutSavingDialog", "button-primary-label"   # modèles de FM
CLASSE = "uipicker-popup-maj-v6"
VOILE = "shuffle-draft-background-overlay-65"   # classe de FM : fond --midnight-alpha-65, comme derrière ses fenêtres
VUE, ADR = "uipickermajvue", "uipickermajadresse"
POLICE, COULEUR = "ABCSocial-Regular", (244, 247, 253)   # texte courant de FM
MOULE = "art-characters_assets_.bundle"   # plus petit bundle de FM : une texture seule

BUNDLE = os.path.join(nb.AA, NOM_BUNDLE)
CATALOGUE = os.path.join(os.path.dirname(nb.AA), "catalog.bin")
# toujours UI PICKER\\backups : celui du 124 change quand le skin est réinstallé (banc : celui du banc)
DOSSIER = os.path.join(backup.BACKUP_DIR if os.environ.get("UIPICKER_JEU") else os.path.join(
    os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), "backups"), "essai_popup_maj")
ORIGINAL, ETAT = os.path.join(DOSSIER, NOM_BUNDLE), os.path.join(DOSSIER, "etat.json")
MARKER = os.path.join(backup.BACKUP_DIR, "essai_popup_maj.actif")
RIEN = 0xFFFFFFFF


def version():
    with open(os.path.join(os.path.dirname(os.path.abspath(backup.__file__)), "version.txt"), encoding="utf-8") as f:
        return re.search(r"v(\d+\.\d+)", f.read()).group(1)


def lire(p):
    with open(p, "rb") as f:
        return f.read()


def ecrire(p, data):
    """à côté puis renommé : jamais de fichier du jeu à moitié écrit"""
    tmp = p + ".uipicker"
    with open(tmp, "wb") as f:
        f.write(data)
        f.flush()
        os.fsync(f.fileno())
    os.replace(tmp, p)


# ---------- catalogue ----------
class Catalogue:
    def __init__(self, data):
        self.b = bytearray(data)
        if self.u(0) != 0x0DE38942 or self.u(4) != 2:
            raise SystemExit("catalog.bin : format inconnu (mise à jour de FM ?), rien enregistré")

    def u(self, o):
        return struct.unpack_from("<I", self.b, o)[0]

    def texte(self, o):
        if o == RIEN or o & 0xC0000000:
            return None   # composé ou unicode : jamais le cas des noms cherchés ici
        return bytes(self.b[o:o + self.u(o - 4)]).decode("latin1")

    def bloc(self, data):
        """données précédées de leur taille, en fin de fichier ; renvoie leur adresse"""
        while len(self.b) % 4:
            self.b.append(0)
        self.b += struct.pack("<I", len(data))
        o = len(self.b)
        self.b += data
        return o

    def mots(self, *v):
        return self.bloc(struct.pack(f"<{len(v)}I", *v))

    def cles(self):
        o = self.u(8)
        return o, self.u(o - 4) // 8

    def emplacements(self):
        """(clé, adresse de l'emplacement, ses 7 mots) de toutes les clés"""
        o, n = self.cles()
        for i in range(n):
            cle, liste = self.u(o + 8 * i), self.u(o + 8 * i + 4)
            for j in range(self.u(liste - 4) // 4):
                e = self.u(liste + 4 * j)
                yield cle, e, struct.unpack_from("<7I", self.b, e)

    def du_bundle(self, fichier):
        for cle, e, m in self.emplacements():
            if (self.texte(m[1]) or "").endswith("\\" + fichier) or (self.texte(m[1]) or "").endswith("/" + fichier):
                return cle, e, m
        raise SystemExit(f"{fichier} absent du catalogue, rien enregistré")

    def options(self, m):
        """adresse des options d'un bundle : [empreinte 128 bits, nom, CRC, taille, réglages communs]"""
        return self.u(m[5] + 4)

    def ajouter(self, adresse, taille):
        cle_b, _, mb = self.du_bundle(NOM_BUNDLE)
        image = next(((c, m) for c, _, m in self.emplacements() if self.nom_type(m[6]).endswith("Texture2D")), None)
        if image is None:
            raise SystemExit("aucune image dans le catalogue, rien enregistré")
        cle_i, mi = image
        commun = self.u(self.options(mb) + 16)
        # empreinte propre à la version : sinon FM reprendrait dans son cache la popup d'une ancienne version
        empreinte = self.bloc(hashlib.md5(adresse.encode()).digest())
        nom = "uipicker_maj_" + hashlib.md5(adresse.encode()).hexdigest() + ".bundle"
        o_nom, o_adr, o_cle = self.bloc(nom.encode()), self.bloc(adresse.encode()), self.bloc(CLE.encode())
        opts = self.mots(empreinte, o_nom, 0, taille, commun)
        extra = self.mots(self.u(mb[5]), opts)
        emp_b = self.mots(o_nom, o_adr, mb[2], RIEN, 0, extra, mb[6])
        dep = self.mots(emp_b)
        emp_i = self.mots(o_cle, o_cle, mi[2], dep, 0, RIEN, mi[6])

        def cle(o):   # texte = [adresse, séparateur 0], puis [type texte, adresse du texte]
            return self.mots(self.u(cle_b), self.mots(o, 0))
        o, n = self.cles()
        table = bytes(self.b[o:o + 8 * n])
        table += struct.pack("<4I", cle(o_nom), self.mots(emp_b), cle(o_cle), self.mots(emp_i))
        struct.pack_into("<I", self.b, 8, self.bloc(table))

    def nom_type(self, o):
        """nom de classe d'un type (texte composé : dernière partie d'abord)"""
        o = self.u(o + 4)
        if o == RIEN:
            return ""
        if o & 0x40000000:
            o = self.u(o & 0x3FFFFFFF)
        return self.texte(o) or ""


# ---------- popup ----------
def _bloc(b):
    return struct.pack("<I", len(b)) + b


def _chemin(s):
    return _bloc(bytes([1, 1, len(s)]) + s.encode())


def evenements(*corps):
    return {"m_bytes": list(bytes([1, 1, 1, len(corps)]) + b"".join(b"\x01" + _bloc(c) for c in corps))}


COPIER = bytes([217, 15, 225, 87, 1])   # comme kinito_contrat_cadenas.evenement_copier
# option de menu QuitGameAndExitDemo (12) : bouton « quitter » de la fin de démo de FM. Au menu principal, le moteur ne
# demande confirmation que pour ExitGame (3) ; la démo (6) finit par la même fermeture normale, sans question. Ne pas
# mettre 6 dans QuitGameEvent : il rechargerait le menu. Lu dans game_plugin.dll et GameAssembly.dll.
DEMO, QUITTER_DIRECT = "EndOfDemoDialog", bytes([31, 233, 107, 64, 1, 12])
OUVRIR = bytes([61, 91, 66, 85, 1])     # OpenURLEvent de FM (boutons Community / Customer Support)


def fermeture_directe():
    """l'événement du bouton « quitter » de la fin de démo de FM, recopié"""
    _, _, tt = nb.find_vta(DEMO)
    for x in tt["references"]["RefIds"] if tt else ():
        b = bytes(((x.get("data") or {}).get("Events") or {}).get("m_bytes") or [])
        if b[9:].startswith(QUITTER_DIRECT):   # 4 octets d'en-tête, 1 + taille sur 4
            return b[9:9 + struct.unpack_from("<I", b, 5)[0]]
    raise SystemExit(f"{DEMO} : bouton quitter introuvable, rien enregistré")


def poser(t):
    racine = first(t, lambda r: typ(t, r).endswith("BindingRoot"))
    variables = first(t, lambda r: typ(t, r).endswith("BindingVariables"))
    vis = first(t, lambda r: typ(t, r).endswith("SIVisible") and isinstance(t.sd(r).get("Binding"), dict))
    quitter = first(t, lambda r: t.name(r) == "quit_button" and t.elem(r).get("m_TemplateAlias") == "button-base-label")
    image = first(t, lambda r: typ(t, r).endswith("SIImage"))
    if None in (racine, variables, vis, quitter, image):
        raise SystemExit("MainMenu : racine, variables, bouton ou image introuvable, rien enregistré")
    st = t.styles
    plein = {"position": "absolute", "left": 0, "top": 0, "right": 0, "bottom": 0}

    cadre = t.clone_shallow(variables, racine)   # dernier enfant : dessiné par-dessus le menu
    sd = t.sd(cadre)
    sd["name"], sd["pickingMode"], sd["pickingMode_UxmlAttributeFlags"] = "UIPickerPopupMaj", 1, 1
    sd["ValueVariables"] = [{"m_name": VUE, "m_scopeValue": {"m_serializedData": "Bool|0|"}},
                            {"m_name": ADR, "m_scopeValue": {"m_serializedData": f"String|{APP_MAJ}|"}}]
    sd["ValueVariables_UxmlAttributeFlags"] = 1
    t.elem(cadre)["m_Classes"], t.elem(cadre)["m_RuleIndex"] = [CLASSE], -1
    st.style(t, cadre, dict(plein, **{"align-items": "center", "justify-content": "center"}))

    v = make_visible(t, vis, cadre, None, VUE, "UIPickerPopupMajVisible", [])
    t.elem(v)["m_RuleIndex"] = -1
    t.sd(v)["InvertDirectBinding"] = 1
    for k in ("InvertDirectBinding_UxmlAttributeFlags", "Binding_UxmlAttributeFlags"):
        if k in t.sd(v):
            t.sd(v)[k] = 1

    # boîte et cache à la taille de l'image ; textes et boutons posés dessus et coupés par le cache
    boite = plain(t, v, None, [], "UIPickerPopupMajBoite")
    t.elem(boite)["m_RuleIndex"] = -1
    st.style(t, boite, {"flex-shrink": 0})
    # voile : 10 popups de plus de chaque côté, en % de la boîte (boîte vide = pas de voile)
    voile = plain(t, boite, None, [VOILE], "UIPickerPopupMajVoile")
    t.elem(voile)["m_RuleIndex"] = -1
    t.sd(voile)["pickingMode"], t.sd(voile)["pickingMode_UxmlAttributeFlags"] = 0, 1
    loin = {"unit": 2, "value": -1000.0}
    st.style(t, voile, {"position": "absolute", "left": loin, "right": loin, "top": loin, "bottom": loin})
    cache = plain(t, boite, None, [], "UIPickerPopupMajCache")
    t.elem(cache)["m_RuleIndex"] = -1
    st.style(t, cache, {"overflow": "hidden", "flex-shrink": 0})
    im = t.clone_shallow(image, cache)
    t.elem(im)["m_Classes"], t.elem(im)["m_RuleIndex"] = [], -1
    st.style(t, im, dict({f"margin-{c}": -MARGE for c in ("top", "right", "bottom", "left")}, **{"flex-shrink": 0, "opacity": 0}))   # donne la taille, jamais vue
    d = t.sd(im)
    d["name"] = "UIPickerPopupMajImage"
    d["StaticImage"] = {"m_AssetGUID": CLE, "m_SubObjectName": "", "m_SubObjectType": ""}
    d["StaticImage_UxmlAttributeFlags"] = 1

    dessus = plain(t, cache, None, [], "UIPickerPopupMajCentre")
    t.elem(dessus)["m_RuleIndex"] = -1
    st.style(t, dessus, dict(plein, **{"align-items": "center", "justify-content": "center"}))

    # fenêtre de FM, avec ses classes et ses styles
    fb, _, ftt = nb.find_vta(FENETRE)
    if ftt is None:
        raise SystemExit(f"{FENETRE} introuvable, rien enregistré")
    f = Tree(ftt)
    modele_f = first(f, lambda r: f.name(r) == "notifications-modal-dialog-default-default")
    if modele_f is None:
        raise SystemExit(f"{FENETRE} : fenêtre introuvable, rien enregistré")
    fen = t.clone(modele_f, dessus, src=f)
    st.copy_from(Styles(fb, ftt), t, fen)

    def dedans(nom):
        x = next((r for r in t.walk(fen) if t.name(r) == nom and not t.elem(r).get("m_TemplateAlias")), None)
        if x is None:
            raise SystemExit(f"{FENETRE} : {nom} introuvable, rien enregistré")
        return x

    def fixe(s, contenu):
        s["TextBinding"] = copy.deepcopy(s["TextBinding"])
        s["TextBinding"]["m_kind"] = 0
        s["TextBinding"]["m_direct"]["Path"]["m_path"] = ""
        s.update({"text": contenu, "text_UxmlAttributeFlags": 1, "DebugDisplay": contenu})
    fixe(t.sd(dedans("title-text")), "Mise à jour du skin")
    corps = dedans("body-text")
    fixe(t.sd(corps), "Une nouvelle version du skin est disponible.")
    st.style(t, corps, {"max-width": 420, "white-space": "normal", "-unity-text-align": "middle-center"})
    haut = t.parent[corps]
    ligne = plain(t, haut, None, [], "UIPickerPopupMajLigne")
    t.elem(ligne)["m_RuleIndex"] = -1
    st.style(t, ligne, {"flex-direction": "row", "align-items": "center", "justify-content": "space-between",
                        "width": NUM_L, "margin-top": 16, "flex-shrink": 0})
    for nom, contenu in (("UIPickerPopupMajInstallee", "Installée"), ("UIPickerPopupMajDisponible", "Disponible")):
        x = t.clone_shallow(corps, ligne)
        t.sd(x)["name"] = nom
        t.elem(x)["m_Classes"], t.elem(x)["m_RuleIndex"] = ["body-md", "secondary-text-colour"], -1
        fixe(t.sd(x), contenu)
        st.style(t, x, {"width": COLONNE, "-unity-text-align": "middle-center"})
    numero = plain(t, haut, None, [], "UIPickerPopupMajNumeros")
    t.elem(numero)["m_RuleIndex"] = -1
    st.style(t, numero, {"width": NUM_L, "height": NUM_H, "overflow": "hidden", "flex-shrink": 0})
    im2 = t.clone_shallow(im, numero)
    t.sd(im2)["name"] = "UIPickerPopupMajNumerosImage"
    t.elem(im2)["m_RuleIndex"] = -1
    st.style(t, im2, {"position": "absolute", "left": 0, "top": (NUM_H - HAUTEUR / 2) / 2,
                      "width": LARGEUR / 2, "height": HAUTEUR / 2})

    vieux = [r for r in t.walk(fen) if t.elem(r).get("m_TemplateAlias")]
    rangee = t.parent[vieux[0]]
    for r in vieux:
        t.remove(r)

    def bouton(nom, libelle, evs, gabarit=None):
        b = t.clone(quitter, rangee)
        t.sd(b)["name"] = nom
        t.elem(b)["m_Classes"] = ["margin-right-global-gap-regular"]
        if gabarit:   # autre modèle de bouton : mêmes surcharges, visées par les numéros de CE modèle
            t.elem(b)["m_TemplateAlias"] = t.sd(b)["templateId"] = gabarit
            g = src_tree(gabarit)
            ids = {c: g.elem(first(g, lambda r: typ(g, r).endswith(c)))["m_Id"] for c in ("SIButton", "SIText")}
        for o in t.elem(b)["m_SerializedDataOverride"]:
            x = t.refs[o["m_SerializedData"]["rid"]]
            c = x["type"]["class"].split("/")[0]
            if gabarit:
                o["m_ElementId"], o["m_ElementIdsPath"] = ids[c], [ids[c]]
                x["data"]["uxmlAssetId"] = ids[c]
            if c == "SIButton":
                x["data"]["Events"] = evenements(*evs(bytes(x["data"]["Events"]["m_bytes"])))
                x["data"]["Events_UxmlAttributeFlags"] = 1
            else:
                fixe(x["data"], libelle)
    # rangée inversée de FM : le premier posé est à droite, le bouton principal à gauche
    bouton("UIPickerPopupMajContinuer", "Continuer sans la mise à jour",
           lambda _: [COPIER + _chemin("const.True") + _chemin(VUE) + b"\x01\x00"])
    bouton("UIPickerPopupMajQuitter", "Quitter et mettre à jour", lambda _: [OUVRIR + _chemin(ADR), fermeture_directe()], PRINCIPAL)
    a = src_tree("notifications-modal-dialog-actions-default")   # déclare le bouton principal
    copy_usings(t, a, a.tt["m_VisualTree"]["rid"])


def modele(env):
    for o in env.objects:
        if o.type.name == "MonoBehaviour" and o.peek_name() == MODELE:
            tt = o.read_typetree()
            if "m_VisualTree" in tt:
                return o, tt
    raise SystemExit("MainMenu introuvable, rien enregistré")


def construire(original):
    """bundle du menu avec la popup, d'après l'original"""
    nb._envs[BUNDLE] = UnityPy.load(original)
    o, tt = modele(nb._envs[BUNDLE])
    if backup.MARQUE in o.get_raw_data().lower():
        raise SystemExit("le menu principal contient déjà un ajout du skin inconnu, rien enregistré")
    t = Tree(tt)
    t.styles = Styles(BUNDLE, tt)
    poser(t)
    t.styles.save()
    t.finish()
    types_ref_manquants(o, tt)
    o.save_typetree(tt)
    return nb._envs[BUNDLE].file.save(packer="original")


# ---------- commandes ----------
def etat():
    try:
        with open(ETAT, encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


def sha(b):
    return hashlib.sha256(b).hexdigest()


def pose(e):
    """la popup est-elle dans le jeu ACTUEL (pas remis d'origine ni changé par une mise à jour de FM) ?"""
    return bool(e) and sha(lire(BUNDLE)) == e["bundle"]


def sans_popup(cat, e):
    """catalogue sans nos ajouts ; les changements faits entre-temps par l'app (empreintes à 0) sont gardés"""
    b = bytearray(cat)
    if e and struct.unpack_from("<I", b, 8)[0] == e["table"] and len(b) == e["taille"]:
        struct.pack_into("<I", b, 8, e["table_fm"])
        struct.pack_into("<I", b, e["crc_place"], e["crc"])
        del b[e["taille_fm"]:]
    return bytes(b)


def cmd_appliquer():
    e = etat()
    cat = lire(CATALOGUE)
    adresse = f"{ADRESSE}/{version()}.bundle"
    cat = sans_popup(cat, e)   # aussi après une pose interrompue (catalogue écrit, pas le menu)
    original = lire(ORIGINAL) if pose(e) else lire(BUNDLE)
    nouveau = construire(original)
    c = Catalogue(cat)
    if CLE.encode() in cat:
        raise SystemExit("le catalogue contient déjà la popup sans son suivi, rien enregistré")
    crc_place = c.options(c.du_bundle(NOM_BUNDLE)[2]) + 8
    crc = c.u(crc_place)
    table_fm = c.u(8)
    c.ajouter(adresse, 0)
    struct.pack_into("<I", c.b, crc_place, 0)
    suivi = {"bundle": sha(nouveau), "crc": crc, "crc_place": crc_place, "table_fm": table_fm, "table": c.u(8),
             "taille_fm": len(cat), "taille": len(c.b), "adresse": adresse}
    if nb.DRY_RUN:
        return [f"(essai à blanc : rien écrit) menu {len(nouveau) / 1e6:.2f} Mo, catalogue + {len(c.b) - len(cat)} octets",
                f"adresse demandée : {adresse}"]
    os.makedirs(DOSSIER, exist_ok=True)
    ecrire(ORIGINAL, original)
    ecrire(ETAT, json.dumps(suivi, indent=1).encode())
    ecrire(CATALOGUE, bytes(c.b))   # d'abord : une empreinte à 0 accepte aussi l'original
    ecrire(BUNDLE, nouveau)
    return ["popup posée au menu principal", f"adresse demandée : {adresse}"]


def cmd_retirer():
    e = etat()
    if not e:
        return ["rien à retirer"]
    cat = lire(CATALOGUE)
    propre, menu = sans_popup(cat, e), pose(e)
    if nb.DRY_RUN:
        return [f"(essai à blanc : rien écrit) menu {'remis' if menu else 'déjà changé'}, catalogue "
                f"{'remis' if propre != cat else 'déjà changé'}"]
    if menu:
        ecrire(BUNDLE, lire(ORIGINAL))
    if propre != cat:
        ecrire(CATALOGUE, propre)
    os.remove(ETAT)
    return ["popup retirée, menu principal et catalogue remis d'origine"]


def cle_app(poser_cle):
    """adresse fm27skin:// -> l'app du skin posé (celle du dossier backups utilisé). Jamais au banc."""
    if os.name != "nt" or os.environ.get("UIPICKER_JEU"):
        return "adresse de l'app : pas touchée (banc ou pas Windows)"
    import winreg
    base = rf"Software\Classes\{SCHEMA}"
    exe = os.path.join(os.path.dirname(os.path.abspath(backup.BACKUP_DIR)), "outils", "app", "fm27-serveur.exe")
    if poser_cle and not os.path.exists(exe):
        return f"app introuvable, le bouton ne l'ouvrira pas : {exe}"
    if nb.DRY_RUN:
        return f"(essai à blanc) {SCHEMA}:// -> {exe}"
    if not poser_cle:
        for k in (r"\shell\open\command", r"\shell\open", r"\shell", ""):
            try:
                winreg.DeleteKey(winreg.HKEY_CURRENT_USER, base + k)
            except FileNotFoundError:
                pass
        return f"adresse {SCHEMA}:// ôtée"
    # par l'explorateur : l'app n'est pas un enfant de FM, sinon Steam croirait FM encore ouvert. L'adresse reçue
    # n'est jamais transmise (pas de %1) : une page web ne peut rien faire de plus qu'ouvrir l'app.
    commande = f'"{os.path.join(os.environ["SystemRoot"], "explorer.exe")}" "{exe}"'
    with winreg.CreateKey(winreg.HKEY_CURRENT_USER, base) as k:
        winreg.SetValueEx(k, "", 0, winreg.REG_SZ, "URL:FM27 Vanilla Enhanced Skin")
        winreg.SetValueEx(k, "URL Protocol", 0, winreg.REG_SZ, "")
    with winreg.CreateKey(winreg.HKEY_CURRENT_USER, base + r"\shell\open\command") as k:
        winreg.SetValueEx(k, "", 0, winreg.REG_SZ, commande)
    return f"{SCHEMA}:// ouvre {exe}"


def cmd_fabriquer(annoncee, sortie):
    """le fichier à mettre en ligne : image transparente, avec seulement les deux numéros (installée = nom du fichier)"""
    from PIL import Image, ImageDraw, ImageFont
    import io
    polices = UnityPy.load(os.path.join(nb.AA, "ui-fonts_assets_production.bundle"))
    police = next(o.read_typetree() for o in polices.objects if o.type.name == "Font" and o.peek_name() == POLICE)
    f = ImageFont.truetype(io.BytesIO(bytes(police["m_FontData"])), 40)   # 20 px, image au double
    large, haut = LARGEUR, HAUTEUR
    im = Image.new("RGBA", (large, haut), COULEUR + (0,))
    d, y = ImageDraw.Draw(im), haut // 2
    for v, x, alpha in ((os.path.splitext(os.path.basename(sortie))[0], COLONNE, 150), (annoncee, 2 * NUM_L - COLONNE, 255)):
        if d.textlength("v" + v, font=f) > 2 * COLONNE:
            raise SystemExit("numéro trop long pour sa colonne")
        d.text((x, y), "v" + v, font=f, fill=COULEUR + (alpha,), anchor="mm")
    d.line([(NUM_L - 26, y), (NUM_L + 26, y)], fill=COULEUR + (150,), width=4)   # flèche
    d.line([(NUM_L + 12, y - 14), (NUM_L + 26, y), (NUM_L + 12, y + 14)], fill=COULEUR + (150,), width=4, joint="curve")
    pixels = im.transpose(Image.Transpose.FLIP_TOP_BOTTOM).tobytes()
    env = UnityPy.load(os.path.join(nb.AA, MOULE))
    ident = hashlib.md5((os.path.basename(sortie) + annoncee).encode()).hexdigest()
    for o in env.objects:
        tt = o.read_typetree()
        if o.type.name == "Texture2D":
            tt.update({"m_Name": "uipicker_maj", "m_Width": large, "m_Height": haut, "m_TextureFormat": 4,
                       "m_MipCount": 1, "m_CompleteImageSize": len(pixels), "m_ColorSpace": 1, "image data": pixels,
                       "m_StreamData": {"offset": 0, "size": 0, "path": ""}})
        else:
            tt["m_Container"] = [(CLE, v) for _, v in tt["m_Container"]]
            tt["m_Name"] = tt["m_AssetBundleName"] = f"uipicker_maj_{ident}.bundle"
        o.save_typetree(tt)
    f = env.file
    ancien = next(n for n in f.files if not n.endswith(".resS"))
    # nom interne propre : FM refuse deux bundles ouverts de même nom interne
    f.files = {"CAB-" + ident: f.files[ancien]}
    f.files["CAB-" + ident].name = "CAB-" + ident
    with open(sortie, "wb") as g:
        g.write(f.save(packer="lz4"))
    print(f"fichier fait : {sortie} ({os.path.getsize(sortie)} octets, CRC {zlib.crc32(lire(sortie)):08x})")


def main(argv):
    if "--dry-run" in argv:
        nb.DRY_RUN = True
    argv = [a for a in argv if a != "--dry-run"]
    op = argv[0] if argv else ""
    if op == "appliquer":
        for m in cmd_appliquer():
            print(f"Popup de mise à jour : {m}")
        print(f"Popup de mise à jour : {cle_app(True)}")
        if not nb.DRY_RUN:
            with open(MARKER, "w", encoding="utf-8") as f:
                f.write("1")
    elif op == "retirer":
        for m in cmd_retirer():
            print(f"Popup de mise à jour : {m}")
        print(f"Popup de mise à jour : {cle_app(False)}")
        if os.path.exists(MARKER) and not nb.DRY_RUN:
            os.remove(MARKER)
    elif op == "etat":
        print("posée" if pose(etat()) else "pas posée")
    elif op == "fabriquer" and len(argv) == 3:
        cmd_fabriquer(argv[1], argv[2])
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
