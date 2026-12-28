#!/usr/bin/env python3
"""Icône d'un APK d'essai : celle du vrai jeu, avec un badge au thème de l'essai (python3 + Pillow).

Un APK d'essai s'installe à côté du vrai jeu : sur le téléphone, son icône doit s'en distinguer d'un coup d'œil.
L'outil copie android/res dans un dossier de sortie (sous target/, jamais dans android/res, qui ne change pas)
et ajoute, en bas à droite, un petit disque coloré à liseré blanc portant le symbole du thème :

- ic_launcher_foreground.png (premier plan de l'icône adaptative) : le badge tient dans la zone sûre, le
  cercle des 66 dp du centre (sur 108), qu'aucun masque de lanceur (rond, goutte…) ne rogne ;
- ic_launcher_monochrome.png (icônes à thème, Android 13+) : seule la forme compte ; un disque plein, détaché
  de la voiture par un liseré vide, avec le symbole évidé, comme la flèche de la voiture ;
- ic_launcher.png et ic_launcher_round.png (icônes héritées) : même badge, aux mêmes proportions ;
- ic_launcher_background.png et les XML sont copiés tels quels.

Les symboles sont dessinés avec des formes (ellipses, polygones), sans police.

Usage (depuis la racine du dépôt : android/res et les chemins relatifs partent du dossier courant) :
  python3 outils/apk_essai/icone.py musique target/essai/res-musique
  python3 outils/apk_essai/icone.py --apercu target/essai/apercu_icones.png   # vrai jeu + tous les thèmes
  python3 outils/apk_essai/icone.py --liste
Puis, le temps de construire l'APK d'essai, `res = "target/essai/res-musique"` dans Cargo.toml (voir
outils/musique_essai/apk.sh).

Ajouter un thème : écrire une fonction de dessin (comme `croche` ou `borne`) et l'inscrire dans THEMES.
"""

import argparse
import math
import shutil
import sys
from dataclasses import dataclass, field
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFont

SS = 8  # suréchantillonnage du badge, pour un anticrénelage propre après réduction
WHITE = (255, 255, 255, 255)

# Géométrie, en dp de l'icône adaptative (calques de 108 dp, centre 54). Le lanceur en montre les 72 dp du
# centre ; la zone sûre est le cercle de 66 dp de diamètre. Le badge : disque de BADGE_DP de rayon, liseré
# blanc compris, centré sur la diagonale bas-droite, au bord de la zone sûre.
ADAPTIVE_DP, ADAPTIVE_VISIBLE_R, SAFE_R = 108, 36, 33
LEGACY_DP, LEGACY_VISIBLE_R = 48, 22  # icône héritée : fond de 44 dp avec 2 dp de marge
BADGE_DP = 13.5  # rayon extérieur du badge (liseré compris)
RIM_DP = 1.8  # largeur du liseré blanc
BADGE_DIST = SAFE_R - 0.5 - BADGE_DP  # du centre de l'icône au centre du badge (0,5 dp pour l'anticrénelage)
assert BADGE_DIST + BADGE_DP <= SAFE_R, "le badge doit tenir dans la zone sûre"


# ---------------------------------------------------------------------------------------------------------
# Dessin des symboles : coordonnées en rayons du disque du badge (centre 0, 0 ; y vers le bas). Chaque thème
# dessine avec des encres nommées ; une encre a une couleur (dessin en couleur) et une valeur monochrome
# (0 : évidé, 255 : plein, comme le disque). Une encre à None n'est pas dessinée dans ce mode.


@dataclass
class Encre:
    couleur: tuple | None
    mono: int | None = 0


class Plume:
    def __init__(self, img, centre, rayon, encres, mono):
        self.d = ImageDraw.Draw(img)
        self.cx, self.cy = centre
        self.r = rayon
        self.encres = encres
        self.mono = mono

    def _pt(self, x, y):
        return (self.cx + x * self.r, self.cy + y * self.r)

    def _fill(self, encre):
        e = self.encres[encre]
        return e.mono if self.mono else e.couleur

    def ellipse(self, x, y, rx, ry, encre, angle=0.0):
        """Ellipse de centre (x, y), demi-axes rx, ry, tournée de `angle` degrés (sens inverse des aiguilles)."""
        fill = self._fill(encre)
        if fill is None:
            return
        a = math.radians(-angle)
        pts = []
        for i in range(96):
            t = 2 * math.pi * i / 96
            ex, ey = rx * math.cos(t), ry * math.sin(t)
            pts.append(self._pt(x + ex * math.cos(a) - ey * math.sin(a), y + ex * math.sin(a) + ey * math.cos(a)))
        self.d.polygon(pts, fill=fill)

    def polygone(self, points, encre):
        fill = self._fill(encre)
        if fill is not None:
            self.d.polygon([self._pt(x, y) for x, y in points], fill=fill)

    def rect(self, x0, y0, x1, y1, encre, rayon=0.0):
        fill = self._fill(encre)
        if fill is not None:
            self.d.rounded_rectangle((*self._pt(x0, y0), *self._pt(x1, y1)), rayon * self.r, fill=fill)


