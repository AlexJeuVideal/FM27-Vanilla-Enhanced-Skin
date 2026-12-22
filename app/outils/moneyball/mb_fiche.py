"""ESSAI (mode Moneyball, fiche joueur) : pizza des stats /90 + liste des postes, à la place des attributs.

v1 (2026-12-10) : fiche (PlayerAttributesLargeBlock), vue attributs (enfant [0] de l'aiguillage polygonselected) :
un panneau opaque posé PAR-DESSUS le tableau Technique / Mental / Physique (rien de FM n'est déplacé ni caché).
  - Pizza : un secteur par stat ; rayon = valeur / maximum du poste (fonction de FM BindElementScalePixelSizeByRatio,
    taille = Min + (Max - Min) x valeur : Min 0, Max = DIAMETRE / maximum) ; secteur = 4 jauges radiales de FM en
    anneaux (rouge au centre -> vert au bord) dans un cercle découpé (overflow + coins ronds) de cette taille.
    Au-delà du maximum : bord vert (les anneaux s'arrêtent au diamètre).
  - Liste des postes à droite (ButtonGroup de FM sur la variable uipickermbposte, 0 = Tous). Chaque poste = ses
    stats et SES maxima (les valeurs ne changent pas, seulement l'échelle).
  - Sonde : « Poste FM : <n> » = player.BestSinglePositionMask (pour partir du poste du joueur en v2).
Données : person.<Stat>Per90 / <Stat>Percentage (saison en cours, comme le skin Moneyball de réf.).
Textes en français seulement (essai). Large / Medium / Small : même panneau (à régler après le test).
v2 (2026-12-10) : v1 VUE (panneau, boutons, sonde GB = 1) mais valeurs « fraction#1 » et aucun secteur : chemins
`player.` = Person TYPÉ (remapper de FM, type 1886157170) sans les stats /90 -> `person.` (objet générique, comme le
skin de réf. qui remappe player -> person) ; fond transparent (couleurs du skin) et attributs de FM en opacité 0
(classe uipicker-mb-cache + règle de la feuille du modèle rattachée à la vue ; retirer enlève la classe).
v3 (2026-12-10) : à l'ouverture, GB choisi si person.BestSinglePositionMask = 1 (gardien, vu en v1), sinon Tous :
la variable du poste est portée par un BindingSetter de FM (ControllerIconRow) qui la règle par
BindAndSetAorBToDestinationOnIntComparison (c4a44b78 : const.One / const.Zero selon masque == const.One).
v4 (2026-12-10) : v2 VUE (Merrifield, 33 matchs de L1) : toujours « fraction#1 », pas de secteur -> chemin de FM
(bloc « par 90 » : Player.SeasonStats.SeasonStatsSelectedCompetitionsData.<Stat>) sur person ; sonde A / B / C de 3
chemins candidats (ballons récupérés /90) en bas ; poste de départ : masque 1 -> GB, 2048 (MO (D), vu) -> MO (D/G).
v5 (2026-12-10) : v4 VUE : stats OK (sonde A), départ MO (D/G) OK, mais plantage de FM au clic sur un poste
(boucle probable : le réglage du départ relisait la variable du poste -> au clic il la remettait). Départ en chaîne
sans lire la variable du poste (uipickermbd0 = GB ou 0, puis poste = MO (D/G) ou uipickermbd0) ; séparateurs
(traits du centre au bord) entre les secteurs.
v6 (2026-12-10) : v5 VUE (plus de plantage, séparateurs OK) ; 0,00 partout sur certains joueurs (Fievet, Foucan)
avec SeasonStatsSelectedCompetitionsData -> chemin du skin de réf. person.<Stat>.PropertyValue (sonde A = ancien, B =
nouveau) ; graphe agrandi (diamètre 320, légendes 160 px sur une ellipse 320 x 250) ; pieds de FM (UIPickerPiedsEcartes
de la vue cachée) recopiés sous le graphe.
v7 (2026-12-10) : 5 paliers de couleur (rouge < 25 %, orange < 50, jaune < 75, vert < 95, vert foncé) ; Large :
polygone + Projets masqués (display none), colonne Pour / Contre du skin (UIPickerPourContre) recopiée à leur place.
v8 (2026-12-10) : v7 VUE : pizza OK (sonde B), mais Pour / Contre posés dans la ligne d'Infos (Infos écrasé) et
polygone + Projets toujours là (c'était un autre bloc) -> masque le SIVisible polygone + Projets de
AttributeSpiderChartExpanded et y recopie les Pour / Contre ; ligne d'Infos plus touchée.
v9 (2026-12-10) : v8 VUE ; arcs en 1/10000 de tour (en % entier : 6 ou 10 stats = secteurs décalés des
séparateurs) ; « Arrêts/90 » (TotalSavesPer90) ne répond pas -> sondes A / B / C de 3 noms candidats.
v10 (2026-12-10) : v9 VUE (polygone + Projets partis, Pour / Contre à leur place) ; Pour et Contre à parts égales
(flex-grow + flex-basis-0 sur pros / cons et leurs listes).
v11 (2026-12-10) : v10 VUE (Pour / Contre égaux OK) ; joueur pas suivi : polygone + Projets encore là (autre variante
de la colonne) -> tous les enfants de AttributeSpiderChartExpanded masqués + variantes polygone de la ligne d'Infos.
v12 (2026-12-10) : v11 VUE : polygone + Projets REVENUS (un SIVisible remet son display en ligne : la classe
display none n'y fait rien) -> masque les premiers éléments simples sous les SIVisible / BindingVariables.
v13 (2026-12-10) : v12 VUE : polygone + Projets partis, mais Pour / Contre aussi (copie faite après le masquage
de l'original : elle gardait la classe) -> masque retiré de la copie.
v14 (2026-12-10) : sélecteur de postes EN HAUT, en ligne de gauche à droite (le joueur : « partout »).
v15 (2026-12-10) : v14 VUE (sélecteur en haut OK) ; Pour / Contre sous un grand vide : les SIVisible vidés gardaient
leur flex-grow -> classe uipicker-mb-ecrase (hauteur 0, flex-grow 0) sur ces enveloppes.
v16 (2026-12-10) : un clic de poste marche puis plus rien (fiche ET bulle) ; le joueur : « le problème c'est la
hitbox des boutons » -> sans_souris() : tout sauf le ButtonGroup en pickingMode 1 (Ignore).
v17 (2026-12-10) : v16 VU : sélecteur OK partout ! Départ sur le poste de base pour tous les postes (DEPARTS complet).
v18 (2026-12-10) : légendes en pastilles arrondies à la couleur du genre de la stat (Attaque, Création, Défense,
Physique, Gardien) + légende des genres sous la pizza (toutes les pizzas : fiche, bulle, partout, comparaison).
v37 (2026-12-12) : liste Stats /90 : « Possession perdue » et « Buts encaissés » (moins = mieux) sans pastilles
depuis v27 -> pastilles inversées (Min = largeur, Max = largeur - largeur / maximum : peu perdu = plein).
Menu Outils FM.bat (jeu fermé) : 124 ; retiré par 105 / choix 1.
Usage : essai_moneyball_fiche.py appliquer [--dry-run] | retirer [--dry-run]
"""
import copy
import math
import os
import struct
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "commun"))
import chemins  # noqa: E402,F401  (dossiers des catégories : les scripts s'importent entre eux)
import langue  # noqa: E402
import notes_au_lieu_des_libelles as nb  # noqa: E402
import feliciter_coches as fc  # noqa: E402  (ouvrir, enregistrer)
from arbre import Styles, no_styles  # noqa: E402
from elements import typ, src_tree, plain, copy_usings, add_using  # noqa: E402
from notes_installations import decode_args, encode_args, _enc_varint  # noqa: E402

MODELE = "PlayerAttributesLargeBlock"
VERSION = 41   # v41 : jauge de la tactique alignée ; v40 : curseur de FM sur nos boutons (sitext-hover-cursor) ; v39 : bouton Pizza / Stats /90 en icônes ; v38 : libellés coupés « … » -> texte entier au survol
ALIGN_CONTENT = 131072   # StylePropertyId.AlignContent
FLEX_WRAP = 131086   # StylePropertyId.FlexWrap (mot-clé « wrap », type 7)
VISIBILITE = 65551   # StylePropertyId.Visibility (valeur mot-clé « hidden », type 7)
NOM = "UIPickerMoneyball"
CLASSE = f"uipicker-essai-moneyball-fiche-v{VERSION}{langue.SUFFIXE}"   # autre langue : refait (textes traduits)
REPERE = "--uipicker-moneyball"          # propriété perso de nos règles à sélecteurs (les retrouver)
VAR_POSTE = "uipickermbposte"
VAR_ARC = "uipickermbarc"
CLASSE_CACHE = "uipicker-mb-cache"      # éléments de FM de la vue attributs, rendus invisibles sous le panneau
SUJET = "person."                       # comme le skin de réf. (player remappé sur person)
FIN = ".PropertyValue"
# v20 : v19 VU : « /4 » (la source « entier » = « /[%number#1] ») ; sonde A = « 4 » : valeur ENTIÈRE -> liaison directe
STATS_ENTIERES = ("arr",)               # valeur brute (liaison directe), pas de format
SRC_ENTIER_CHEMIN = "SeasonStats.GamesPlayed"
MODE = "settings.AdaptiveScalingLevelIndex"   # Large 0, Medium 1, Small 2
SCALE = 327681
TAILLE_VALEUR = TAILLE_LIBELLE = None   # taille des textes des légendes (None = celle de FM) ; l'infobulle les réduit
# v19 (le joueur : en Moyen / Grand la pizza déborde ; « le sélecteur à droite pour gagner de la place ») :
# une version par affichage (aiguillage de FM sur le mode : seule celle de l'affichage est construite)
# (échelle, sélecteur à droite) pour Large, Medium, Small ; None = une seule version
MODES = [(0.68, True), (0.8, True), (1.0, False)]
ECHELLE_ARC = 10000                     # arc en 1/10000 de tour (v8 : en %, arrondi -> secteurs décalés des séparateurs)
PIEDS = "UIPickerPiedsEcartes"          # bloc des pieds de la vue attributs (cachée), recopié sous le graphe
# masque BestSinglePositionMask -> n° du bouton de POSTES. v17 : tous les postes (le joueur : « poste de base de tous
# les postes »). Ordre des bits de FM : GB, libéro, DD, DG, DC, DLD, DLG, MDC, MD, MG, MC, MOD, MOG, MOC, BT (vus en jeu :
# 1 GB, 8 DG, 16 DC, 1024 MC, 2048 MOD, 8192 MOC, 16384 BT ; les autres déduits de cet ordre)
DEPARTS = [(1, 1), (2, 2), (4, 3), (8, 3), (16, 2), (32, 4), (64, 4), (128, 5), (256, 7), (512, 7), (1024, 6),
           (2048, 9), (4096, 9), (8192, 8), (16384, 10)]
OPACITE = 458767

