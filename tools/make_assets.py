#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 847 (sala do colorista)."""
import math
import os
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
F = "/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf"


def fonte(tam, negrito=False):
    return ImageFont.truetype(F % ("-Bold" if negrito else ""), tam)


# paletas da cena por preset (aproximação visual dos presets reais)
CENAS = {
    "neutro": ["#7fb2d9", "#f6d365", "#5d7a8c", "#2e6f8e", "#e3c98f", "#b03a3a"],
    "cinema": ["#8ebdd0", "#ffe447", "#5d7d87", "#1f738e", "#ffd877", "#c63637"],
    "noir": ["#9a9a9a", "#e8e8e8", "#6a6a6a", "#4a4a4a", "#c8c8c8", "#5a5a5a"],
    "vintage": ["#a8b8a0", "#e8c88a", "#7a8a7a", "#5a7a72", "#e0c090", "#a85a4a"],
    "por-do-sol": ["#e89a6a", "#ffb347", "#8a5a6a", "#4a5a8e", "#f0b878", "#c63a2e"],
    "noite-fria": ["#4a6a9a", "#c8d8e8", "#3a4a6a", "#1e3a5e", "#8a9ab0", "#6a3a4a"],
}


def cena(d, x, y, w, h, paleta):
    ceu, sol, mont, mar, areia, camisa = paleta
    d.rectangle([x, y, x + w, y + h * 0.62], fill=ceu)
    d.ellipse([x + w * 0.74, y + h * 0.08, x + w * 0.9, y + h * 0.34], fill=sol)
    d.polygon([(x, y + h * 0.62), (x + w * 0.3, y + h * 0.3), (x + w * 0.58, y + h * 0.62)], fill=mont)
    d.polygon([(x + w * 0.36, y + h * 0.62), (x + w * 0.68, y + h * 0.36), (x + w, y + h * 0.62)], fill=mont)
    d.rectangle([x, y + h * 0.62, x + w, y + h * 0.84], fill=mar)
    d.rectangle([x, y + h * 0.84, x + w, y + h], fill=areia)
    d.ellipse([x + w * 0.44, y + h * 0.66, x + w * 0.52, y + h * 0.78], fill="#c98a5e")
    d.rounded_rectangle([x + w * 0.43, y + h * 0.78, x + w * 0.53, y + h * 0.96], 4, fill=camisa)


def trackball(d, cx, cy, r, angulo):
    for i in range(36):
        a = i * 10
        cor = tuple(int(127 + 110 * math.sin(math.radians(a + k * 120))) for k in range(3))
        d.pieslice([cx - r, cy - r, cx + r, cy + r], a, a + 11, fill=cor)
    d.ellipse([cx - r + 9, cy - r + 9, cx + r - 9, cy + r - 9], fill="#101215")
    d.ellipse([cx - r + 22, cy - r + 22, cx + r - 22, cy + r - 22], fill="#2a2e35")
    d.ellipse([cx - r * 0.45, cy - r * 0.55, cx - r * 0.05, cy - r * 0.2], fill="#4a4f58")
    px = cx + (r - 34) * math.sin(math.radians(angulo))
    py = cy - (r - 34) * math.cos(math.radians(angulo))
    d.ellipse([px - 6, py - 6, px + 6, py + 6], fill="#ffd27a")


def quadro(preset, angulo):
    img = Image.new("RGB", (960, 600), "#0b0c0e")
    d = ImageDraw.Draw(img)
    d.text((36, 26), "Sala do Colorista · ARA 847", font=fonte(30, True), fill="#e8e2d4")
    d.text((640, 34), "127.0.0.1:8470", font=fonte(18), fill="#8a8f98")
    # monitor
    d.rounded_rectangle([36, 76, 924, 392], 10, fill="#1c1e22", outline="#3a3f47", width=2)
    cena(d, 56, 96, 400, 262, CENAS["neutro"])
    cena(d, 504, 96, 400, 262, CENAS[preset])
    d.text((56, 362), "antes (neutro)", font=fonte(17), fill="#c9c2b2")
    d.text((504, 362), f"depois ({preset})", font=fonte(17, True), fill="#ffd27a")
    # mesa com trackballs
    d.rounded_rectangle([36, 412, 924, 572], 14, fill="#1a1c20", outline="#33363d")
    for i, rotulo in enumerate(["TEMPERATURA", "CONTRASTE", "SATURAÇÃO"]):
        cx = 200 + i * 280
        trackball(d, cx, 482, 52, angulo + i * 40)
        d.text((cx, 548), rotulo, font=fonte(15), fill="#c9c2b2", anchor="mm")
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    quadro("cinema", 25).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = []
    presets = ["neutro", "cinema", "vintage", "por-do-sol", "noite-fria", "noir"]
    for i, p in enumerate(presets):
        for passo in range(4):
            quadros.append(quadro(p, -60 + i * 24 + passo * 6).resize((720, 450)))
    quadros[0].save(
        os.path.join(RAIZ, "assets", "demo.gif"),
        save_all=True, append_images=quadros[1:], duration=220, loop=0,
    )
    print("print.png e demo.gif gerados")


if __name__ == "__main__":
    main()
