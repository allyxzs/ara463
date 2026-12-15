#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) desenhando o teatro
de marionetes com PIL, a partir do elenco real da demo."""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
W, H = 820, 460
SERIF = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
SERIF_I = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Italic.ttf"
MONO = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"

VELUDO, VELUDO_C, VELUDO_E = (109, 20, 32), (147, 32, 47), (71, 12, 21)
OURO, PAPEL, TINTA, MADEIRA = (201, 162, 39), (243, 233, 210), (43, 29, 18), (74, 50, 32)
FIGURINO = {"GET": (46, 107, 79), "POST": (39, 75, 115), "DELETE": (147, 32, 47)}

BONECOS = [
    ("GET", "/api/usuarios", "200", "Lista de usuários"),
    ("GET", "/api/usuarios/:id", "200", "Um usuário"),
    ("POST", "/api/pedidos", "201", "Criar pedido"),
    ("GET", "/api/relatorio", "200 · 250ms", "Relatório lento"),
    ("DELETE", "/api/usuarios/:id", "204", "Apagar usuário"),
]


def fonte(caminho, tam):
    return ImageFont.truetype(caminho, tam)


def cortina(d, x0, largura, altura):
    for x in range(x0, x0 + largura, 16):
        d.rectangle([x, 0, x + 7, altura], fill=VELUDO_E)
        d.rectangle([x + 7, 0, x + 13, altura], fill=VELUDO_C)
        d.rectangle([x + 13, 0, x + 16, altura], fill=VELUDO)


def boneco(d, cx, topo, metodo, balanco=0.0):
    cor = FIGURINO[metodo]
    dx = int(math.sin(balanco) * 5)
    d.rectangle([cx - 42, topo, cx + 42, topo + 6], fill=(107, 74, 44))
    d.rectangle([cx - 5, topo - 6, cx + 5, topo + 10], fill=MADEIRA)
    maos = [(cx - 34 + dx, topo + 92), (cx + 34 + dx, topo + 92)]
    pes = [(cx - 12 + dx, topo + 140), (cx + 12 + dx, topo + 140)]
    for (fx, fy), (tx, ty) in [
        ((cx - 36, topo + 6), maos[0]), ((cx + 36, topo + 6), maos[1]),
        ((cx, topo + 6), (cx + dx, topo + 44)),
        ((cx - 18, topo + 6), pes[0]), ((cx + 18, topo + 6), pes[1]),
    ]:
        d.line([fx, fy, tx, ty], fill=(232, 217, 176), width=1)
    hx, hy = cx + dx, topo + 58
    d.ellipse([hx - 14, hy - 14, hx + 14, hy + 14], fill=(233, 196, 150), outline=(138, 90, 51), width=2)
    d.pieslice([hx - 14, hy - 18, hx + 14, hy + 4], 180, 360, fill=cor)
    d.ellipse([hx - 6, hy - 2, hx - 3, hy + 1], fill=TINTA)
    d.ellipse([hx + 3, hy - 2, hx + 6, hy + 1], fill=TINTA)
    d.arc([hx - 6, hy + 2, hx + 6, hy + 10], 15, 165, fill=(138, 59, 46), width=2)
    d.polygon([(hx - 13, hy + 16), (hx + 13, hy + 16), (hx + 20, hy + 56), (hx - 20, hy + 56)],
              fill=cor, outline=TINTA)
    d.ellipse([hx - 2, hy + 26, hx + 2, hy + 30], fill=OURO)
    d.line([hx - 11, hy + 22, maos[0][0], maos[0][1]], fill=cor, width=7)
    d.line([hx + 11, hy + 22, maos[1][0], maos[1][1]], fill=cor, width=7)
    d.line([hx - 8, hy + 56, pes[0][0], pes[0][1]], fill=(58, 44, 28), width=7)
    d.line([hx + 8, hy + 56, pes[1][0], pes[1][1]], fill=(58, 44, 28), width=7)
    d.ellipse([pes[0][0] - 8, pes[0][1], pes[0][0] + 8, pes[0][1] + 6], fill=TINTA)
    d.ellipse([pes[1][0] - 8, pes[1][1], pes[1][0] + 8, pes[1][1] + 6], fill=TINTA)


def cena(visiveis=5, abertura=1.0, quadro=0, legenda=""):
    im = Image.new("RGB", (W, H), (24, 13, 8))
    d = ImageDraw.Draw(im, "RGBA")
    # fundo do palco com luz
    for r in range(330, 0, -10):
        tom = int(58 + (330 - r) / 330 * 90)
        d.ellipse([W // 2 - r * 1.5, -r, W // 2 + r * 1.5, r * 1.15], fill=(tom, int(tom * 0.72), int(tom * 0.42)))
    # assoalho
    for y in range(H - 62, H, 13):
        d.rectangle([0, y, W, y + 11], fill=(90, 61, 34))
        d.line([0, y + 12, W, y + 12], fill=(46, 29, 16), width=2)
    # bonecos
    xs = [150, 280, 410, 540, 670]
    for i, (metodo, caminho, status, nome) in enumerate(BONECOS[:visiveis]):
        boneco(d, xs[i], 118, metodo, balanco=quadro / 6 + i)
        d.text((xs[i], 292), nome, font=fonte(SERIF, 14), fill=PAPEL, anchor="ma")
        placa = f"{metodo} {caminho.replace(chr(47)+'api','')} -> {status}"
        tw = d.textlength(placa, font=fonte(MONO, 10))
        d.rounded_rectangle([xs[i] - tw / 2 - 6, 314, xs[i] + tw / 2 + 6, 334], 3, fill=PAPEL)
        d.text((xs[i], 318), placa, font=fonte(MONO, 10), fill=TINTA, anchor="ma")
    # cortinas (abertura anima a largura)
    larg = int(58 + (1 - abertura) * 300)
    cortina(d, 0, larg, H)
    cortina(d, W - larg, larg, H)
    # sanca
    cortina(d, 0, W, 52)
    d.rectangle([0, 52, W, 57], fill=OURO)
    d.text((W // 2, 66), "ARA 463 · Dublê", font=fonte(SERIF, 30), fill=PAPEL, anchor="ma")
    d.text((W // 2, 102), "cada rota, um boneco — nenhuma rede", font=fonte(SERIF_I, 14),
           fill=(216, 196, 154), anchor="ma")
    if legenda:
        d.rounded_rectangle([W // 2 - 330, H - 44, W // 2 + 330, H - 12], 4, fill=(20, 10, 6, 215))
        d.text((W // 2, H - 38), legenda, font=fonte(MONO, 14), fill=(255, 238, 194), anchor="ma")
    return im


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(5, 1.0, 3).save(os.path.join(RAIZ, "assets", "print.png"))

    quadros = []
    for i in range(10):  # cortina abre
        quadros.append(cena(0, i / 9, i))
    legendas = [
        "GET /api/usuarios -> 200",
        "GET /api/usuarios/7 -> 200  {\"id\":\"7\"}",
        "POST /api/pedidos -> 201  {\"pedido\":1042}",
        "GET /api/relatorio -> 200  (atraso de 250ms)",
        "DELETE /api/usuarios/7 -> 204",
    ]
    for i in range(5):  # bonecos entram um a um
        for j in range(6):
            quadros.append(cena(i + 1, 1.0, 10 + i * 6 + j, legendas[i]))
    for j in range(8):  # reverência final
        quadros.append(cena(5, 1.0, 40 + j, "5 bonecos · 5 cenas · segredos mascarados"))
    quadros[0].save(
        os.path.join(RAIZ, "assets", "demo.gif"),
        save_all=True, append_images=quadros[1:], duration=180, loop=0,
    )
    print(f"print.png e demo.gif ({len(quadros)} quadros) gerados em assets/")


if __name__ == "__main__":
    main()