# modèles de FM recopiés
SRC_JAUGE = "NonPlayerNationKnowledgeStatusCell"          # SIRadialGauge (BindValueToRadialGauge + StaticInit)
SRC_ECHELLE = "PassMapsPlayerIcon"                        # SIStyleSetter (BindElementScalePixelSizeByRatio)
SRC_NOMBRE = "PlayerSeasonStatsMoreDetailsBlock_8x12"     # SIText « [%fraction#1-1.2] » sur PossessionWonPer90
SRC_POURCENT = "OnThePitchComparisonOverviewTab"          # SIText « [%number#1] % » sur PassCompletionPercentage
SRC_BOUTONS = "TeamReportFormationAnalysisBlock_16x10"    # ButtonGroup #TabButtons + SIButton (SIText)
SRC_REGLEUR = "ControllerIconRow"                         # BindingSetter (c4a44b78, porte ses variables)
FN_REGLER_SI = "c4a44b7871191264db60b54fb75c714a"
MASQUE_GB = 1                                             # person.BestSinglePositionMask d'un gardien (v1)
SRC_AIGUILLAGE = MODELE                                   # BindableSwitchElement #IsGoalkeeper
FN_ECHELLE = "94056b2f118d57847ae873765a561038"
FN_JAUGE = "0a1b3b6864475614e929acbce62c0c53"
FN_INIT_JAUGE = "57bc113dcb3b58741bf9265bef3fa0f7"
FN_TEXTE_ARG = "f97abdf5"

# dessin (px)
DIAMETRE = 320                     # cercle complet = maximum du poste
RX_LIBELLE, RY_LIBELLE = 320, 250  # ellipse des centres de légendes (plus large que haute : place sur les côtés)
LARGEUR_LIB, HAUTEUR_LIB = 160, 44
LARGEUR_GRAPHE = int(2 * (RX_LIBELLE + LARGEUR_LIB / 2)) + 8
HAUTEUR_GRAPHE = int(2 * (RY_LIBELLE + HAUTEUR_LIB / 2)) + 8
ECART_DEG = 1.2                    # vide entre deux secteurs
# paliers (en part de l'échelle du poste) : rouge < 25 %, orange < 50, jaune < 75, vert < 95, vert foncé au-delà
# (teintes des pastilles Pour / Contre)
BORNES = [0.25, 0.50, 0.75, 0.95, 1.0]
COULEURS = [(0.85, 0.27, 0.17), (0.88, 0.41, 0.17), (0.91, 0.78, 0.26), (0.34, 0.65, 0.15), (0.04, 0.42, 0.18)]
# vue Moneyball : polygone + Projets (Large, fiche_joueur_plus) masqués, Pour / Contre du skin recopiés à leur place
COLONNE_POLYGONE = "AttributeSpiderChartExpanded"
POUR_CONTRE = "UIPickerPourContre"
CLASSE_MASQUE = "uipicker-mb-masque"
CLASSE_PC = "uipicker-mb-pourcontre"
CLASSE_ECRASE = "uipicker-mb-ecrase"     # enveloppes (SIVisible…) vidées : hauteur 0, sans flex-grow
DISPLAY = 131081

# v18 (le joueur : « mieux afficher les mots, plus arrondi, lisible, qu'on voie quelle stat va avec quel genre ») :
# genre de chaque stat -> couleur de sa pastille (hors des teintes rouge-vert des paliers) + légende sous la pizza
GENRES = [("Attaque", (0.95, 0.42, 0.62)), ("Création", (0.33, 0.62, 0.98)), ("Défense", (0.68, 0.50, 0.98)),
          ("Physique", (0.30, 0.80, 0.82)), ("Gardien", (0.85, 0.85, 0.85))]
GENRE = {"xg": 0, "tc": 0, "tcp": 0, "xa": 1, "prog": 1, "pas": 1, "pasp": 1, "cenp": 1, "dri": 1,
         "rec": 2, "tac": 2, "tacp": 2, "int": 2, "tet": 2, "spr": 3, "xgev": 4, "arr": 4, "arrp": 4,
         "xgt": 0, "perte": 1, "dist": 3, "tetp": 2, "enc": 4, "buts": 0, "tirs": 0, "pd": 1, "pcl": 1,
         "occ": 1, "press": 2, "pressr": 2, "tacd": 2, "degag": 2, "tcon": 2, "blocs": 2}

# stats : clé -> (chemin sous player, libellé, pourcentage ?)
STATS = {
    "xg": ("NonPenaltyExpectedGoalsPer90", "xG hors pén./90", False),
    "xa": ("ExpectedAssistsPer90", "xA/90", False),
    "tc": ("ShotsOnTargetPer90", "Tirs cadrés/90", False),
    "tcp": ("ShotsOnTargetPercentage", "% tirs cadrés", True),
    "dri": ("DribblesMadePer90", "Dribbles réussis/90", False),
    "prog": ("ProgressivePassesPer90", "Passes progressives/90", False),
    "pas": ("PassCompletedPer90", "Passes réussies/90", False),
    "pasp": ("PassCompletionPercentage", "% passes réussies", True),
    "cenp": ("CrossCompletionPercentage", "% centres réussis", True),
    "rec": ("PossessionWonPer90", "Ballons récupérés/90", False),
    "tac": ("TacklesCompletedPer90", "Tacles réussis/90", False),
    "tacp": ("TackleCompletionPercentage", "% tacles réussis", True),
    "int": ("InterceptionsPer90", "Interceptions/90", False),
    "tet": ("KeyHeadersPer90", "Têtes clés/90", False),
    "spr": ("SprintsPer90", "Sprints/90", False),
    "xgev": ("ExpectedGoalsPreventedPer90", "xG évités/90", False),
    "arr": ("TotalSavesPer90", "Arrêts/90", False),
    "arrp": ("TotalSavePercentage", "% arrêts", True),
    # v27 (le joueur : « toutes les stats comme dans le screen ») : vues dans les modèles de FM (SeasonStats.*), pas
    # encore vues en jeu sur person. : liste seulement
    "xgt": ("ExpectedGoalsPer90", "xG/90", False),
    "perte": ("PossessionLostPer90", "Possession perdue/90", False),
    "dist": ("DistanceRanPer90", "Distance/90", False),
    "tetp": ("HeaderCompletionPercentage", "% têtes gagnées", True),
    "enc": ("ConcededPer90", "Buts encaissés/90", False),
    # v28 : v27 VUE, sonde : ces noms répondent sur person. (Merrifield : buts 1,33, PD 0,51, tirs 3,44, passes clés
    # 2,16, occasions 1,28, dégagements 0,48, tirs contrés 0,16, contres 1,06, tacles décisifs 0, pressings 8,58 /
    # 2,06) ; FoulsPer90 et SavesHeldPercentage vides (retirés) ; têtes gagnées /90 : aucun nom ne répond
    "buts": ("GoalsPer90", "Buts/90", False),
    "tirs": ("ShotsPer90", "Tirs/90", False),
    "pd": ("AssistsPer90", "Passes décisives/90", False),
    "pcl": ("KeyPassesPer90", "Passes clés/90", False),
    "occ": ("ChancesCreatedPer90", "Occasions créées/90", False),
    "press": ("PressuresAttemptedPer90", "Pressings tentés/90", False),
    "pressr": ("PressuresCompletedPer90", "Pressings réussis/90", False),
    "tacd": ("KeyTacklesPer90", "Tacles décisifs/90", False),
    "degag": ("ClearancesPer90", "Dégagements/90", False),
    "tcon": ("ShotsBlockedDefendingPer90", "Tirs contrés/90", False),
    "blocs": ("BlocksPer90", "Contres/90", False),
}
# v27 : maxima de la liste pour les stats hors des postes ; v37 : stats où « moins = mieux » : pastilles inversées
# (0 = toutes pleines, maximum ou plus = toutes vides)
MAX_HORS_POSTES = {"xgt": .7, "perte": 20, "dist": 13, "tetp": 80, "enc": 2.5, "buts": .8, "tirs": 4, "pd": .4,
                   "pcl": 2.5, "occ": 1.5, "press": 12, "pressr": 4, "tacd": .5, "degag": 5, "tcon": .8, "blocs": 2}
MOINS_MIEUX = ("perte", "enc")
# postes : (libellé du bouton, [(stat, maximum)]) ; 0 = Tous
POSTES = [
    ("Tous", [("xg", .6), ("xa", .35), ("tc", 1.6), ("dri", 3), ("prog", 8), ("pas", 60), ("pasp", 92), ("rec", 10),
              ("tac", 3), ("int", 3), ("tet", 4), ("spr", 25)]),
    ("GB", [("xgev", .3), ("arr", 4.5), ("arrp", 80), ("pas", 35), ("pasp", 90), ("prog", 4)]),
    ("D (C)", [("pas", 70), ("pasp", 93), ("prog", 7), ("rec", 11), ("tac", 3), ("tacp", 85), ("int", 3.5),
               ("tet", 5), ("dri", 1.2), ("xg", .12)]),
    ("D (D/G)", [("xa", .25), ("cenp", 40), ("dri", 2.5), ("prog", 7), ("pas", 55), ("pasp", 88), ("rec", 10),
                 ("tac", 3.5), ("int", 2.5), ("spr", 28)]),
    ("DL (D/G)", [("xg", .2), ("xa", .3), ("cenp", 40), ("dri", 3), ("prog", 7), ("pasp", 86), ("rec", 10),
                  ("tac", 3), ("spr", 30), ("tc", .8)]),
    ("MD", [("xa", .2), ("prog", 10), ("pas", 80), ("pasp", 93), ("rec", 12), ("tac", 3.5), ("tacp", 85),
            ("int", 3.5), ("tet", 3), ("dri", 2)]),
    ("M (C)", [("xg", .3), ("xa", .3), ("tc", 1), ("dri", 2.5), ("prog", 9), ("pas", 70), ("pasp", 91), ("rec", 10),
               ("tac", 3), ("int", 2.5), ("spr", 28)]),
    ("M (D/G)", [("xg", .35), ("xa", .35), ("tc", 1.2), ("dri", 3.5), ("cenp", 40), ("prog", 7), ("pasp", 85),
                 ("rec", 9), ("tac", 2.5), ("spr", 30)]),
    ("MO (C)", [("xg", .45), ("xa", .45), ("tc", 1.8), ("tcp", 55), ("dri", 3.5), ("prog", 8), ("pas", 50),
                ("pasp", 86), ("rec", 7), ("spr", 28)]),
    ("MO (D/G)", [("xg", .55), ("xa", .4), ("tc", 1.8), ("tcp", 55), ("dri", 4.5), ("cenp", 40), ("prog", 6),
                  ("pasp", 82), ("rec", 6), ("spr", 32)]),
    ("BT", [("xg", .75), ("tc", 2.2), ("tcp", 60), ("xa", .25), ("dri", 2.5), ("tet", 5), ("pas", 30), ("pasp", 80),
            ("rec", 6), ("spr", 28)]),
]

# 2026-12-13 (le joueur : « il faut traduire tout le Moneyball ») : textes affichés dans la langue du skin. Les tables
# ci-dessus gardent le français (clés, comparaisons) ; texte_fixe traduit au moment de poser (aussi en MAJUSCULES et
# sans « /90 », comme les titres et libellés de la liste). Même table en Rust (moneyball.rs, TEXTES).
TRAD = {}


def T(fr, en):
    TRAD[fr] = langue.texte(fr, en)