def bezier(p0, p1, p2, p3, n=24):
    """Points d'une courbe de Bézier cubique (pour les contours arrondis)."""
    pts = []
    for i in range(n + 1):
        t = i / n
        u = 1 - t
        pts.append(tuple(u**3 * a + 3 * u * u * t * b + 3 * u * t * t * c + t**3 * d
                         for a, b, c, d in zip(p0, p1, p2, p3)))
    return pts


def croche(p):
    """Une croche : tête ovale penchée, hampe, crochet qui retombe à droite."""
    p.ellipse(-0.19, 0.36, 0.30, 0.215, "note", angle=24)
    x0, x1 = 0.0, 0.15  # hampe, collée au bord droit de la tête
    p.rect(x0, -0.66, x1, 0.33, "note")
    dehors = bezier((x0, -0.66), (x1 + 0.04, -0.44), (0.56, -0.38), (0.40, 0.06))
    dedans = bezier((0.40, 0.06), (0.44, -0.16), (0.30, -0.26), (x1 - 0.02, -0.34))
    p.polygone(dehors + dedans, "note")


def borne(p):
    """Une borne kilométrique française, posée au sol : sommet rouge arrondi, corps blanc, kilomètre « 12 »."""
    w = 0.36
    p.ellipse(0, 0.60, 0.56, 0.08, "sol")  # ombre au sol
    p.ellipse(0, -0.26, w, w, "rouge")  # sommet arrondi
    p.rect(-w, -0.26, w, -0.06, "rouge")
    p.rect(-w, -0.06, w, 0.60, "blanc", rayon=0.03)
    p.rect(-w, -0.09, w, -0.03, "joint")  # en monochrome, sépare le sommet du corps
    # « 12 » en traits droits : un « 1 », puis un « 2 » en trois barres et deux montants.
    p.rect(-0.17, 0.08, -0.08, 0.40, "chiffres")
    x0, x1, t = 0.0, 0.22, 0.07
    p.rect(x0, 0.08, x1, 0.08 + t, "chiffres")
    p.rect(x1 - t, 0.08, x1, 0.24, "chiffres")
    p.rect(x0, 0.205, x1, 0.205 + t, "chiffres")
    p.rect(x0, 0.205, x0 + t, 0.40, "chiffres")
    p.rect(x0, 0.40 - t, x1, 0.40, "chiffres")


def bulle(p):
    """Une bulle de dialogue avec trois points : « Donner mon avis »."""
    p.rect(-0.60, -0.48, 0.60, 0.28, "bulle", rayon=0.26)
    p.polygone([(-0.38, 0.20), (0.02, 0.20), (-0.42, 0.62)], "bulle")
    for x in (-0.30, 0.0, 0.30):
        p.ellipse(x, -0.10, 0.09, 0.09, "points")


def lune(p):
    """Un croissant de lune et deux étoiles : le mode sombre."""
    p.ellipse(-0.08, 0.0, 0.58, 0.58, "lune")
    p.ellipse(0.20, -0.14, 0.48, 0.48, "nuit")
    for x, y, r in ((0.30, -0.26, 0.13), (0.46, 0.14, 0.09)):
        p.polygone([(x, y - r), (x + r * 0.3, y - r * 0.3), (x + r, y), (x + r * 0.3, y + r * 0.3),
                    (x, y + r), (x - r * 0.3, y + r * 0.3), (x - r, y), (x - r * 0.3, y - r * 0.3)], "lune")


def haut_parleur(p):
    """Un haut-parleur et deux ondes : les touches de volume."""
    for r, e in ((0.62, 0.11), (0.38, 0.11)):  # arcs, du plus grand au plus petit, ouverts vers la droite
        for a in range(-45, 45, 5):
            t0, t1 = math.radians(a), math.radians(a + 5.5)
            p.polygone([(r * math.cos(t0), r * math.sin(t0)), (r * math.cos(t1), r * math.sin(t1)),
                        ((r - e) * math.cos(t1), (r - e) * math.sin(t1)),
                        ((r - e) * math.cos(t0), (r - e) * math.sin(t0))], "blanc")
    p.rect(-0.62, -0.20, -0.36, 0.20, "blanc", rayon=0.04)
    p.polygone([(-0.42, -0.18), (0.06, -0.52), (0.06, 0.52), (-0.42, 0.18)], "blanc")


