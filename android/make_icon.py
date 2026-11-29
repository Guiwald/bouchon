#!/usr/bin/env python3
"""Génère l'icône de lancement Android de « Bouchon ! » (python3 + Pillow).

Une petite voiture rouge vue de dessus, avec une flèche blanche sur le toit,
sur un fond bleu ciel arrondi. Le script écrit, dans android/res/ :

- mipmap-<densité>/ic_launcher.png           icône classique (carré arrondi)
- mipmap-<densité>/ic_launcher_round.png     variante ronde
- mipmap-<densité>/ic_launcher_foreground.png  calque avant de l'icône adaptative
- mipmap-<densité>/ic_launcher_background.png  calque de fond de l'icône adaptative
- mipmap-<densité>/ic_launcher_monochrome.png  calque monochrome (icônes à thème, Android 13+)
- mipmap-anydpi-v26/ic_launcher.xml et ic_launcher_round.xml (icône adaptative)

Usage : python3 android/make_icon.py   (depuis n'importe où ; idempotent)
Le dossier android/res/ ne doit contenir que des ressources : aapt2 refuse les
fichiers parasites, d'où ce script rangé à côté et pas dedans.
"""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

RES = Path(__file__).resolve().parent / "res"

# Densités Android : facteur par rapport à mdpi (1 dp = 1 px en mdpi).
DENSITIES = {"mdpi": 1.0, "hdpi": 1.5, "xhdpi": 2.0, "xxhdpi": 3.0, "xxxhdpi": 4.0}
LEGACY_DP = 48  # icône classique
ADAPTIVE_DP = 108  # calques de l'icône adaptative (zone sûre : cercle de 66 dp)
SS = 4  # suréchantillonnage, pour un anticrénelage propre après réduction

SKY_TOP = (150, 220, 255)
SKY_BOTTOM = (84, 178, 240)
RED = (232, 64, 58)
RED_DARK = (176, 38, 40)
RED_LIGHT = (255, 120, 104)
GLASS = (196, 232, 255)
GLASS_DARK = (120, 170, 210)
TYRE = (44, 44, 60)
HEADLIGHT = (255, 226, 110)
TAILLIGHT = (150, 24, 30)
WHITE = (255, 255, 255)


def sky(size):
    """Dégradé vertical bleu ciel, avec un léger halo clair en haut à gauche."""
    img = Image.new("RGBA", (size, size))
    px = img.load()
    for y in range(size):
        t = y / max(1, size - 1)
        row = tuple(round(a + (b - a) * t) for a, b in zip(SKY_TOP, SKY_BOTTOM))
        for x in range(size):
            px[x, y] = row + (255,)
    halo = Image.new("L", (size, size), 0)
    ImageDraw.Draw(halo).ellipse(
        (-0.25 * size, -0.35 * size, 0.75 * size, 0.55 * size), fill=70
    )
    halo = halo.filter(ImageFilter.GaussianBlur(size * 0.12))
    img.paste(Image.new("RGBA", (size, size), WHITE + (255,)), (0, 0), halo)
    return img


def car(size, scale, mono=False):
    """La voiture, pointe vers le haut, centrée sur un calque transparent carré.

    `scale` : nombre de pixels par unité ; la voiture fait 38 × 58 unités.
    `mono` : silhouette blanche opaque, flèche évidée (calque monochrome).
    """
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    cx = cy = size / 2

    def box(x0, y0, x1, y1):
        return (cx + x0 * scale, cy + y0 * scale, cx + x1 * scale, cy + y1 * scale)

    def poly(points):
        return [(cx + x * scale, cy + y * scale) for x, y in points]

    w, h, r = 19, 29, 12  # demi-largeur, demi-longueur, rayon des coins
    arrow = [(0, -13), (10, -2), (4, -2), (4, 12), (-4, 12), (-4, -2), (-10, -2)]

    if mono:
        d = ImageDraw.Draw(img)
        for sx in (-1, 1):
            for wy in (-17, 17):
                d.rounded_rectangle(
                    box(sx * w - 4.5, wy - 7, sx * w + 4.5, wy + 7), 3 * scale, fill=WHITE
                )
        d.rounded_rectangle(box(-w, -h, w, h), r * scale, fill=WHITE)
        d.polygon(poly(arrow), fill=(0, 0, 0, 0))
        return img

    # Ombre portée douce.
    shadow = Image.new("L", (size, size), 0)
    ImageDraw.Draw(shadow).rounded_rectangle(box(-w - 2, -h + 3, w + 2, h + 5), r * scale, fill=90)
    shadow = shadow.filter(ImageFilter.GaussianBlur(3 * scale))
    img.paste(Image.new("RGBA", (size, size), (20, 50, 90, 255)), (0, 0), shadow)

    d = ImageDraw.Draw(img)
    # Roues, qui dépassent un peu de la carrosserie.
    for sx in (-1, 1):
        for wy in (-17, 17):
            d.rounded_rectangle(
                box(sx * w - 4.5, wy - 7, sx * w + 4.5, wy + 7), 3 * scale, fill=TYRE
            )
    # Carrosserie : contour sombre, corps rouge, reflet clair sur la gauche.
    d.rounded_rectangle(box(-w, -h, w, h), r * scale, fill=RED_DARK)
    d.rounded_rectangle(box(-w + 2, -h + 2, w - 2, h - 2), (r - 2) * scale, fill=RED)
    d.rounded_rectangle(box(-w + 4, -h + 8, -w + 8, h - 8), 2 * scale, fill=RED_LIGHT)
    # Phares et feux arrière.
    for sx in (-1, 1):
        d.ellipse(box(sx * 11 - 3.5, -h + 2.5, sx * 11 + 3.5, -h + 7.5), fill=HEADLIGHT)
        d.rounded_rectangle(box(sx * 11 - 4, h - 4.5, sx * 11 + 4, h - 2), 1.2 * scale, fill=TAILLIGHT)
    # Pare-brise (avant) et lunette arrière.
    d.polygon(poly([(-13, -17), (13, -17), (15, -22), (-15, -22)]), fill=GLASS_DARK)
    d.polygon(poly([(-12, -17.5), (12, -17.5), (13.8, -21.2), (-13.8, -21.2)]), fill=GLASS)
    d.polygon(poly([(-12, 18), (12, 18), (13.5, 22), (-13.5, 22)]), fill=GLASS_DARK)
    d.polygon(poly([(-11, 18.5), (11, 18.5), (12.3, 21.3), (-12.3, 21.3)]), fill=GLASS)
    # Flèche blanche sur le toit, avec une ombre légère.
    d.polygon(poly([(x + 0.8, y + 1.2) for x, y in arrow]), fill=RED_DARK)
    d.polygon(poly(arrow), fill=WHITE)
    return img