T("Attaque", "Attack")
T("Création", "Creation")
T("Défense", "Defence")
T("Physique", "Physical")
T("Gardien", "Goalkeeper")
T("Possession", "Possession")
T("xG hors pén./90", "Non-penalty xG/90")
T("Tirs cadrés/90", "Shots on target/90")
T("% tirs cadrés", "% shots on target")
T("Dribbles réussis/90", "Dribbles completed/90")
T("Passes progressives/90", "Progressive passes/90")
T("Passes réussies/90", "Passes completed/90")
T("% passes réussies", "% passes completed")
T("% centres réussis", "% crosses completed")
T("Ballons récupérés/90", "Possession won/90")
T("Tacles réussis/90", "Tackles completed/90")
T("% tacles réussis", "% tackles completed")
T("Interceptions/90", "Interceptions/90")
T("Têtes clés/90", "Key headers/90")
T("Sprints/90", "Sprints/90")
T("xG évités/90", "xG prevented/90")
T("Arrêts/90", "Saves/90")
T("% arrêts", "% saves")
T("Possession perdue/90", "Possession lost/90")
T("Distance/90", "Distance/90")
T("% têtes gagnées", "% headers won")
T("Buts encaissés/90", "Goals conceded/90")
T("Buts/90", "Goals/90")
T("Tirs/90", "Shots/90")
T("Passes décisives/90", "Assists/90")
T("Passes clés/90", "Key passes/90")
T("Occasions créées/90", "Chances created/90")
T("Pressings tentés/90", "Pressures attempted/90")
T("Pressings réussis/90", "Pressures completed/90")
T("Tacles décisifs/90", "Key tackles/90")
T("Dégagements/90", "Clearances/90")
T("Tirs contrés/90", "Shots blocked/90")
T("Contres/90", "Blocks/90")
T("Tous", "All")
T("GB", "GK")
T("D (C)", "D (C)")
T("D (D/G)", "D (R/L)")
T("DL (D/G)", "WB (R/L)")
T("MD", "DM")
T("M (C)", "M (C)")
T("M (D/G)", "M (R/L)")
T("MO (C)", "AM (C)")
T("MO (D/G)", "AM (R/L)")
T("BT", "ST")
T("Efficacité tactique", "Tactical effectiveness")
T("Entraînement individuel", "Individual training")
T("Mode Moneyball : pas d'attributs. Les stats /90 du joueur sont sur sa fiche.",
  "Moneyball mode: no attributes. The player's per-90 stats are on their profile.")


def traduit(texte):
    """texte posé en jeu dans la langue du skin (TRAD ; aussi en majuscules ou sans « /90 »)"""
    if texte in TRAD:
        return TRAD[texte]
    for fr, tr in TRAD.items():
        if fr.upper() == texte:
            return tr.upper()
        if "/90" in fr and fr.replace("/90", "") == texte:
            return tr.replace("/90", "")
    return texte

# StylePropertyId d'Unity (types : 1 mot-clé, 2 nombre, 3 dimension, 4 couleur, 7 énumération)
P = {"position": (131102, 7), "left": (131089, 3), "top": (131104, 3), "right": (131103, 3), "bottom": (131080, 3),
     "width": (131105, 3), "height": (131087, 3), "margin-left": (131091, 3), "margin-top": (131093, 3),
     "margin-bottom": (131090, 3), "padding-left": (131099, 3), "padding-right": (131100, 3),
     "margin-right": (131092, 3), "padding-top": (131101, 3), "padding-bottom": (131098, 3),
     "flex-direction": (131083, 7), "flex-grow": (131084, 2), "flex-shrink": (131085, 2),
     "justify-content": (131088, 7), "align-items": (131073, 7), "overflow": (458768, 7),
     "background-color": (458752, 4), "min-width": (131097, 3), "min-height": (131096, 3),
     "border-top-width": (131079, 3), "border-bottom-width": (131076, 3), "border-left-width": (131077, 3),
     "border-right-width": (131078, 3), "border-bottom-color": (458758, 4), "border-left-color": (458761, 4),
     "border-right-color": (458762, 4), "border-top-color": (458763, 4),
     "border-top-left-radius": (458764, 3), "border-top-right-radius": (458765, 3),
     "border-bottom-left-radius": (458759, 3), "border-bottom-right-radius": (458760, 3), "font-size": (65537, 3)}
ROTATE = 327680


def px(v):
    return {"unit": 1, "value": float(v)}


def pc(v):
    return {"unit": 2, "value": float(v)}


def regle(st, t, r, css, rotate=None, echelle=None):
    """style intégré à nous (remplace celui recopié)"""
    props = []
    for k, v in css.items():
        pid, ty = P[k]
        if ty == 3 and not isinstance(v, dict):
            v = px(v)
        props.append((pid, "", [(ty, v)]))
    if rotate is not None:
        props.append((ROTATE, "", [(3, {"unit": 5, "value": float(rotate)})]))
    if echelle is not None:
        props.append((SCALE, "", [(2, float(echelle)), (2, float(echelle))]))
    t.elem(r)["m_RuleIndex"] = st.add_rule(props)


def bordure(largeur, couleur):
    out = {}
    for c in ("top", "bottom", "left", "right"):
        out[f"border-{c}-width"] = largeur
        out[f"border-{c}-color"] = couleur
    return out


def rond(rayon=9999):
    return {f"border-{c}-radius": rayon for c in ("top-left", "top-right", "bottom-left", "bottom-right")}


def regle_classe(st, classe, props):
    """règle « .classe { … } » dans la feuille du modèle (comme kinito_cartes_jeunes.regle_selecteurs)"""
    idx = st.add_rule(list(props) + [(-1, REPERE, [(2, float(VERSION))])])
    st.sh["m_Rules"][idx]["m_ComplexSelectors"] = [{"m_Specificity": 11, "ruleIndex": idx, "m_Selectors": [
        {"m_Parts": [{"m_Value": classe, "m_Type": 3}], "m_PreviousRelationship": 0}]}]


def neutraliser_regles(st):
    """nos anciennes règles à sélecteurs : sans sélecteur = sans effet (pas de renumérotation de la feuille)"""
    for rg in st.sh["m_Rules"]:
        if any(p.get("m_CustomName") == REPERE for p in rg["m_Properties"]) and rg.get("m_ComplexSelectors"):
            rg["m_ComplexSelectors"] = []
            st.changed = True


def attacher_feuille(t, r):
    ref = {"m_FileID": 0, "m_PathID": t.tt["inlineSheet"]["m_PathID"]}
    feuilles = t.elem(r).setdefault("m_Stylesheets", [])
    if ref not in feuilles:
        feuilles.append(ref)


# ---------- arguments des fonctions ----------
def _chemin(p):
    p = p.encode()
    return b"\x01" + _enc_varint(len(p)) + p


def _vf(sd, cle):
    """fonction d'une liaison : TextBinding / Binding -> m_visualFunction ; BindFunction / …InitFunc -> elle-même"""
    b = sd[cle]
    return b["m_visualFunction"] if "m_visualFunction" in b else b


def args_de(sd, cle):
    return decode_args(_vf(sd, cle)["m_inputs"]["m_variable"]["m_argumentBytes"])


def poser_args(sd, cle, args):
    _vf(sd, cle)["m_inputs"]["m_variable"]["m_argumentBytes"] = encode_args(args)


def remplacer_chemin_texte(sd, ancien, nouveau):
    """chemin du TranslationArg d'un SIText f97abdf5 (« … [%fraction#1-1.2] » + liste d'arguments)"""
    args = args_de(sd, "TextBinding")
    a, n = ancien.encode(), nouveau.encode()
    for x in args:
        old = _enc_varint(len(a)) + a
        if old in x[1]:
            x[1] = x[1].replace(old, _enc_varint(len(n)) + n)
            poser_args(sd, "TextBinding", args)
            return True
    return False


# ---------- sources ----------
def trouver(s, pred):
    return next((r for r in s.walk() if pred(r)), None)


def fn_de(s, r, cle):
    b = s.sd(r).get(cle)
    if not isinstance(b, dict):
        return ""
    return (_vf(s.sd(r), cle).get("m_target") or {}).get("m_guid") or ""


def texte_avec(s, r, morceau):
    b = s.sd(r).get("TextBinding")
    if not isinstance(b, dict) or b.get("m_kind") != 2:
        return False
    return morceau.encode() in bytes(b["m_visualFunction"]["m_inputs"]["m_variable"]["m_argumentBytes"])


def sources():
    out = {}
    s = src_tree(SRC_JAUGE)
    out["jauge"] = s and (s, trouver(s, lambda r: typ(s, r).endswith("SIRadialGauge")
                                     and fn_de(s, r, "BindFunction") == FN_JAUGE))
    s = src_tree(SRC_ECHELLE)
    out["echelle"] = s and (s, trouver(s, lambda r: typ(s, r).endswith("SIStyleSetter")
                                       and fn_de(s, r, "BindFunction") == FN_ECHELLE))
    s = src_tree(SRC_NOMBRE)
    out["nombre"] = s and (s, trouver(s, lambda r: typ(s, r).endswith("SIText")
                                      and texte_avec(s, r, "PossessionWonPer90")))
    s = src_tree(SRC_POURCENT)
    out["pourcent"] = s and (s, trouver(s, lambda r: typ(s, r).endswith("SIText")
                                        and texte_avec(s, r, "PassCompletionPercentage")))
    s = src_tree(SRC_NOMBRE)
    out["entier"] = s and (s, trouver(s, lambda r: typ(s, r).endswith("SIText")
                                      and texte_avec(s, r, SRC_ENTIER_CHEMIN)))
    s = src_tree(SRC_BOUTONS)
    out["groupe"] = s and (s, trouver(s, lambda r: typ(s, r).endswith("ButtonGroup")))
    out["bouton"] = s and (s, trouver(s, lambda r: typ(s, r).endswith("SIButton")
                                      and any(typ(s, k).endswith("SIText") for k in s.children(r))))
    # FM 27.2 : la fiche d'origine n'a plus #IsGoalkeeper ni d'élément BindingVariables ; la fiche du jeu ne les avait
    # que par une ancienne pizza -> installation neuve = plus de pizza (2026-12-13). Secours : modèles qui les ont.
    for m in (SRC_AIGUILLAGE, "AttributesTableTemplate"):
        s = src_tree(m)
        out["aiguillage"] = s and (s, trouver(s, lambda r: typ(s, r).endswith("BindableSwitchElement")
                                              and s.name(r) == "IsGoalkeeper"))
        if out["aiguillage"] and out["aiguillage"][1] is not None:
            break
    for m in (SRC_AIGUILLAGE, "PlayerRecommendationsMainBlock"):   # celui de fiche_joueur_plus
        s = src_tree(m)
        out["variables"] = s and (s, trouver(s, lambda r: typ(s, r) == "SI.Bindable.BindingVariables"))
        if out["variables"] and out["variables"][1] is not None:
            break
    s = src_tree(SRC_REGLEUR)
    out["regleur"] = s and (s, trouver(s, lambda r: typ(s, r).endswith("BindingSetter")
                                       and isinstance(s.sd(r).get("BindFunction"), list)
                                       and any((f.get("m_target") or {}).get("m_guid") == FN_REGLER_SI
                                               for f in s.sd(r)["BindFunction"])))
    manque = [k for k, v in out.items() if not v or v[1] is None]
    return out, manque