def coche(p):
    """Une coche : les corrections de fond."""
    p.polygone([(-0.60, 0.02), (-0.42, -0.16), (-0.14, 0.12), (0.42, -0.46), (0.60, -0.28), (-0.14, 0.48)], "blanc")


def coupe(p):
    """Une coupe à deux anses : la victoire."""
    for x in (-0.36, 0.36):
        p.ellipse(x, -0.24, 0.26, 0.24, "or")
        p.ellipse(x, -0.24, 0.14, 0.12, "fond")
    p.polygone([(-0.40, -0.54), (0.40, -0.54)] + bezier((0.40, -0.54), (0.40, -0.02), (0.22, 0.14), (0.0, 0.16))
               + bezier((0.0, 0.16), (-0.22, 0.14), (-0.40, -0.02), (-0.40, -0.54)), "or")
    p.rect(-0.07, 0.10, 0.07, 0.42, "or")
    p.rect(-0.32, 0.40, 0.32, 0.56, "or", rayon=0.04)


@dataclass
class Theme:
    nom: str  # pour l'aperçu
    disque: tuple  # couleur du disque du badge
    dessin: object  # fonction(plume)
    encres: dict = field(default_factory=dict)


THEMES = {
    "musique": Theme(
        nom="musique",
        disque=(124, 58, 237),  # violet
        dessin=croche,
        encres={"note": Encre(WHITE, 0)},
    ),
    "nuit": Theme(
        nom="mode sombre",
        disque=(30, 41, 99),  # bleu nuit
        dessin=lune,
        encres={"lune": Encre((255, 224, 130, 255), 0), "nuit": Encre((30, 41, 99, 255), 255)},
    ),
    "volume": Theme(
        nom="volume",
        disque=(13, 116, 144),  # bleu canard
        dessin=haut_parleur,
        encres={"blanc": Encre(WHITE, 0)},
    ),
    "defauts": Theme(
        nom="corrections",
        disque=(194, 65, 12),  # orange foncé
        dessin=coche,
        encres={"blanc": Encre(WHITE, 0)},
    ),
    "victoire": Theme(
        nom="victoire",
        disque=(157, 23, 77),  # framboise
        dessin=coupe,
        encres={"or": Encre((255, 208, 64, 255), 0), "fond": Encre((157, 23, 77, 255), 255)},
    ),
    "tournee": Theme(
        nom="Tournée",
        disque=(21, 128, 61),  # vert, qui tranche sur le ciel bleu et la voiture rouge
        dessin=borne,
        encres={
            "sol": Encre((12, 84, 38, 255), None),
            "rouge": Encre((222, 38, 38, 255), 0),
            "blanc": Encre(WHITE, 0),
            "joint": Encre(None, 255),
            "chiffres": Encre((40, 44, 52, 255), 255),
        },
    ),
    "avis": Theme(
        nom="avis",
        disque=(234, 88, 12),  # orange
        dessin=bulle,
        encres={"bulle": Encre(WHITE, 0), "points": Encre((234, 88, 12, 255), 255)},
    ),
}


# ---------------------------------------------------------------------------------------------------------
# Pose du badge sur une image.


def geometrie(taille, adaptive):
    """Centre et rayons du badge, en pixels, pour une image de `taille` pixels de côté."""
    if adaptive:
        px_dp, centre, k = taille / ADAPTIVE_DP, ADAPTIVE_DP / 2, 1.0
    else:  # mêmes proportions par rapport à la partie visible de l'icône
        px_dp, centre, k = taille / LEGACY_DP, LEGACY_DP / 2, LEGACY_VISIBLE_R / ADAPTIVE_VISIBLE_R
    off = BADGE_DIST * k / math.sqrt(2)
    c = (centre + off) * px_dp
    return c, c, BADGE_DP * k * px_dp, (BADGE_DP - RIM_DP) * k * px_dp


