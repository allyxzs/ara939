#!/usr/bin/env python3
"""Gera assets/logo.svg, assets/print.png e assets/demo.gif do ARA 939
com PIL: sala de arquivo com caixas de processo, linha do tempo e a
lupa do auditor passeando pelos passos (dados fictícios da demo)."""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ASSETS = os.path.join(RAIZ, "assets")
os.makedirs(ASSETS, exist_ok=True)

PAPEL = (243, 234, 214)
MADEIRA = (110, 69, 31)
CAIXA = (185, 141, 85)
CAIXA_ESC = (138, 90, 43)
TINTA = (74, 47, 18)
SUAVE = (122, 92, 51)
VERMELHO = (163, 51, 39)
VERDE = (46, 107, 107)
FICHA = (255, 250, 240)

ACOES = ["classificar\nprioritário", "alertar\nestoque", "sugerir\nsubstituto",
         "aprovar\ndesconto", "enviar\nproposta", "agendar\nentrega",
         "confirmar\npagamento", "arquivar\nprocesso"]
CONF = [0.92, 0.88, 0.74, 0.54, 0.81, 0.67, 0.95, 0.90]


def fonte(tamanho, negrito=False, serif=True):
    if serif:
        nome = "DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf"
    else:
        nome = "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"
    return ImageFont.truetype(f"/usr/share/fonts/truetype/dejavu/{nome}", tamanho)


def logo():
    svg = """<svg xmlns="http://www.w3.org/2000/svg" width="240" height="240" viewBox="0 0 240 240">
  <rect width="240" height="240" rx="28" fill="#f3ead6"/>
  <rect x="28" y="52" width="120" height="84" fill="#b98d55" stroke="#6e451f" stroke-width="5"/>
  <rect x="28" y="52" width="120" height="22" fill="#6e451f"/>
  <rect x="58" y="92" width="60" height="30" fill="#f8f2df" stroke="#6e451f" stroke-width="3"/>
  <text x="88" y="114" text-anchor="middle" font-family="Georgia,serif" font-size="20" fill="#4a2f12">939</text>
  <line x1="20" y1="140" x2="220" y2="140" stroke="#6e451f" stroke-width="7"/>
  <line x1="30" y1="188" x2="210" y2="188" stroke="#6e451f" stroke-width="4"/>
  <circle cx="70" cy="188" r="10" fill="#6e451f"/>
  <circle cx="120" cy="188" r="10" fill="#a33327"/>
  <circle cx="170" cy="188" r="10" fill="#6e451f"/>
  <circle cx="120" cy="188" r="34" fill="#ffffff" fill-opacity="0.25" stroke="#333333" stroke-width="8"/>
  <line x1="145" y1="213" x2="172" y2="240" stroke="#333333" stroke-width="13" stroke-linecap="round"/>
</svg>
"""
    with open(os.path.join(ASSETS, "logo.svg"), "w", encoding="utf-8") as f:
        f.write(svg)