def copie(t, src, parent, index=None, avec_enfants=False, garder_classes=False):
    s, r = src
    if avec_enfants:
        n = t.clone(r, parent, index, src=s)
        copy_usings(t, s, r)
    else:
        n = t.clone(r, parent, index, src=s)
        for c in list(t.children(n)):
            t.remove(c)
    no_styles(t, n)
    t.sd(n)["name"] = ""
    if not garder_classes:
        t.elem(n)["m_Classes"] = []
    return n


CLASSE_SURVOL = "uipicker-mb-survol"   # v38 : textes qui gardent le survol (sans_souris les laisse en Position)


def survol_entier(t, r):
    """v38 (le joueur : « partout où il y a le …, le texte entier au survol ») : réglage de FM
    DisplayTooltipWhenElided (comme entete_tuile / Kinito) ; le texte reçoit le survol (pickingMode Position)"""
    sd = t.sd(r)
    for k in ("DisplayTooltipWhenElided", "displayTooltipWhenElided"):
        sd[k], sd[k + "_UxmlAttributeFlags"] = 1, 1
    sd["pickingMode"], sd["pickingMode_UxmlAttributeFlags"] = 0, 1
    cl = t.elem(r).get("m_Classes") or []
    if CLASSE_SURVOL not in cl:
        t.elem(r)["m_Classes"] = cl + [CLASSE_SURVOL]


def texte_fixe(t, src, parent, texte, classes):
    texte = traduit(texte)
    r = copie(t, src, parent)
    sd = t.sd(r)
    sd["TextBinding"] = copy.deepcopy(sd["TextBinding"])
    sd["TextBinding"]["m_kind"] = 0
    sd["TextBinding"]["m_direct"]["Path"]["m_path"] = ""
    sd["TextBinding_UxmlAttributeFlags"] = 1
    sd["text"], sd["text_UxmlAttributeFlags"], sd["DebugDisplay"] = texte, 1, texte
    t.elem(r)["m_Classes"] = list(classes)
    return r


def texte_chemin(t, src, parent, chemin, classes):
    r = copie(t, src, parent)
    sd = t.sd(r)
    sd["TextBinding"] = copy.deepcopy(sd["TextBinding"])
    sd["TextBinding"]["m_kind"] = 1
    sd["TextBinding"]["m_direct"]["Path"]["m_path"] = chemin
    sd["TextBinding_UxmlAttributeFlags"] = 1
    t.elem(r)["m_Classes"] = list(classes)
    return r


# ---------- construction ----------
def cible(t):
    """vue attributs de la fiche : enfant [0] de l'aiguillage polygonselected"""
    sw = next((r for r in t.walk() if typ(t, r).endswith("BindableSwitchElement")
               and (t.binding(r) or "").lower() == "polygonselected"), None)
    if sw is None or not t.children(sw):
        return None
    return t.children(sw)[0]


CLASSE_COL_LARGE = "uipicker-mb-col-large"   # v24 : colonne de droite élargie (repère pour la remettre au retrait)
LARGEUR_COL_FM_PLUS = 400                     # fiche_joueur_plus.LARGEUR_COLONNE (max-width d'origine)
LARGEUR_COL_MOYEN = 460                       # v24 : Moyen, efficacité + progression


CHOIX_POLYGONE = "polygonselected"
CLASSE_LISTE_FORCEE = "uipicker-mb-liste-forcee"   # v36 : repère des liaisons forcées (les rendre au retrait)


def forcer_liste(t):
    """v36 (le joueur : « certains ont toujours le polygone ») : le choix liste / polygone de FM (polygonselected) est
    gardé chez chacun ; ceux qui avaient le polygone ne voyaient pas la vue liste (où est la pizza). Chaque liaison
    directe sur polygonselected -> const.False (= vue liste toujours), comme kinito_consignes_essai."""
    n = 0
    for r in t.walk():
        sd = t.sd(r)
        b = sd.get("Binding") if isinstance(sd, dict) else None
        if not isinstance(b, dict) or b.get("m_kind") != 1:
            continue
        if (b["m_direct"]["Path"]["m_path"] or "").lower() != CHOIX_POLYGONE:
            continue
        sd["Binding"] = copy.deepcopy(b)
        sd["Binding"]["m_direct"]["Path"]["m_path"] = "const.False"
        cl = t.elem(r).get("m_Classes") or []
        if CLASSE_LISTE_FORCEE not in cl:
            t.elem(r)["m_Classes"] = cl + [CLASSE_LISTE_FORCEE]
        n += 1
    return n


def rendre_choix(t):
    """retrait : les liaisons forcées par forcer_liste reprennent polygonselected"""
    n = 0
    for r in t.walk():
        cl = t.elem(r).get("m_Classes") or []
        if CLASSE_LISTE_FORCEE not in cl:
            continue
        sd = t.sd(r)
        sd["Binding"] = copy.deepcopy(sd["Binding"])
        sd["Binding"]["m_direct"]["Path"]["m_path"] = CHOIX_POLYGONE
        t.elem(r)["m_Classes"] = [c for c in cl if c != CLASSE_LISTE_FORCEE]
        n += 1
    return n


def retirer_ecran(t, st=None):
    rendu = rendre_choix(t)
    for r in t.walk():
        cl = t.elem(r).get("m_Classes") or []
        if CLASSE_COL_LARGE in cl and st is not None:
            t.styles = st
            st.style(t, r, {"max-width": LARGEUR_COL_FM_PLUS})
            t.elem(r)["m_Classes"] = [c for c in cl if c != CLASSE_COL_LARGE]
    old = [r for r in t.walk() if t.name(r) == NOM or CLASSE_PC in (t.elem(r).get("m_Classes") or [])]
    caches = [r for r in t.walk() if {CLASSE_CACHE, CLASSE_MASQUE, CLASSE_ECRASE} & set(t.elem(r).get("m_Classes") or [])]
    for r in caches:
        t.elem(r)["m_Classes"] = [c for c in t.elem(r)["m_Classes"] if c not in (CLASSE_CACHE, CLASSE_MASQUE, CLASSE_ECRASE)]
    for r in old:
        t.remove(r)
    return bool(old or caches or rendu)


def ranger_entrainement(t, st, carte_):
    """v34 (le joueur : « display ça un peu mieux », menus l'un sur l'autre) : terrain des postes masqué (déjà à
    gauche de la fiche), menus en grille 2 x 2 : rôles avec / sans ballon, puis priorité / intensité"""
    def poser(r, props):
        t.elem(r)["m_RuleIndex"] = st.add_rule(props)
    for r in [r for r in t.walk(carte_) if t.name(r) == "Position"]:
        poser(r, [(DISPLAY, "", [(1, 6)])])
    # v35 (le joueur : « prends un espace plus correct, que ça remplisse ») : toute la hauteur de la carte (chaîne
    # jusqu'aux menus en flex-grow, lignes étirées, menus centrés) et menus sur toute la largeur de leur case
    for dd in [r for r in t.walk(carte_) if t.name(r) == "Dropdowns"]:
        a = dd
        while a in t.parent and a != carte_:
            a = t.parent[a]
            if a != carte_:
                st.style(t, a, {"flex-grow": 1})
        poser(dd, [(P["flex-direction"][0], "", [(7, "row")]), (FLEX_WRAP, "", [(7, "wrap")]),
                   (ALIGN_CONTENT, "", [(7, "stretch")]), (P["flex-grow"][0], "", [(2, 1.0)]),
                   (P["width"][0], "", [(3, pc(100))]),
                   (P["padding-left"][0], "", [(3, px(0))]), (P["padding-right"][0], "", [(3, px(0))])])
        for k in t.children(dd):
            ligne = t.name(k) == "positions"
            poser(k, [(P["width"][0], "", [(3, pc(100 if ligne else 50))]),
                      (P["padding-right"][0], "", [(3, px(0 if ligne else 8))]),
                      (P["justify-content"][0], "", [(7, "center")]),
                      (P["align-items"][0], "", [(7, "stretch")]), (P["flex-shrink"][0], "", [(2, 0.0)])])
            if ligne:   # rôles avec / sans ballon : menus sur toute la largeur de leur moitié
                for kk in t.children(k):
                    st.style(t, kk, {"flex-grow": 1})
                    t.elem(kk)["m_Classes"] = [c for c in t.elem(kk).get("m_Classes") or []
                                               if c not in ("align-items-start", "width-50-percent")]
            else:
                t.elem(k)["m_Classes"] = [c for c in t.elem(k).get("m_Classes") or [] if c != "align-items-start"]