def calques_badge(theme, taille, adaptive):
    """Le badge dessiné sur la plus petite boîte qui le contient : (boîte, couleur RGBA, vide L, plein L)."""
    cx, cy, R, r = geometrie(taille, adaptive)
    x0, y0 = max(0, math.floor(cx - R) - 1), max(0, math.floor(cy - R) - 1)
    x1, y1 = min(taille, math.ceil(cx + R) + 1), min(taille, math.ceil(cy + R) + 1)
    w, h = x1 - x0, y1 - y0
    centre = ((cx - x0) * SS, (cy - y0) * SS)

    def disque(img, rayon, fill):
        ImageDraw.Draw(img).ellipse(
            (centre[0] - rayon * SS, centre[1] - rayon * SS, centre[0] + rayon * SS, centre[1] + rayon * SS), fill=fill
        )

    couleur = Image.new("RGBA", (w * SS, h * SS), (0, 0, 0, 0))
    disque(couleur, R, WHITE)
    disque(couleur, r, theme.disque + (255,))
    theme.dessin(Plume(couleur, centre, r * SS, theme.encres, mono=False))

    vide = Image.new("L", (w * SS, h * SS), 0)  # monochrome : tout le badge, liseré compris, est d'abord vidé
    disque(vide, R, 255)
    plein = Image.new("L", (w * SS, h * SS), 0)  # puis le disque plein, symbole évidé
    disque(plein, r, 255)
    theme.dessin(Plume(plein, centre, r * SS, theme.encres, mono=True))

    # Réduction par moyenne de blocs : couverture exacte, sans halo au-delà du bord du badge.
    return (x0, y0, x1, y1), couleur.reduce(SS), vide.reduce(SS), plein.reduce(SS)


def avec_badge(img, theme, adaptive, mono):
    taille = img.width
    assert img.height == taille, "icône carrée attendue"
    boite, couleur, vide, plein = calques_badge(theme, taille, adaptive)
    out = img.convert("RGBA")
    if not mono:
        out.alpha_composite(couleur, boite[:2])
        return out.convert(img.mode)
    # Monochrome : seul l'alpha compte (Android le teinte). Vider le badge, puis y mettre le disque plein.
    alpha = out.getchannel("A")
    zone = alpha.crop(boite)
    zone = ImageChops.add(ImageChops.multiply(zone, ImageChops.invert(vide)), plein)
    alpha.paste(zone, boite[:2])
    rgb = out.convert("RGB")
    rgb.paste((255, 255, 255), boite[:2], vide)
    res = rgb.convert("RGBA")
    res.putalpha(alpha)
    return res


# Fichier → (icône adaptative ?, monochrome ?). Les autres fichiers sont copiés tels quels.
TRAITES = {
    "ic_launcher_foreground.png": (True, False),
    "ic_launcher_monochrome.png": (True, True),
    "ic_launcher.png": (False, False),
    "ic_launcher_round.png": (False, False),
}


def preparer_sortie(source, sortie):
    source, sortie = source.resolve(), sortie.resolve()
    if not source.is_dir():
        sys.exit(f"{source} introuvable : lancer depuis la racine du dépôt (ou --source)")
    if sortie == source or source in sortie.parents or sortie in source.parents:
        sys.exit(f"refusé : la sortie {sortie} touche à {source}, qui ne doit pas changer")
    if "target" not in sortie.parts:
        sys.exit(f"refusé : la sortie {sortie} doit être sous un dossier target/")
    if sortie.exists():
        # Ne remplacer qu'une copie précédente : uniquement des dossiers qui existent aussi dans la source.
        noms = {p.name for p in source.iterdir()}
        etrangers = [p.name for p in sortie.iterdir() if not (p.is_dir() and p.name in noms)]
        if etrangers:
            sys.exit(f"refusé : {sortie} existe et contient autre chose qu'une copie de {source.name} : {etrangers}")
        shutil.rmtree(sortie)
    # aapt2 refuse les fichiers parasites (.DS_Store…).
    shutil.copytree(source, sortie, ignore=shutil.ignore_patterns(".*", "__pycache__"))
    return sortie


def generer(theme_nom, source, sortie):
    theme = THEMES[theme_nom]
    sortie = preparer_sortie(source, sortie)
    n = 0
    for f in sorted(sortie.glob("mipmap-*/*.png")):
        if f.name in TRAITES:
            adaptive, mono = TRAITES[f.name]
            with Image.open(f) as im:
                im.load()
            avec_badge(im, theme, adaptive, mono).save(f, optimize=True)
            n += 1
    if n == 0:
        sys.exit(f"aucune image d'icône trouvée dans {sortie}")
    print(f"{sortie} : badge « {theme_nom} » sur {n} images")


# ---------------------------------------------------------------------------------------------------------
# Aperçu : l'icône ronde (premier plan + fond, découpés en cercle) du vrai jeu et de chaque essai.