def cena(largura, altura, passo_lupa, titulo=True):
    img = Image.new("RGB", (largura, altura), PAPEL)
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(28, altura, 28):
        d.line([(0, y), (largura, y)], fill=(224, 210, 174), width=1)
    d.rectangle([6, 6, largura - 7, altura - 7], outline=MADEIRA, width=4)
    # Prateleira de caixas
    n = 6
    margem, vao = 40, 16
    cw = (largura - 2 * margem - (n - 1) * vao) / n
    for i in range(n):
        x = margem + i * (cw + vao)
        destaque = i == 3
        d.rectangle([x, 26, x + cw, 104], fill=CAIXA_ESC if destaque else CAIXA,
                    outline=VERMELHO if destaque else MADEIRA, width=4 if destaque else 2)
        d.rectangle([x, 26, x + cw, 44], fill=MADEIRA)
        d.rectangle([x + cw / 2 - 34, 58, x + cw / 2 + 34, 90], fill=(248, 242, 223),
                    outline=MADEIRA, width=2)
        d.text((x + cw / 2, 74), ["934","935","936","939","940","941"][i],
               font=fonte(19), fill=TINTA, anchor="mm")
    d.rectangle([margem - 6, 104, largura - margem + 6, 114], fill=MADEIRA)
    if titulo:
        d.text((largura / 2, 142), "ARA 939 · Auditoria de Agentes",
               font=fonte(30, negrito=True), fill=TINTA, anchor="mm")
        d.text((largura / 2, 172),
               "sala de arquivo · trilha fictícia · pontuação 76/100 · aprovado com ressalvas",
               font=fonte(16), fill=SUAVE, anchor="mm")
    # Linha do tempo
    y_trilho = int(altura * 0.52)
    x0, x1 = 90, largura - 90
    d.line([(x0 - 20, y_trilho), (x1 + 20, y_trilho)], fill=MADEIRA, width=4)
    xs = [x0 + (x1 - x0) * i / 7 for i in range(8)]
    # Curva de confiança tracejada
    pts = [(xs[i], y_trilho - (CONF[i] - 0.60) * 260) for i in range(8)]
    for a, b in zip(pts, pts[1:]):
        passos = 14
        for s in range(0, passos, 2):
            p = (a[0] + (b[0] - a[0]) * s / passos, a[1] + (b[1] - a[1]) * s / passos)
            q = (a[0] + (b[0] - a[0]) * (s + 1) / passos, a[1] + (b[1] - a[1]) * (s + 1) / passos)
            d.line([p, q], fill=VERDE, width=3)
    for i, x in enumerate(xs):
        acima = i % 2 == 0
        achado = i == 3
        y_caixa = y_trilho - 150 if acima else y_trilho + 56
        d.line([(x, y_trilho), (x, y_caixa + (94 if acima else 0))],
               fill=VERMELHO if achado else MADEIRA, width=2)
        d.rectangle([x - 68, y_caixa, x + 68, y_caixa + 94], fill=FICHA,
                    outline=VERMELHO if achado else MADEIRA, width=3 if achado else 2)
        d.text((x, y_caixa + 16), f"passo {i + 1}" + ("  (!)" if achado else ""),
               font=fonte(15, negrito=True), fill=VERMELHO if achado else TINTA, anchor="mm")
        d.multiline_text((x, y_caixa + 48), ACOES[i], font=fonte(13),
                         fill=(93, 69, 38), anchor="mm", align="center")
        d.text((x, y_caixa + 82), f"confiança {CONF[i]:.2f}".replace(".", ","),
               font=fonte(12), fill=VERDE, anchor="mm")
        d.ellipse([x - 14, y_trilho - 14, x + 14, y_trilho + 14],
                  fill=VERMELHO if achado else MADEIRA, outline=PAPEL, width=3)
        d.text((x, y_trilho), str(i + 1), font=fonte(15, negrito=True),
               fill=FICHA, anchor="mm")
    # Lupa sobre o passo escolhido
    lx = xs[passo_lupa]
    r = 74
    d.ellipse([lx - r, y_trilho - r, lx + r, y_trilho + r],
              fill=(255, 255, 255, 55), outline=(51, 51, 51), width=9)
    ang = math.radians(42)
    d.line([(lx + r * math.cos(ang), y_trilho + r * math.sin(ang)),
            (lx + (r + 66) * math.cos(ang), y_trilho + (r + 66) * math.sin(ang))],
           fill=(51, 51, 51), width=16)
    # Ficha resumida + carimbo
    y_ficha = altura - 118
    d.rectangle([40, y_ficha, largura - 40, altura - 30], fill=FICHA, outline=MADEIRA, width=2)
    d.text((58, y_ficha + 12), "FICHA DO PROCESSO", font=fonte(13), fill=SUAVE)
    textos = [
        "passo 1 · classificar prioritário — regra: urgência alta → fila prioritária",
        "passo 2 · alertar estoque — regra: estoque ≤ 5 gera alerta de reposição",
        "passo 3 · sugerir substituto — alternativa descartada: aguardar reposição",
        "passo 4 · aprovar desconto — (!) sem alternativa, confiança 0,54, regra genérica",
        "passo 5 · enviar proposta — regra: só sai com validade declarada (7 dias)",
        "passo 6 · agendar entrega — alternativa descartada: janela da tarde",
        "passo 7 · confirmar pagamento — confiança 0,95, valor conferido",
        "passo 8 · arquivar processo — sem pendências, caixa 939",
    ]
    d.text((58, y_ficha + 40), textos[passo_lupa], font=fonte(17), fill=TINTA)
    d.text((58, y_ficha + 66), "entradas · regra aplicada · alternativa descartada · achados A01–A08",
           font=fonte(14), fill=SUAVE)
    carimbo = Image.new("RGBA", (330, 56), (0, 0, 0, 0))
    dc = ImageDraw.Draw(carimbo)
    dc.rectangle([2, 2, 327, 53], outline=VERMELHO + (255,), width=4)
    dc.text((165, 28), "APROVADO COM RESSALVAS", font=fonte(19, negrito=True),
            fill=VERMELHO + (255,), anchor="mm")
    carimbo = carimbo.rotate(7, expand=True, resample=Image.BICUBIC)
    img.paste(carimbo, (largura - 380, y_ficha - 6), carimbo)
    return img


def main():
    logo()
    print_img = cena(1180, 760, 3)
    print_img.save(os.path.join(ASSETS, "print.png"))
    quadros = []
    for passo in range(8):
        quadros.append(cena(900, 620, passo).convert("P", palette=Image.ADAPTIVE, colors=128))
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=1100, loop=0)
    print("assets gerados: logo.svg, print.png, demo.gif")


if __name__ == "__main__":
    main()