def pour_contre_a_droite(t, st, src):
    """Large : polygone + Projets (fiche_joueur_plus) masqués, colonne Pour / Contre (celle du Medium) recopiée après"""
    # v8 : le polygone + Projets visibles en Large = SIVisible (avec FMSpiderChart, sans Pour / Contre) enfant de
    # AttributeSpiderChartExpanded ; la ligne d'Infos (UIPickerLignePolygone) n'est plus touchée (v7 : Infos écrasé)
    col = next((r for r in t.walk() if t.name(r) == COLONNE_POLYGONE), None)
    pc_src = next((r for r in t.walk() if t.name(r) == POUR_CONTRE), None)
    if col is None or pc_src is None:
        return False

    # v11 : TOUT ce que la colonne contenait est masqué (v10 : joueur pas suivi = autre variante, polygone + Projets
    # restés) ; plus les variantes polygone de la ligne d'Infos (autres options de fiche_joueur_plus). Seule notre
    # copie des Pour / Contre reste (elle montre aussi « Demandez un rapport » + Observer le joueur sans rapport).
    blocs = list(t.children(col))
    ligne = next((r for r in t.walk() if t.name(r) == "UIPickerLignePolygone"), None)
    if ligne is not None:
        blocs += [r for r in t.children(ligne) if "uipicker-si-polygone" in (t.elem(r).get("m_Classes") or [])]
        attacher_feuille(t, ligne)
    regle_classe(st, CLASSE_MASQUE, [(DISPLAY, "", [(1, 6)])])   # display: none (mot-clé None = 6)
    regle_classe(st, CLASSE_ECRASE, [(P["flex-grow"][0], "", [(2, 0.0)]), (P["flex-shrink"][0], "", [(2, 1.0)]),
                                     (P["height"][0], "", [(3, px(0))]), (P["min-height"][0], "", [(3, px(0))]),
                                     (131082, "", [(2, 0.0)])])

    # v12 : un SIVisible remet lui-même son display (style en ligne) -> notre règle de classe n'y fait rien (v11 :
    # polygone + Projets revenus). On masque donc le premier élément « simple » sous les SIVisible / variables.
    def masquer(r):
        tp = typ(t, r)
        if tp.endswith("SIVisible") or tp.endswith("BindingVariables") or tp.endswith("BindingRemapper"):
            # v15 : l'enveloppe vide gardait son flex-grow -> moitié de la colonne vide au-dessus des Pour / Contre
            cl = t.elem(r).get("m_Classes") or []
            if CLASSE_ECRASE not in cl:
                t.elem(r)["m_Classes"] = cl + [CLASSE_ECRASE]
            for k in t.children(r):
                masquer(k)
            return
        cl = t.elem(r).get("m_Classes") or []
        if CLASSE_MASQUE not in cl:
            t.elem(r)["m_Classes"] = cl + [CLASSE_MASQUE]
    for r in blocs:
        masquer(r)
    for r in list(t.walk()):   # sécurité : chaque polygone (FMSpiderChart) de la fiche, où qu'il soit
        if typ(t, r).endswith("FMSpiderChart"):
            masquer(r)
    attacher_feuille(t, col)
    # v22 (le joueur : « en Moyen seulement : efficacité tactique et progression à la place des Pour / Contre de
    # droite ; la tuile en haut à droite reste ») : aiguillage sur l'affichage, Large / Small = Pour / Contre comme avant
    sw = copie(t, src["aiguillage"], col)
    sd = t.sd(sw)
    sd["Binding"] = copy.deepcopy(sd["Binding"])
    sd["Binding"]["m_kind"] = 1
    sd["Binding"]["m_direct"]["Path"]["m_path"] = MODE
    if "AlwaysInstantiate" in sd:
        sd["AlwaysInstantiate"] = 0
    t.elem(sw)["m_Classes"] = [CLASSE_PC]   # retiré avec tout son contenu (retirer_ecran)
    regle(st, t, sw, {"flex-grow": 1, "flex-direction": "column"})
    etat = {"efficacite": False, "progression": False}
    for mode in range(3):
        enfant = plain(t, sw, None, [])
        regle(st, t, enfant, {"flex-grow": 1, "flex-direction": "column"})
        if mode == 1:
            # v24 : colonne plus large en Moyen (max-width de fiche_joueur_plus relevé ; les autres modes gardent
            # leur contenu, la cale de 400 px les tient)
            regle(st, t, enfant, {"flex-grow": 1, "flex-direction": "column", "min-width": LARGEUR_COL_MOYEN})
            t.styles = st
            st.style(t, col, {"max-width": LARGEUR_COL_MOYEN})
            cl = t.elem(col).get("m_Classes") or []
            if CLASSE_COL_LARGE not in cl:
                t.elem(col)["m_Classes"] = cl + [CLASSE_COL_LARGE]
            etat = efficacite_progression(t, st, src, enfant)
            continue
        pc = copie(t, (t, pc_src), enfant, avec_enfants=True, garder_classes=True)
        # v13 : l'original était déjà masqué (v12) -> la copie héritait du masque : Pour / Contre disparus
        for r in t.walk(pc):
            t.elem(r)["m_Classes"] = [c for c in (t.elem(r).get("m_Classes") or [])
                                      if c not in (CLASSE_MASQUE, CLASSE_ECRASE)]
        # v10 : Pour et Contre à parts égales, chaque liste défile
        for r in t.walk(pc):
            nom = t.name(r)
            if nom in ("pros", "cons", "pros-list", "const-list", "cons-list"):
                cl = t.elem(r).get("m_Classes") or []
                t.elem(r)["m_Classes"] = cl + [c for c in ("flex-grow-class", "flex-basis-0") if c not in cl]
                if nom in ("pros", "cons") and t.elem(r).get("m_RuleIndex", -1) == -1:
                    regle(st, t, r, {"min-height": 0, "overflow": "hidden"})
    return etat


SRC_EFFICACITE = "PlayerReportHeader"                       # jauge + flèche d'efficacité tactique du joueur
ALIAS_JAUGE_EFFICACITE = "TacticalEffectivenessGaugeCell24px"
PROGRESSION = ("PlayerReportAbilityProgressReportBlock", "81d0009f9b5280245b7368f9c81b7501")   # alias, GUID
MODELE_ENTRAINEMENT = "PlayerIndividualTrainingOptionsBlock_4x4"   # v33 : à la place de la Progression (Moyen)
TYPE_ENTRAINEMENT = 1886139493   # type du paramètre training (PlayerAttributesAndCoachReportIndividualTrainingContent)
HAUTEUR_PROGRESSION = 190        # v24 : carte du bas, hauteur fixe (v23 : jusqu'à 260, prenait le reste)
HAUTEUR_TUILE_EFFICACITE = 150    # v24 : tuile 2x2 (en-tête Small : 4 x 30 = 120)
HAUTEUR_LIGNE_EFFICACITE = 38     # v24 : lignes du tableau (en-tête Small : 30)


def efficacite_progression(t, st, src, parent):
    """v23 (le joueur, v22 vue : jauge de l'en-tête + bloc « Postes » au lieu de la progression : « pas du tout ce
    que je voulais ») : les 2 cartes de l'en-tête Small (entete_tuile, gom30-gom64 / v30) recopiées telles quelles :
    Efficacité tactique (tuile 2x2 de FM + tableau des 4 notes DU joueur), puis Progression (tuile de FM, courbe
    dans un bandeau sombre)"""
    import entete_tuile as et
    out = {"efficacite": False, "progression": False}
    t.styles = st
    rm_model = next((r for r in t.walk() if typ(t, r).endswith("BindingRemapper")), None)
    if rm_model is None:
        return out
    titre = lambda dans, texte: texte_fixe(t, src["nombre"], dans, texte,
                                           ["body-xs-strong", "global-text-secondary", "margin-bottom-global-gap-small"])
    carte = lambda css: et.boite(t, parent, {"flex-shrink": 0, "align-self": "stretch", "overflow": "hidden",
                                             "padding-left": 8, "padding-right": 8, "padding-top": 6,
                                             "padding-bottom": 6, **css}, ["column-direction-normal"])
    # Efficacité tactique : même rangée que l'en-tête Small (2x2 à gauche, tableau à droite)
    # v24 (le joueur : « je veux bien le voir ») : la carte prend toute la hauteur au-dessus de Progression
    # v25 (le joueur, v24 vue : « on bouffe trop d'espace ») : carte à la hauteur de son contenu (plus étirée)
    cpe = carte({"margin-bottom": 6})
    titre(cpe, "Efficacité tactique")
    # v24 (le joueur, v23 vue : « un peu écrasée, prends plus de place de haut en bas, un peu plus de largeur ») :
    # tuile 2x2 EN HAUT sur toute la largeur, tableau des notes DESSOUS (plus côte à côte) ; colonne élargie
    rang = et.boite(t, cpe, {"flex-shrink": 0, "align-self": "stretch", "overflow": "hidden"},
                    ["column-direction-normal", "align-items-stretch"])
    ge = et.boite(t, rang, {"flex-shrink": 0, "align-self": "stretch", "overflow": "hidden"},
                  ["column-direction-normal"])
    de = et.boite(t, rang, {"flex-shrink": 0, "align-self": "stretch", "overflow": "hidden",
                            "justify-content": "center", "margin-top": 6}, ["column-direction-normal"])
    m1 = et.tuile_fm(t, ge, rm_model, et.MODELE_EFFICACITE,
                     {"team": ("person.Team", et.EQUIPE), "player": ("person", et.JOUEUR)}, tous=True)
    if not m1:
        # v25 (le joueur : « la jauge globale à droite du nom de la tac, et tu fais remonter le reste ») : la
        # jauge (ComponentElement autour de TacticalEffectivenessGaugeCell24px) passe dans la rangée du titre
        from elements import move
        jauge = next((r for r in t.walk(ge)
                      if t.elem(r).get("m_TemplateAlias") == ALIAS_JAUGE_EFFICACITE), None)
        rangee = next((r for r in t.walk(ge) if {"row-direction-normal", "margin-bottom-global-gap-regular"}
                       <= set(t.elem(r).get("m_Classes") or [])), None)
        if jauge is not None and rangee is not None:
            bloc = t.parent[jauge]
            move(t, bloc, rangee)
            t.styles.style(t, rangee, {"align-items": "center", "margin-bottom": 2})
            # v41 (2026-12-12, le joueur) : jauge de la tactique 10 px plus à gauche, alignée sur les 4 du dessous
            t.styles.style(t, bloc, {"margin-left": 12, "margin-right": 10, "flex-shrink": 0})
        else:
            m1 = "efficacité : jauge ou rangée du titre introuvable"
        for r in t.walk(ge):
            if t.name(r) == "player-section":
                t.styles.style(t, r, {"flex-grow": 0})
    ctx = et.remapper(t, rm_model, de, {"player": ("person", et.JOUEUR)}, ["align-self-stretch"])
    eff = "person.Team.TacticalEffectivenessForPlayer"
    n = et.TYPE_NOTE_EFFICACITE
    m2 = et.tuile_fm(t, ctx, rm_model, et.MODELE_EFFICACITE_TABLEAU,
                     {"effectiveness": (eff, et.TYPE_EFFICACITE), "tactic": ("person.Team.Tactic", et.TYPE_TACTIQUE),
                      "showheader": ("const.false", 0), "player": ("person", et.JOUEUR),
                      "overall": (f"{eff}.OverallEffectiveness", n),
                      "tacticalunderstanding": (f"{eff}.TacticalUnderstanding.OverallEffectiveness", n),
                      "playerability": (f"{eff}.PlayerAbility.OverallEffectiveness", n),
                      "playerbuyin": (f"{eff}.PlayerBuyIn.OverallEffectiveness", n),
                      "nextmatchinformation": (f"{eff}.NextMatchInformation.OverallEffectiveness", n)}, tous=True)
    if not m2:
        h = HAUTEUR_LIGNE_EFFICACITE
        for r in t.walk(de):
            if t.name(r) in et.EFFICACITE_LIGNES:
                t.styles.style(t, r, {"height": h, "min-height": h, "max-height": h})
        for r in [r for r in t.walk(de) if t.name(r) == "header" or (
                t.elem(r).get("m_TemplateAlias") or "") == "layout-divider-solid-horizontal"]:
            t.remove(r)
    out["efficacite"] = not m1 and not m2
    # v24 (le joueur : « progression collée en bas, y a pas grand-chose, juste un graph ») : hauteur fixe, en bas
    # v25 (le joueur : « remets un peu plus de hauteur à la progression ») : prend tout le reste, au moins 190 px
    # v33 (le joueur : « à droite, à la place de Progression, un bloc entraînement individuel ; vire Progression,
    # en Moyen seulement ») : tuile de FM des options d'entraînement individuel (rôles avec / sans ballon, priorité,
    # intensité), comme hors_defaut sous les attributs ; training = person.PlayerTraining
    cpp = carte({"flex-grow": 1, "flex-shrink": 1, "min-height": HAUTEUR_PROGRESSION})
    titre(cpp, "Entraînement individuel")
    m3 = et.tuile_fm(t, cpp, rm_model, MODELE_ENTRAINEMENT,
                     {"person": ("person", et.JOUEUR), "player": ("person", et.JOUEUR),
                      "team": ("person.Team", et.EQUIPE), "training": ("person.PlayerTraining", TYPE_ENTRAINEMENT)},
                     tous=True)
    if not m3:
        ranger_entrainement(t, st, cpp)
    out["progression"] = not m3
    return out