def icone_ronde(fg, bg, taille):
    full = bg.convert("RGBA")
    full.alpha_composite(fg.convert("RGBA"))
    t = full.width
    m = round(t * (ADAPTIVE_DP - 2 * ADAPTIVE_VISIBLE_R) / 2 / ADAPTIVE_DP)  # le lanceur montre les 72 dp du centre
    vue = full.crop((m, m, t - m, t - m))
    masque = Image.new("L", (vue.width * 4, vue.height * 4), 0)
    ImageDraw.Draw(masque).ellipse((0, 0, masque.width - 1, masque.height - 1), fill=255)
    vue.putalpha(ImageChops.multiply(vue.getchannel("A"), masque.resize(vue.size, Image.LANCZOS)))
    return vue.resize((taille, taille), Image.LANCZOS)


def icone_a_theme(mono, taille, fond=(214, 232, 206), encre=(38, 72, 34)):
    """Icône à thème d'Android 13+ : la forme du monochrome, teintée, sur un fond uni."""
    plaque = Image.new("RGBA", mono.size, fond + (255,))
    plaque.paste(Image.new("RGBA", mono.size, encre + (255,)), (0, 0), mono.getchannel("A"))
    return icone_ronde(Image.new("RGBA", mono.size, (0, 0, 0, 0)), plaque, taille)


def police(taille):
    """Police des légendes de l'aperçu (pas des symboles) : celle du système si possible, pour les accents."""
    for f in ("/System/Library/Fonts/Helvetica.ttc", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(f, taille)
        except OSError:
            pass
    return ImageFont.load_default(size=taille)


def apercu(source, fichier):
    dossier = source / "mipmap-xxxhdpi"
    fg, bg, mono = (Image.open(dossier / f"ic_launcher_{n}.png").convert("RGBA")
                    for n in ("foreground", "background", "monochrome"))
    colonnes = [("Vrai jeu", fg, mono)]
    for theme in THEMES.values():
        colonnes.append((f"Essai {theme.nom}", avec_badge(fg, theme, True, False), avec_badge(mono, theme, True, True)))

    col_w, marge, hauteur = 260, 30, 520
    img = Image.new("RGB", (marge * 2 + col_w * len(colonnes), hauteur), (236, 239, 243))
    d = ImageDraw.Draw(img)
    titre, petit = police(24), police(15)
    gris = (90, 96, 106)
    for i, (nom, f, m) in enumerate(colonnes):
        cx = marge + i * col_w + col_w // 2
        d.text((cx, 24), nom, fill=(30, 34, 40), font=titre, anchor="mt")
        img.paste(ic := icone_ronde(f, bg, 192), (cx - 96, 66), ic)
        y = 290
        img.paste(ic := icone_ronde(f, bg, 48), (cx - 24, y), ic)
        d.text((cx, y + 56), "48 px", fill=gris, font=petit, anchor="mt")
        y = 380
        img.paste(ic := icone_a_theme(m, 96), (cx - 48 - 34, y), ic)
        img.paste(ic := icone_a_theme(m, 48), (cx + 30, y + 24), ic)
    d.text(
        (img.width // 2, hauteur - 14),
        "En haut : icône ronde, à 192 et 48 px. En bas : icône à thème (Android 13+), à 96 et 48 px.",
        fill=gris,
        font=petit,
        anchor="mb",
    )
    fichier.parent.mkdir(parents=True, exist_ok=True)
    img.save(fichier, optimize=True)
    print(fichier)


def main():
    ap = argparse.ArgumentParser(description="Icône d'APK d'essai : l'icône du jeu avec un badge au thème de l'essai.")
    ap.add_argument("theme", nargs="?", help="thème du badge : " + ", ".join(THEMES))
    ap.add_argument("sortie", nargs="?", type=Path, help="dossier à écrire, sous target/ (remplacé s'il existe)")
    ap.add_argument("--source", type=Path, default=Path("android/res"), help="ressources du jeu (android/res)")
    ap.add_argument("--apercu", type=Path, metavar="PNG", help="écrire l'aperçu du vrai jeu et de tous les thèmes")
    ap.add_argument("--liste", action="store_true", help="lister les thèmes")
    a = ap.parse_args()
    if a.liste:
        print("\n".join(THEMES))
    elif a.apercu:
        apercu(a.source, a.apercu)
    elif a.theme and a.sortie:
        if a.theme not in THEMES:
            ap.error(f"thème inconnu « {a.theme} » ; thèmes : {', '.join(THEMES)}")
        generer(a.theme, a.source, a.sortie)
    else:
        ap.error("donner un thème et un dossier de sortie, ou --apercu, ou --liste")


if __name__ == "__main__":
    main()