def rounded_mask(size, radius_ratio, circle=False):
    mask = Image.new("L", (size, size), 0)
    d = ImageDraw.Draw(mask)
    if circle:
        d.ellipse((0, 0, size - 1, size - 1), fill=255)
    else:
        d.rounded_rectangle((0, 0, size - 1, size - 1), radius_ratio * size, fill=255)
    return mask


def legacy(px, circle=False):
    """Icône classique : fond bleu arrondi (ou rond) avec la voiture au centre."""
    size = px * SS
    margin = round(size * 2 / 48)  # 2 dp de marge, comme les gabarits Android
    inner = size - 2 * margin
    bg = sky(inner)
    out = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    out.paste(bg, (margin, margin), rounded_mask(inner, 0.24, circle))
    # La voiture (58 unités de long, ombre comprise ~66) occupe ~74 % du fond.
    vehicle = car(inner, inner * 0.74 / 66)
    out.alpha_composite(vehicle, (margin, margin))
    return out.resize((px, px), Image.LANCZOS)


def adaptive_layers(px):
    """Calques 108 dp : la voiture tient dans la zone sûre (cercle de 66 dp)."""
    size = px * SS
    unit = size / ADAPTIVE_DP  # pixels par dp, suréchantillonnés
    scale = unit * 0.8  # 58 unités → ~46 dp de long : la voiture respire dans le masque du lanceur
    fg = car(size, scale).resize((px, px), Image.LANCZOS)
    bg = sky(size).resize((px, px), Image.LANCZOS)
    mono = car(size, scale, mono=True).resize((px, px), Image.LANCZOS)
    return fg, bg, mono


ADAPTIVE_XML = """<?xml version="1.0" encoding="utf-8"?>
<!-- Généré par android/make_icon.py -->
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@mipmap/ic_launcher_background" />
    <foreground android:drawable="@mipmap/ic_launcher_foreground" />
    <monochrome android:drawable="@mipmap/ic_launcher_monochrome" />
</adaptive-icon>
"""


def main():
    for name, factor in DENSITIES.items():
        folder = RES / f"mipmap-{name}"
        folder.mkdir(parents=True, exist_ok=True)
        lp = round(LEGACY_DP * factor)
        legacy(lp).save(folder / "ic_launcher.png", optimize=True)
        legacy(lp, circle=True).save(folder / "ic_launcher_round.png", optimize=True)
        fg, bg, mono = adaptive_layers(round(ADAPTIVE_DP * factor))
        fg.save(folder / "ic_launcher_foreground.png", optimize=True)
        bg.convert("RGB").save(folder / "ic_launcher_background.png", optimize=True)
        mono.save(folder / "ic_launcher_monochrome.png", optimize=True)
    anydpi = RES / "mipmap-anydpi-v26"
    anydpi.mkdir(parents=True, exist_ok=True)
    for name in ("ic_launcher.xml", "ic_launcher_round.xml"):
        (anydpi / name).write_text(ADAPTIVE_XML, encoding="utf-8")
    print(f"Icônes écrites dans {RES}")


if __name__ == "__main__":
    main()