def secteur(t, st, src, graphe, k, n, chemin, maximum):
    """un secteur : calque plein cadre centré > cercle découpé (taille = valeur) > 4 anneaux de jauge"""
    calque = plain(t, graphe, None, [])
    regle(st, t, calque, {"position": "absolute", "left": 0, "top": 0, "width": LARGEUR_GRAPHE,
                          "height": HAUTEUR_GRAPHE, "justify-content": "center", "align-items": "center"})
    clip = copie(t, src["echelle"], calque)
    sd = t.sd(clip)
    args = args_de(sd, "BindFunction")
    for a in args:
        if a[0].startswith(b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]"):
            a[1] = _chemin(SUJET + chemin + FIN)
    singles = [a for a in args if a[0] == b"SI.VisualScripting.SingleVisualArg"]
    singles[0][1] = struct.pack("<f", 0.0)
    singles[1][1] = struct.pack("<f", DIAMETRE / maximum)
    for a in args:
        if a[0] == b"SI.VisualScripting.BooleanVisualArg":
            a[1] = b"\x00"
    poser_args(sd, "BindFunction", args)
    regle(st, t, clip, {"width": 0, "height": 0, "min-width": 0, "min-height": 0, "flex-shrink": 0,
                        "overflow": "hidden", **rond()})
    angle = k * 360.0 / n + ECART_DEG / 2
    for i in range(len(BORNES)):
        d = DIAMETRE * BORNES[i]
        j = copie(t, src["jauge"], clip)
        jd = t.sd(j)
        a = args_de(jd, "BindFunction")
        for x in a:
            if x[0].startswith(b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]"):
                x[1] = _chemin(VAR_ARC)
            elif x[0] == b"SI.VisualScripting.BooleanVisualArg":
                x[1] = b"\x00"
            elif x[0] == b"SI.VisualScripting.SingleVisualArg":
                x[1] = struct.pack("<f", float(ECHELLE_ARC))
        poser_args(jd, "BindFunction", a)
        if isinstance(jd.get("RadialGaugeInitFunc"), dict):
            ini = args_de(jd, "RadialGaugeInitFunc")
            ints = [x for x in ini if x[0] == b"SI.VisualScripting.Int32VisualArg"]
            if len(ints) == 3:
                ints[0][1], ints[1][1], ints[2][1] = struct.pack("<i", 0), struct.pack("<i", ECHELLE_ARC), struct.pack("<i", 0)
                poser_args(jd, "RadialGaugeInitFunc", ini)
        t.elem(j)["m_Classes"] = [f"uipicker-mb-bande-{i}"]
        regle(st, t, j, {"position": "absolute", "left": pc(50), "top": pc(50), "margin-left": -d / 2,
                         "margin-top": -d / 2, "width": d, "height": d}, rotate=angle)


def legende(t, st, src, graphe, k, n, chemin, libelle, pourcent):
    a = math.radians((k + 0.5) * 360.0 / n)
    cx, cy = LARGEUR_GRAPHE / 2 + RX_LIBELLE * math.sin(a), HAUTEUR_GRAPHE / 2 - RY_LIBELLE * math.cos(a)
    boite = plain(t, graphe, None, [])
    regle(st, t, boite, {"position": "absolute", "left": cx - LARGEUR_LIB / 2, "top": cy - HAUTEUR_LIB / 2,
                         "width": LARGEUR_LIB, "height": HAUTEUR_LIB, "align-items": "center",
                         "justify-content": "center"})
    # v18 : pastille arrondie à la couleur du genre de la stat
    cle = next((c for c, (ch, _, _) in STATS.items() if ch == chemin), None)
    r_, g_, b_ = GENRES[GENRE.get(cle, 4)][1]
    pastille = plain(t, boite, None, [])
    regle(st, t, pastille, {"align-items": "center", "padding-left": 10, "padding-right": 10, "padding-top": 3,
                            "padding-bottom": 4, "flex-shrink": 0,
                            "background-color": {"r": r_, "g": g_, "b": b_, "a": 0.13},
                            **bordure(1, {"r": r_, "g": g_, "b": b_, "a": 0.75}), **rond(12)})
    boite = pastille
    if cle in STATS_ENTIERES:
        v = texte_chemin(t, src["nombre"], boite, SUJET + chemin + FIN, [])
        ok = True
    elif pourcent:
        v = copie(t, src["pourcent"], boite)
        ok = remplacer_chemin_texte(t.sd(v), "allcomps.PassCompletionPercentage", SUJET + chemin + FIN)
    else:
        v = copie(t, src["nombre"], boite)
        ok = remplacer_chemin_texte(t.sd(v), "SeasonStats.PossessionWonPer90", SUJET + chemin + FIN)
    t.elem(v)["m_Classes"] = ["body-md-strong", "global-text-primary"]
    lib = texte_fixe(t, src["nombre"], boite, libelle, ["body-xs-regular", "global-text-secondary"])
    if TAILLE_VALEUR:   # v20 : textes plus petits (infobulle : « que ça tienne dans les carrés »)
        regle(st, t, v, {"font-size": TAILLE_VALEUR})
    if TAILLE_LIBELLE:
        regle(st, t, lib, {"font-size": TAILLE_LIBELLE})
    return ok


def sans_souris(t, racine):
    """v16 (le joueur : « la hitbox des boutons ») : tout sauf le sélecteur (ButtonGroup) ignore la souris
    (pickingMode 1) : graphe, légendes, préréglages de l'aiguillage ne passent plus devant les boutons"""
    boutons = set()
    for r in t.walk(racine):
        if typ(t, r).endswith("ButtonGroup"):
            boutons |= set(t.walk(r))
    for r in t.walk(racine):
        if CLASSE_SURVOL in (t.elem(r).get("m_Classes") or []):   # v38 : texte coupé, survol = texte entier
            continue
        if r not in boutons and t.sd(r) is not None:
            t.sd(r)["pickingMode"] = 1
            t.sd(r)["pickingMode_UxmlAttributeFlags"] = 1
        elif typ(t, r).endswith("SIButton"):   # boutons sans focus, comme les cases des bulles de FM
            t.sd(r)["focusable"] = 0
            t.sd(r)["focusable_UxmlAttributeFlags"] = 0


def pizza_modes(t, st, src, racine, modes, pieds=None, depart=True, liste=False):
    """v19 : une pizza par affichage (Large, Medium, Small) sous un aiguillage de FM sur le mode ; modes = [(échelle,
    sélecteur à droite)] x 3, ou None = une seule pizza"""
    if not modes:
        return pizza_postes(t, st, src, racine, pieds, depart, liste=liste)
    sw = copie(t, src["aiguillage"], racine)
    sd = t.sd(sw)
    sd["Binding"] = copy.deepcopy(sd["Binding"])
    sd["Binding"]["m_kind"] = 1
    sd["Binding"]["m_direct"]["Path"]["m_path"] = MODE
    if "AlwaysInstantiate" in sd:
        sd["AlwaysInstantiate"] = 0
    regle(st, t, sw, {"flex-grow": 1, "flex-direction": "column"})
    erreurs = 0
    for echelle, droite in modes:
        enfant = plain(t, sw, None, [])
        regle(st, t, enfant, {"flex-grow": 1, "flex-direction": "column"})
        erreurs += pizza_postes(t, st, src, enfant, pieds, depart, echelle, droite, liste)
    return erreurs


def dessin(t, st, src, pv, stats):
    """la pizza d'un poste (cercles, secteurs, légendes, séparateurs) dans pv ; renvoie le nombre de valeurs sans chemin"""
    n, erreurs = len(stats), 0
    for b in BORNES:   # repères : un cercle par palier
        d = DIAMETRE * b
        c = plain(t, pv, None, [])
        regle(st, t, c, {"position": "absolute", "left": LARGEUR_GRAPHE / 2 - d / 2,
                         "top": HAUTEUR_GRAPHE / 2 - d / 2, "width": d, "height": d,
                         **bordure(1, {"r": 1, "g": 1, "b": 1, "a": 0.16}), **rond()})
    for k, (cle, maximum) in enumerate(stats):
        chemin, libelle, pourcent = STATS[cle]
        secteur(t, st, src, pv, k, n, chemin, maximum)
        if not legende(t, st, src, pv, k, n, chemin, libelle, pourcent):
            erreurs += 1
    for k in range(n):   # séparateurs : trait du centre au bord, entre deux stats
        axe = plain(t, pv, None, [])
        regle(st, t, axe, {"position": "absolute", "left": LARGEUR_GRAPHE / 2 - 1,
                           "top": HAUTEUR_GRAPHE / 2 - DIAMETRE / 2, "width": 2, "height": DIAMETRE},
              rotate=k * 360.0 / n)
        trait = plain(t, axe, None, [])
        regle(st, t, trait, {"width": 2, "height": DIAMETRE / 2,
                             "background-color": {"r": 1, "g": 1, "b": 1, "a": 0.35}})
    return erreurs


