#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 111 com PIL.
Reflete a UI real: azul-marinho, vidro, azul/amarelo, trilha de
exercícios em pílulas e lacuna para completar."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parent.parent
ASSETS = RAIZ / "assets"
FONTE = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
FONTE_B = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
FONTE_M = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
AMARELO = (250, 204, 21)
AZUL = (56, 189, 248)

def f(tam, bold=False, mono=False):
    return ImageFont.truetype(FONTE_M if mono else (FONTE_B if bold else FONTE), tam)

def fundo(d, w, h):
    for y in range(h):
        t = y / h
        d.line([(0, y), (w, y)], fill=(int(6 + 4 * t), int(15 + 10 * t), int(38 + 22 * t)))
    d.ellipse([w - 420, -280, w + 180, 320], fill=(20, 52, 130))
    d.ellipse([-240, h - 300, 300, h + 220], fill=(58, 48, 8))

def vidro(d, caixa, raio=26):
    d.rounded_rectangle(caixa, radius=raio, fill=(16, 32, 74), outline=(70, 110, 200), width=2)

def pilula(d, x, y, texto):
    larg = 18 + int(d.textlength(texto, font=f(17)))
    d.rounded_rectangle([x, y, x + larg, y + 36], radius=18, fill=(22, 44, 100), outline=AZUL)
    d.text((x + 14, y + 7), texto, font=f(17), fill=(219, 234, 254))
    return x + larg + 10

def trilha(d, x, y, atual, certas):
    for i in range(12):
        cx = x + i * 62
        if i == atual:
            cor, texto = AMARELO, (17, 17, 17)
        elif i < certas:
            cor, texto = (37, 99, 235), (255, 255, 255)
        else:
            cor, texto = (24, 44, 96), (191, 219, 254)
        d.ellipse([cx, y, cx + 50, y + 50], fill=cor, outline=(120, 170, 240), width=2)
        rotulo = str(i + 1)
        d.text((cx + 25 - d.textlength(rotulo, font=f(20, True)) / 2, y + 12),
               rotulo, font=f(20, True), fill=texto)

def print_png():
    w, h = 1280, 800
    img = Image.new("RGB", (w, h)); d = ImageDraw.Draw(img)
    fundo(d, w, h)
    x = pilula(d, 56, 44, "ARA 111 · 127.0.0.1:1110")
    pilula(d, x, 44, "Fundamentos & Aprendizado")
    d.text((56, 104), "Python Essencial", font=f(62, True), fill=(239, 246, 255))
    d.text((58, 182), "Primeiros programas com exercícios guiados.", font=f(24), fill=(191, 219, 254))
    trilha(d, 56, 238, atual=4, certas=4)
    # exercício
    vidro(d, [56, 322, 820, 748], 28)
    pilula(d, 92, 350, "e05 · nível 2 · Repetição")
    d.text((92, 404), "Repetir com for", font=f(34, True), fill=(239, 246, 255))
    d.rounded_rectangle([92, 462, 784, 586], radius=18, fill=(3, 10, 29), outline=(37, 99, 235), width=2)
    d.text((120, 486), "for i in ___ (3):", font=f(26, mono=True), fill=(186, 230, 253))
    d.text((120, 530), "    print(i)", font=f(26, mono=True), fill=(186, 230, 253))
    d.rounded_rectangle([92, 612, 520, 668], radius=14, fill=(10, 22, 51), outline=(90, 130, 210), width=2)
    d.text((112, 626), "range", font=f(24, mono=True), fill=(239, 246, 255))
    d.rounded_rectangle([540, 612, 720, 668], radius=28, fill=AMARELO)
    d.text((578, 626), "Conferir", font=f(22, True), fill=(17, 17, 17))
    d.text((92, 692), "✅ Isso! range(3) gera 0, 1, 2.", font=f(20), fill=(167, 243, 208))
    # placar
    vidro(d, [844, 322, 1224, 748], 28)
    d.text((884, 356), "4/12", font=f(76, True), fill=AMARELO)
    d.text((886, 444), "ACERTOS NA TRILHA", font=f(15), fill=(147, 197, 253))
    d.rounded_rectangle([884, 496, 1184, 514], radius=9, fill=(40, 60, 120))
    d.rounded_rectangle([884, 496, 884 + 100, 514], radius=9, fill=AZUL)
    for i, (tit, nivel) in enumerate([("Saída e variáveis", "nível 1"),
                                      ("Listas e funções", "nível 2"),
                                      ("Dicionários e entrada", "nível 3")]):
        y = 548 + i * 62
        d.rounded_rectangle([884, y, 1184, y + 48], radius=16, fill=(22, 44, 100))
        d.text((904, y + 12), tit, font=f(18), fill=(219, 234, 254))
        d.text((1096, y + 13), nivel, font=f(15), fill=AMARELO)
    img.save(ASSETS / "print.png")

def demo_gif():
    w, h = 880, 540
    exercicios = [
        ('___("Olá, mundo!")', "print"),
        ("idade = ___  # 17", "17"),
        ("for i in ___(3):", "range"),
        ("frutas.___(\"banana\")", "append"),
        ("___ soma(a, b):", "def"),
    ]
    quadros = []
    for i, (codigo, resposta) in enumerate(exercicios):
        for fase in (0, 1):
            img = Image.new("RGB", (w, h)); d = ImageDraw.Draw(img)
            fundo(d, w, h)
            d.text((44, 32), "Python Essencial — complete a lacuna", font=f(31, True),
                   fill=(239, 246, 255))
            trilha(d, 44, 96, atual=i, certas=i)
            vidro(d, [44, 176, 836, 496], 26)
            d.rounded_rectangle([76, 210, 804, 320], radius=18, fill=(3, 10, 29),
                                outline=(37, 99, 235), width=2)
            mostrado = codigo.replace("___", resposta if fase else "___")
            d.text((104, 248), mostrado, font=f(30, mono=True),
                   fill=AMARELO if fase else (186, 230, 253))
            if fase:
                d.text((76, 356), f"✅ {resposta} — exercício {i + 1} certo!",
                       font=f(26, True), fill=(167, 243, 208))
                d.text((76, 404), f"Placar: {i + 1}/12", font=f(24), fill=(191, 219, 254))
            else:
                d.text((76, 356), "Qual palavra falta aqui?", font=f(24), fill=(191, 219, 254))
            quadros.append(img)
    quadros += [quadros[-1]] * 4
    quadros[0].save(ASSETS / "demo.gif", save_all=True, append_images=quadros[1:],
                    duration=620, loop=0)

if __name__ == "__main__":
    ASSETS.mkdir(exist_ok=True)
    print_png(); demo_gif()
    print("assets gerados: print.png, demo.gif")
