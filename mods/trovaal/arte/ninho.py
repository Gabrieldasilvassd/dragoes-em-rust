"""Desenha o ninho (palha trançada com brasa no fundo): python ninho.py"""
import random
from pathlib import Path
from PIL import Image
A = Path(__file__).parent.parent / 'resources/assets/trovaal/textures/block'; random.seed(7)
PALHA = [(196, 158, 62), (173, 134, 46), (214, 180, 86), (146, 108, 36), (122, 88, 30)]; BRASA = [(92, 44, 24), (140, 58, 24), (206, 98, 32), (70, 36, 24)]
topo, lado = Image.new('RGBA', (16, 16)), Image.new('RGBA', (16, 16))
for y in range(16):
    for x in range(16):
        d = ((x - 7.5) ** 2 + (y - 7.5) ** 2) ** .5
        c = random.choice(BRASA) if d < 4 else PALHA[4] if d < 5 else PALHA[(int(d * 1.3) + (x * 3 + y * 5) % 4 // 2 + random.randrange(2)) % 4]
        topo.putpixel((x, y), (*c, 255))
        lado.putpixel((x, y), (*(PALHA[4] if y % 5 == 4 else PALHA[((x + y * 2) // 2 + random.randrange(2)) % 4]), 255))
topo.save(A / 'ninho_topo.png'); lado.save(A / 'ninho_lado.png')