def pizza_postes(t, st, src, racine, pieds=None, depart=True, echelle=1.0, droite=False, liste=False):
    """pizza + sélecteur de postes en haut (fiche et infobulle) ; renvoie le nombre de valeurs sans chemin.
    v19 : echelle = pizza réduite (taille de mise en page réduite aussi) ; droite = sélecteur en colonne à droite"""
    # variable du poste choisi, réglée à l'ouverture : GB si le joueur est gardien, sinon Tous
    vars_ = copie(t, src["regleur"], racine)
    sv = t.sd(vars_)
    sv["ValueVariables"] = [{"m_name": VAR_POSTE, "m_scopeValue": {"m_serializedData": "Int|0|"}},
                            {"m_name": "uipickermbzero", "m_scopeValue": {"m_serializedData": "Int|0|"}}]
    for i in range(len(DEPARTS) - 1):
        sv["ValueVariables"].append({"m_name": f"uipickermbd{i}", "m_scopeValue": {"m_serializedData": "Int|0|"}})
    for masque, bouton in DEPARTS:
        sv["ValueVariables"] += [{"m_name": f"uipickermbm{masque}", "m_scopeValue": {"m_serializedData": f"Int|{masque}|"}},
                                 {"m_name": f"uipickermbb{bouton}", "m_scopeValue": {"m_serializedData": f"Int|{bouton}|"}}]
    sv["ValueVariables_UxmlAttributeFlags"] = 1
    modele_fn = next(f for f in sv["BindFunction"] if f["m_target"]["m_guid"] == FN_REGLER_SI)
    fns = []
    # en chaîne, sans jamais LIRE la variable du poste (sinon chaque clic la remet : boucle, plantage)
    for i, (masque, bouton) in enumerate(DEPARTS):
        sinon = "uipickermbzero" if i == 0 else f"uipickermbd{i - 1}"
        dest = VAR_POSTE if i == len(DEPARTS) - 1 else f"uipickermbd{i}"
        fn = copy.deepcopy(modele_fn)
        args = decode_args(fn["m_inputs"]["m_variable"]["m_argumentBytes"])
        chemins_ = iter([f"uipickermbb{bouton}", sinon, dest, SUJET + "BestSinglePositionMask",
                         f"uipickermbm{masque}"])
        for a in args:
            if a[0].startswith(b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]"):
                a[1] = _chemin(next(chemins_))
            elif a[0].endswith(b"ComparisonOperator]"):
                a[1] = struct.pack("<i", 2)
            elif a[0] == b"SI.VisualScripting.BooleanVisualArg":
                a[1] = b"\x00"
        fn["m_inputs"]["m_variable"]["m_argumentBytes"] = encode_args(args)
        fns.append((masque, fn))
    sv["BindFunction"] = [fn for _, fn in fns] if depart else []
    sv["BindFunction_UxmlAttributeFlags"] = 1
    regle(st, t, vars_, {"flex-grow": 1, "flex-direction": "row" if droite else "column"})   # v14 : postes en haut
    plot = plain(t, vars_, None, [])
    regle(st, t, plot, {"flex-grow": 1, "align-items": "center", "justify-content": "center"})
    if echelle == 1.0:
        aig = copie(t, src["aiguillage"], plot)
        regle(st, t, aig, {"width": LARGEUR_GRAPHE, "height": HAUTEUR_GRAPHE, "flex-shrink": 0})
    else:   # v19 : cadre à la taille réduite, graphe dedans réduit autour de son centre
        lw, lh = LARGEUR_GRAPHE * echelle, HAUTEUR_GRAPHE * echelle
        zoom = plain(t, plot, None, [])
        regle(st, t, zoom, {"width": lw, "height": lh, "flex-shrink": 0})
        aig = copie(t, src["aiguillage"], zoom)
        regle(st, t, aig, {"position": "absolute", "left": (lw - LARGEUR_GRAPHE) / 2, "top": (lh - HAUTEUR_GRAPHE) / 2,
                           "width": LARGEUR_GRAPHE, "height": HAUTEUR_GRAPHE}, echelle=echelle)
    t.sd(aig)["Binding"]["m_kind"] = 1
    t.sd(aig)["Binding"]["m_direct"]["Path"]["m_path"] = VAR_POSTE
    # v18 : légende des genres (couleur des pastilles)
    # v20 (le joueur : « le sommaire en bas du carré ») : légende tout en bas du panneau (sous la pizza si sélecteur
    # à droite)
    genres = plain(t, plot if droite else vars_, None, [])
    regle(st, t, genres, {"flex-direction": "row", "justify-content": "center", "margin-top": 4, "margin-bottom": 6,
                          "flex-shrink": 0})
    for nom_genre, (r_, g_, b_) in GENRES:
        item = plain(t, genres, None, [])
        regle(st, t, item, {"flex-direction": "row", "align-items": "center", "margin-left": 6, "margin-right": 6})
        point = plain(t, item, None, [])
        regle(st, t, point, {"width": 9, "height": 9, "margin-right": 4,
                             "background-color": {"r": r_, "g": g_, "b": b_, "a": 1.0}, **rond(5)})
        texte_fixe(t, src["nombre"], item, nom_genre, ["body-xs-regular", "global-text-secondary"])
    erreurs = 0
    for libelle_poste, stats in POSTES:
        n = len(stats)
        pv = copie(t, src["variables"], aig)
        sd = t.sd(pv)
        arc = int(round(ECHELLE_ARC * (360.0 / n - ECART_DEG) / 360.0))
        sd["ValueVariables"] = [{"m_name": VAR_ARC, "m_scopeValue": {"m_serializedData": f"Int|{arc}|"}}]
        sd["ValueVariables_UxmlAttributeFlags"] = 1
        if "ReferenceVariables" in sd:
            sd["ReferenceVariables"] = []
        regle(st, t, pv, {"width": LARGEUR_GRAPHE, "height": HAUTEUR_GRAPHE})
        erreurs += dessin(t, st, src, pv, stats)
    # liste des postes
    # v14 (le joueur : « en haut partout, de gauche à droite ») : rangée au-dessus du graphe
    # v19 (droite) : colonne à droite, boutons l'un sous l'autre, pieds en dessous
    if droite:
        col = plain(t, vars_, None, [])
        regle(st, t, col, {"flex-direction": "column", "justify-content": "center", "align-items": "center",
                           "flex-shrink": 0, "padding-left": 6, "padding-right": 6})
    else:
        col = plain(t, vars_, 0, [])
        regle(st, t, col, {"flex-direction": "row", "justify-content": "center", "flex-shrink": 0, "padding-top": 6,
                           "margin-bottom": 4})
    grp = copie(t, src["groupe"], col)
    for cle in ("SelectionBinding", "CurrentSelectedIdBinding"):
        t.sd(grp)[cle] = {"m_path": VAR_POSTE}
        t.sd(grp)[cle + "_UxmlAttributeFlags"] = 1
    regle(st, t, grp, {"flex-direction": "column" if droite else "row", "flex-shrink": 0})
    for libelle_poste, _ in POSTES:
        b = copie(t, src["bouton"], grp, avec_enfants=True, garder_classes=True)
        t.sd(b)["Events"] = {"m_bytes": []}
        t.sd(b)["name"] = ""
        for c in list(t.children(b)):
            t.remove(c)
        texte_fixe(t, src["nombre"], b, libelle_poste, ["body-sm", "global-text-primary", "sitext-hover-cursor"])   # v40
        if droite:
            regle(st, t, b, {"margin-bottom": 3, "padding-left": 8, "padding-right": 8, "justify-content": "center",
                             "align-items": "center"})
        else:
            regle(st, t, b, {"margin-right": 4, "padding-left": 8, "padding-right": 8})
    # v20 (le joueur : « les pieds, mets-les en bas à droite partout ») : pieds de FM recopiés tels quels, calés
    # en bas à droite du panneau, hors de la mise en page (tous les affichages)
    if pieds is not None:
        p = copie(t, (t, pieds), vars_, avec_enfants=True, garder_classes=True)
        regle(st, t, p, {"position": "absolute", "right": 8, "bottom": 4, "width": 300})
    if liste:
        erreurs += vue_liste(t, st, src, vars_, plot, None if droite else genres, col)
    return erreurs


# v26 (le joueur, capture d'un autre skin « Season / Per 90 stats » : « ce genre d'affichage, SOUS les pizzas, un
# bouton qui permet de display les stats d'une autre façon ») : bouton Pizza / Stats sous la pizza ; Stats = liste en
# colonnes, chaque stat : libellé, 5 pastilles remplies selon la valeur (même fonction de FM que les secteurs : largeur
# = valeur x 5 pastilles / maximum), valeur /90. Maximum = le plus grand de nos postes (pas un percentile de la ligue).
VAR_VUE = "uipickermbvue"
NOM_BOUTON_VUE = "UIPickerMbBoutonVue"
ICONE_PIZZA = "data_display_radial-stepper_6_small_level-4"   # v39 : icônes de FM (FMImages_1x)
ICONE_STATS = "game-concepts-stats_small"
# v29 : colonnes = listes de groupes (Gardien sous Attaque : 3 colonnes au lieu de 4)
COLONNES_LISTE = [[("Attaque", ["buts", "xg", "xgt", "tirs", "tc", "tcp", "pd", "xa", "dri"]),
                   ("Gardien", ["xgev", "arr", "arrp", "enc"])],
                  [("Défense", ["press", "pressr", "rec", "tac", "tacp", "tacd", "int", "degag", "tcon", "blocs", "tet",
                                "tetp"])],
                  [("Possession", ["pas", "pasp", "prog", "pcl", "occ", "cenp", "perte", "spr", "dist"])]]
LARGEUR_VALEUR_LISTE = 46
MAX_LISTE = {c: max([mx for _, s in POSTES for k, mx in s if k == c] or [MAX_HORS_POSTES.get(c, 1.0)])
             for c in STATS}
PASTILLE, ECART_PASTILLE, NB_PASTILLES = 8, 3, 5   # v29 : 9 / 4 -> 8 / 3 (place pour les libellés)
LARGEUR_PASTILLES = NB_PASTILLES * (PASTILLE + ECART_PASTILLE)
HAUT_LIGNE_LISTE = 24   # v28 : 12 lignes en Défense (v26 : 28)


def valeur_stat(t, src, parent, cle):
    """texte de la valeur d'une stat (même format que les légendes de la pizza) ; (élément, ok)"""
    chemin, _, pourcent = STATS[cle]
    if cle in STATS_ENTIERES:
        return texte_chemin(t, src["nombre"], parent, SUJET + chemin + FIN, []), True
    if pourcent:
        v = copie(t, src["pourcent"], parent)
        return v, remplacer_chemin_texte(t.sd(v), "allcomps.PassCompletionPercentage", SUJET + chemin + FIN)
    v = copie(t, src["nombre"], parent)
    return v, remplacer_chemin_texte(t.sd(v), "SeasonStats.PossessionWonPer90", SUJET + chemin + FIN)


def pastilles(t, st, src, parent, cle, couleur):
    """5 pastilles éteintes + les mêmes allumées dans une boîte découpée dont la taille suit la valeur"""
    r_, g_, b_ = couleur
    pts = plain(t, parent, None, [])
    regle(st, t, pts, {"width": LARGEUR_PASTILLES, "height": PASTILLE + 4, "flex-direction": "row",
                       "align-items": "center", "flex-shrink": 0, "margin-left": 8, "margin-right": 8})

    def rangee(dans, a):
        rg = plain(t, dans, None, [])
        regle(st, t, rg, {"flex-direction": "row", "width": LARGEUR_PASTILLES, "height": PASTILLE,
                          "flex-shrink": 0})
        for _ in range(NB_PASTILLES):
            d = plain(t, rg, None, [])
            regle(st, t, d, {"width": PASTILLE, "height": PASTILLE, "margin-right": ECART_PASTILLE,
                             "flex-shrink": 0, "background-color": {"r": r_, "g": g_, "b": b_, "a": a}, **rond()})
        return rg
    fond = rangee(pts, 0.16)
    regle(st, t, fond, {"position": "absolute", "left": 0, "top": 2, "width": LARGEUR_PASTILLES, "height": PASTILLE,
                        "flex-direction": "row"})
    clip = copie(t, src["echelle"], pts)
    sd = t.sd(clip)
    args = args_de(sd, "BindFunction")
    for a in args:
        if a[0].startswith(b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]"):
            a[1] = _chemin(SUJET + STATS[cle][0] + FIN)
    singles = [a for a in args if a[0] == b"SI.VisualScripting.SingleVisualArg"]
    # taille = Min + (Max - Min) x valeur ; v37 : moins = mieux -> Min = largeur, Max = largeur - largeur / maximum
    # (taille = largeur x (1 - valeur / maximum) ; au-delà du maximum, négatif -> min-width / min-height 0)
    pente = LARGEUR_PASTILLES / MAX_LISTE[cle]
    mini = float(LARGEUR_PASTILLES) if cle in MOINS_MIEUX else 0.0
    singles[0][1] = struct.pack("<f", mini)
    singles[1][1] = struct.pack("<f", mini - pente if cle in MOINS_MIEUX else pente)
    for a in args:
        if a[0] == b"SI.VisualScripting.BooleanVisualArg":
            a[1] = b"\x00"
    poser_args(sd, "BindFunction", args)
    # carré de côté = valeur : centré en hauteur (rangée en align-items center), pastilles centrées dedans
    regle(st, t, clip, {"width": 0, "height": 0, "min-width": 0, "min-height": 0, "flex-shrink": 0,
                        "overflow": "hidden", "flex-direction": "column", "justify-content": "center"})
    rangee(clip, 1.0)


