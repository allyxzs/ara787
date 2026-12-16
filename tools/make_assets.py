#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460): rio com cachoeira,
comporta e boias de eventos descendo; o GIF faz as boias descerem."""
from PIL import Image, ImageDraw, ImageFont
import os
RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
W, H = 820, 460

def fonte(tam, negrito=False):
    nomes = ["/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if negrito
             else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
             "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
    for n in nomes:
        if os.path.exists(n):
            return ImageFont.truetype(n, tam)
    return ImageFont.load_default()

BOIAS = [(6, "criado"), (7, "pago"), (8, "cancelado"),
         (9, "estoque"), (10, "enviado"), (11, "entregue"), (12, "resumo")]

def cena(quadro=11):
    img = Image.new("RGB", (W, H), (191, 227, 216))
    d = ImageDraw.Draw(img)
    d.rectangle([0, 210, W, H], fill=(46, 143, 134))
    d.polygon([(0, 0), (280, 0), (200, H), (0, H)], fill=(61, 122, 78))
    d.polygon([(W, 0), (540, 0), (620, H), (W, H)], fill=(53, 107, 68))
    # cachoeira
    d.polygon([(355, 90), (465, 90), (490, 320), (330, 320)], fill=(234, 250, 242))
    for x in range(360, 470, 16):
        d.line([x, 96, x - 8, 314], fill=(150, 210, 195), width=5)
    d.ellipse([300, 300, 520, 356], fill=(255, 255, 255))
    # comporta
    d.rectangle([338, 58, 482, 92], fill=(138, 90, 51), outline=(93, 63, 34), width=3)
    for x in range(360, 482, 24):
        d.line([x, 58, x, 92], fill=(117, 80, 44), width=3)
    # letreiro
    d.rounded_rectangle([26, 22, 330, 118], radius=8, fill=(255, 247, 232), outline=(93, 63, 34), width=3)
    d.text((42, 38), "ARA 787", font=fonte(15, True), fill=(27, 127, 121))
    d.text((42, 58), "SSE & Streams", font=fonte(28, True), fill=(23, 63, 53))
    d.text((42, 94), "Last-Event-ID: 5 -> replay 6-12", font=fonte(14), fill=(76, 107, 93))
    # boias descendo com o quadro
    for i, (num, tipo) in enumerate(BOIAS):
        t = min(1.0, max(0.0, (quadro - i * 1.2) / 6))
        x = 238 + i * 57 + int(24 * t)
        y = 292 + int(88 * t) + (i % 2) * 22
        d.ellipse([x - 24, y - 24, x + 24, y + 24], fill=(228, 87, 46), outline=(255, 247, 232), width=6)
        d.text((x, y), str(num), font=fonte(17, True), fill=(255, 247, 232), anchor="mm")
        if quadro >= 11:
            d.text((x, y + 36), tipo, font=fonte(11), fill=(255, 247, 232), anchor="mm")
    return img

def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(11).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(q) for q in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=200, loop=0)
    print("print.png e demo.gif gerados")

if __name__ == "__main__":
    main()