def vue_liste(t, st, src, vars_, plot, genres, selecteur=None):
    """aiguillage Pizza (plot) / Stats (liste en colonnes) sur VAR_VUE + bouton dessous ; valeurs sans chemin"""
    from elements import move
    sv = t.sd(vars_)
    # v27 (le joueur : « si je mets Stats /90, faut que ça reste actif quand je change de fiche ») : variable de
    # SESSION, format de FM (TacticalPlannerCollapsablePitchesSingle : « Bool|1|(Session,Implicit,{nom},{nom}) »)
    sv["ValueVariables"].append({"m_name": VAR_VUE, "m_scopeValue": {
        "m_serializedData": f"Int|0|(Session,Implicit,{{{VAR_VUE}}},{{{VAR_VUE}}})"}})
    zone = plain(t, vars_, t.children(vars_).index(plot), [])
    regle(st, t, zone, {"flex-grow": 1, "flex-direction": "column", "min-width": 0})
    sw = copie(t, src["aiguillage"], zone)
    sd = t.sd(sw)
    sd["Binding"] = copy.deepcopy(sd["Binding"])
    sd["Binding"]["m_kind"] = 1
    sd["Binding"]["m_direct"]["Path"]["m_path"] = VAR_VUE
    if "AlwaysInstantiate" in sd:
        sd["AlwaysInstantiate"] = 0
    regle(st, t, sw, {"flex-grow": 1, "flex-direction": "column"})
    # v29 (le joueur : « en Moyen et Petit faut ranger ça différemment ») : le sélecteur de postes (inutile à la
    # liste) passe DANS la vue Pizza : en vue Stats, la liste prend toute la largeur
    droite = selecteur is not None and t.parent.get(selecteur) == vars_ and \
        t.children(vars_).index(selecteur) > t.children(vars_).index(zone)
    c0 = plain(t, sw, None, [])
    regle(st, t, c0, {"flex-grow": 1, "flex-direction": "row" if droite else "column", "min-width": 0})
    if droite:
        cpz = plain(t, c0, None, [])
        regle(st, t, cpz, {"flex-grow": 1, "flex-direction": "column", "min-width": 0})
        move(t, plot, cpz)
        move(t, selecteur, c0)
    else:
        if selecteur is not None:
            move(t, selecteur, c0)
        move(t, plot, c0)
        if genres is not None:
            move(t, genres, c0)
    c1 = plain(t, sw, None, [])
    regle(st, t, c1, {"flex-grow": 1, "flex-direction": "row", "justify-content": "space-around",
                      "align-items": "flex-start", "padding-top": 10, "padding-left": 8, "padding-right": 8})
    erreurs = 0
    # v29 : 3 colonnes (Gardien sous Attaque), libellés sans « /90 » (le bouton le dit)
    for groupes in COLONNES_LISTE:
        colonne = plain(t, c1, None, [])
        regle(st, t, colonne, {"flex-direction": "column", "flex-grow": 1, "flex-shrink": 1, "min-width": 0,
                               "margin-left": 8, "margin-right": 8})
        for n_g, (titre_col, cles) in enumerate(groupes):
            erreurs += groupe_liste(t, st, src, colonne, titre_col, cles, n_g > 0)
    erreurs += bouton_vue(t, st, src, zone)
    return erreurs


def groupe_liste(t, st, src, colonne, titre_col, cles, decale):
    """un groupe de la liste : titre à la couleur du genre, puis une ligne par stat ; valeurs sans chemin"""
    erreurs = 0
    if True:
        r_, g_, b_ = GENRES[GENRE[cles[0]] if titre_col != "Possession" else 1][1]
        tt_ = texte_fixe(t, src["nombre"], colonne, titre_col.upper(), ["body-sm-strong"])
        for cle in cles:
            couleur = GENRES[GENRE.get(cle, 4)][1]
            ligne = plain(t, colonne, None, [])
            regle(st, t, ligne, {"flex-direction": "row", "align-items": "center", "height": HAUT_LIGNE_LISTE,
                                 "flex-shrink": 0, **{f"border-bottom-{k}": v for k, v in (
                                     ("width", 1), ("color", {"r": 1, "g": 1, "b": 1, "a": 0.06}))}})
            texte = STATS[cle][1].replace("/90", "")
            lib = texte_fixe(t, src["nombre"], ligne, texte, ["body-sm", "global-text-primary", "content-ellipsis"])
            regle(st, t, lib, {"flex-grow": 1, "flex-shrink": 1, "min-width": 0})
            survol_entier(t, lib)   # v38 : « Pressings … » -> texte entier au survol
            pastilles(t, st, src, ligne, cle, couleur)   # v37 : moins = mieux -> inversées (dans pastilles)
            boite_v = plain(t, ligne, None, [])
            regle(st, t, boite_v, {"width": LARGEUR_VALEUR_LISTE, "flex-shrink": 0, "align-items": "flex-end"})
            v, ok = valeur_stat(t, src, boite_v, cle)
            t.elem(v)["m_Classes"] = ["body-sm-strong", "global-text-primary"]
            erreurs += 0 if ok else 1
        # couleur du titre = genre de la colonne (color = 65536) ; 2e groupe d'une colonne : écart au-dessus
        props = [(P["margin-bottom"][0], "", [(3, px(6))]),
                 (65536, "", [(4, {"r": r_, "g": g_, "b": b_, "a": 1.0})])]
        if decale:
            props.append((P["margin-top"][0], "", [(3, px(16))]))
        t.elem(tt_)["m_RuleIndex"] = st.add_rule(props)
    return erreurs


def bouton_vue(t, st, src, zone):
    """bouton Pizza / Stats sous la pizza"""
    bas = plain(t, zone, None, [], NOM_BOUTON_VUE)   # nommé : la comparaison le déplace en Grand
    regle(st, t, bas, {"flex-direction": "row", "justify-content": "center", "flex-shrink": 0, "margin-top": 4,
                       "margin-bottom": 4})
    grp = copie(t, src["groupe"], bas)
    for k in ("SelectionBinding", "CurrentSelectedIdBinding"):
        t.sd(grp)[k] = {"m_path": VAR_VUE}
        t.sd(grp)[k + "_UxmlAttributeFlags"] = 1
    regle(st, t, grp, {"flex-direction": "row", "flex-shrink": 0})
    # v39 (le joueur : « les logos des boutons de la fiche, au mode Moneyball, à la place des textes ») : icônes de FM
    # (FMImages, comme fiche_stats90 v3)
    for _libelle, icone in (("Pizza", ICONE_PIZZA), ("Stats /90", ICONE_STATS)):
        b = copie(t, src["bouton"], grp, avec_enfants=True, garder_classes=True)
        t.sd(b)["Events"] = {"m_bytes": []}
        t.sd(b)["name"] = ""
        for c in list(t.children(b)):
            t.remove(c)
        # v40 : curseur de FM comme sur ses boutons (« sitext-hover-cursor » ; le joueur : la souris se décalait au clic)
        ic = plain(t, b, None, [icone, "sitext-hover-cursor"])
        regle(st, t, ic, {"width": 16, "height": 16, "flex-shrink": 0})
        regle(st, t, b, {"margin-right": 4, "padding-left": 12, "padding-right": 12, "justify-content": "center",
                         "align-items": "center"})
    return 0


def construire(t, st):
    neutraliser_regles(st)
    retirer_ecran(t, st)
    vue = cible(t)
    if vue is None:
        return ["vue des attributs (aiguillage polygonselected) introuvable"]
    forces = forcer_liste(t)
    src, manque = sources()
    if manque:
        return ["modèles de FM introuvables : " + ", ".join(manque)]
    for i, c in enumerate(COULEURS):
        regle_classe(st, f"uipicker-mb-bande-{i}", [
            (-1, "--track-width", [(2, DIAMETRE * (BORNES[i] - (BORNES[i - 1] if i else 0)) / 2)]), (-1, "--track-colour", [(4, {"r": 0, "g": 0, "b": 0, "a": 0})]),
            (-1, "--current-colour", [(4, dict(zip("rgba", (*c, 1.0))))]),
            (-1, "--line-width", [(2, 0.0)]), (-1, "--line-colour", [(4, {"r": 0, "g": 0, "b": 0, "a": 0})])])
    pieds = next((r for r in t.walk(vue) if t.name(r) == PIEDS), None)   # avant notre panneau : celui de FM
    racine = plain(t, vue, None, [CLASSE], NOM)
    attacher_feuille(t, racine)
    regle(st, t, racine, {"position": "absolute", "left": 0, "top": 0, "right": 0, "bottom": 0,
                          "flex-direction": "column"})
    # v31 (le joueur : « à droite de Stats /90, un clic ouvre encore les boutons de l'ancien affichage derrière ») :
    # + visibility hidden (un élément caché ne prend plus la souris ; l'opacité 0 seule la laissait passer)
    regle_classe(st, CLASSE_CACHE, [(OPACITE, "", [(2, 0.0)]), (VISIBILITE, "", [(7, "hidden")])])
    for r in t.children(vue):
        if r != racine and CLASSE_CACHE not in t.elem(r)["m_Classes"]:
            t.elem(r)["m_Classes"] = t.elem(r)["m_Classes"] + [CLASSE_CACHE]
    attacher_feuille(t, vue)
    pc_ok = pour_contre_a_droite(t, st, src)
    erreurs = pizza_modes(t, st, src, racine, MODES, pieds, liste=True)
    # v30 (le joueur, pour la release) : plus aucune sonde (« Poste FM : … », stats candidates)
    sans_souris(t, racine)
    # v32 (le joueur : « en Petit et Grand aussi, les boutons actifs mais pas visibles ») : notre panneau (par-dessus
    # tout le bloc) prend la souris sur toute sa surface : plus rien de FM derrière ne reçoit un clic
    t.sd(racine)["pickingMode"] = 0
    t.sd(racine)["pickingMode_UxmlAttributeFlags"] = 1
    msg = [f"pizza Moneyball v{VERSION} posée ({len(POSTES)} postes, "
           f"{sum(len(s) for _, s in POSTES)} secteurs) par-dessus les attributs",
           f"vue liste forcée ({forces} liaison(s) polygonselected -> const.False)"]
    if pc_ok:
        msg.append("Moyen : efficacité tactique " + ("OK" if pc_ok["efficacite"] else "INTROUVABLE") + ", entraînement individuel "
                   + ("OK" if pc_ok["progression"] else "INTROUVABLE") + " (Grand / Petit : Pour / Contre)")
    msg.append("Pour / Contre à la place du polygone + Projets" if pc_ok
               else "Pour / Contre : colonne du skin absente (fiche_joueur_plus pas appliquée ?), pizza posée sans")
    # (2026-12-13) pas « introuvable » : ce mot bloque l'écriture (sans fiche_joueur_plus, plus de pizza du tout)
    if erreurs:
        msg.append(f"{erreurs} valeur(s) sans chemin remplacé (texte du modèle de FM changé ?)")
    return msg


def appliquer():
    o = fc.ouvrir(MODELE)
    if o is None:
        return [f"{MODELE} introuvable"]
    bundle, obj, tt, t = o
    if any(CLASSE in (t.elem(r).get("m_Classes") or []) for r in t.walk() if t.name(r) == NOM):
        return []
    st = Styles(bundle, tt)
    m = construire(t, st)
    if any("introuvable" in x for x in m):
        return [f"{MODELE} : {x}" for x in m]
    st.save()
    fc.enregistrer(*o)
    nb.save_all()
    return [f"{MODELE} : {x}" for x in m]


def retirer():
    o = fc.ouvrir(MODELE)
    if o is None:
        return []
    bundle, obj, tt, t = o
    st = Styles(bundle, tt)
    if not retirer_ecran(t, st):
        return []
    neutraliser_regles(st)
    st.save()
    fc.enregistrer(*o)
    nb.save_all()
    return [f"{MODELE} : pizza Moneyball retirée"]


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
