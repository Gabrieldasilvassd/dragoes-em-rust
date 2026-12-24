"""Arte do launcher em pixel art: desenha em 225x130 e o programa amplia 4x sem suavizar."""
import runpy, sys, random, math
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw
A = Path(__file__).parent; r = random.Random(7); W, H = 225, 130
c = lambda h: tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))
im = Image.new('RGB', (W, H)); px = im.load(); d = ImageDraw.Draw(im)
# céu do entardecer em faixas, com pontilhado entre as cores
CEU = [c(x) for x in ('#1b1b3a', '#2b2352', '#46306b', '#6f3d78', '#a34f73', '#d56a5f', '#f0924f', '#fbc15e')]
B = ((0, 8, 2, 10), (12, 4, 14, 6), (3, 11, 1, 9), (15, 7, 13, 5))
for y in range(H):
    for x in range(W): f = min(6.99, y / 92 * 7); i = int(f); px[x, y] = CEU[min(7, i + ((f - i) * 16 > B[y % 4][x % 4] + .5))]
for _ in range(38): x, y = r.randrange(W), r.randrange(34); px[x, y] = c(r.choice(('#cfc7ff', '#fff3d6', '#8f86c9')))
d.rectangle((148, 60, 165, 77), c('#ffe29a')); d.rectangle((150, 62, 163, 75), c('#fff4cf'))  # sol quadrado
for x, y, w in ((6, 50, 34), (74, 38, 40), (120, 58, 30), (186, 52, 36)):  # nuvens em blocos
    d.rectangle((x, y, x + w, y + 3), c('#e9a08c')); d.rectangle((x + 5, y - 3, x + w - 8, y - 1), c('#ffd0a8')); d.rectangle((x + 3, y + 4, x + w - 5, y + 5), c('#a85f78'))
def serra(base, alt, cor, topo, s, passo=4):
    q = random.Random(s); y = base
    for x in range(0, W, passo):
        y = max(base - alt, min(base, y + q.choice((-4, -4, 0, 4, 4, -2, 2)))); d.rectangle((x, y, x + passo - 1, H), c(cor)); d.rectangle((x, y, x + passo - 1, y + 1), c(topo))
serra(84, 22, '#6a3f73', '#8c5282', 3); serra(94, 14, '#43305f', '#5b3f74', 8)
def bloco(x0, y0, x1, y1, cores, s=1, tam=2):  # textura de blocos, sem suavizar
    q = random.Random(s); d.rectangle((x0, y0, x1, y1), c(cores[0]))
    for y in range(y0, y1 + 1, tam):
        for x in range(x0 + (y // tam % 2) * tam, x1 + 1, tam * 2):
            if q.random() < .55: d.rectangle((x, y, min(x1, x + tam - 1), min(y1, y + tam - 1)), c(q.choice(cores[1:])))
PEDRA, SOMBRA, TELHA = ('#7d7f8c', '#8d909c', '#6c6e7b', '#9a9ca8'), ('#565868', '#4b4d5c', '#606273'), ('#2f56a6', '#3a67bf', '#274a90')
def janela(x, y): d.rectangle((x, y, x + 1, y + 3), c('#ffcf5a')); px[x, y] = c('#fff0a8')
def torre(x, y, w, h, s, cone=True):
    bloco(x, y, x + w - 1, y + h, PEDRA, s); bloco(x + w - w // 3, y, x + w - 1, y + h, SOMBRA, s + 1); bloco(x - 2, y - 3, x + w + 1, y, PEDRA, s + 2)
    for i in range(x - 2, x + w + 1, 4): d.rectangle((i, y - 6, i + 1, y - 4), c('#8d909c'))
    if cone:
        for k in range((w + 4) // 2): d.rectangle((x - 2 + k, y - 5 - 2 * k, x + w + 1 - k, y - 4 - 2 * k), c(TELHA[k % 2])); d.point((x - 2 + k, y - 5 - 2 * k), c('#7fa5ee'))
        t = y - 5 - (w + 4); m = x + w // 2; d.line((m, t - 7, m, t), c('#4b4d5c')); d.rectangle((m + 1, t - 7, m + 6, t - 4), c('#c4263a')); d.rectangle((m + 5, t - 6, m + 6, t - 5), c('#e8bd5e'))
    for j in range(y + 5, y + h - 4, 11): janela(x + w // 3, j)
# colina em degraus e castelo
for i, (a, b, y) in enumerate(((78, 206, 104), (86, 198, 100), (94, 190, 96))): bloco(a, y, b, H, ('#3f6b38', '#4a7a3f', '#375f33'), 20 + i); d.rectangle((a, y, b, y), c('#79ad50'))
torre(130, 60, 18, 36, 1); torre(112, 70, 11, 26, 2); torre(158, 68, 12, 28, 3)
bloco(100, 78, 184, 97, PEDRA, 5); bloco(100, 92, 184, 97, SOMBRA, 6)
for i in range(100, 184, 6): d.rectangle((i, 74, i + 2, 77), c('#9a9ca8'))
torre(95, 70, 10, 28, 7); torre(179, 70, 10, 28, 8)
d.rectangle((134, 84, 145, 97), c('#3a3c49')); d.rectangle((136, 86, 143, 97), c('#4a2f1b')); d.line((139, 86, 139, 97), c('#2c1a0e')); d.rectangle((136, 91, 143, 91), c('#8f94a4'))
for x in (131, 148): d.rectangle((x, 86, x, 88), c('#6b4423')); d.point((x, 85), c('#ffd75a')); d.point((x, 84), c('#ff8c2e'))
for x in (108, 122, 156, 170): d.rectangle((x, 80, x + 3, 88), c('#c4263a')); d.rectangle((x + 1, 82, x + 2, 84), c('#e8bd5e')); d.point((x, 88), c('#7d7f8c')); d.point((x + 3, 88), c('#7d7f8c'))
# vila
def casa(x, y, w, s):
    bloco(x, y, x + w, y + 11, ('#d9c7a0', '#cdb98d', '#e3d3b0'), s)
    for i in (x, x + w // 2, x + w): d.line((i, y, i, y + 11), c('#4a2f1b'))
    d.line((x, y, x + w, y), c('#4a2f1b'))
    for k in range(w // 2 // 2 + 2): d.rectangle((x - 3 + 2 * k, y - 1 - 2 * k, x + w + 3 - 2 * k, y - 2 * k), c(('#7a4a2a', '#69401f')[k % 2]))
    janela(x + 3, y + 4); d.rectangle((x + w - 5, y + 5, x + w - 3, y + 11), c('#4a2f1b'))
casa(62, 97, 16, 31); casa(196, 98, 17, 32); casa(38, 100, 14, 33)
def pinheiro(x, y, h):
    d.rectangle((x, y - 3, x + 1, y), c('#4a2f1b'))
    for k in range(h): w = 1 + (h - k) - (k % 2); d.rectangle((x - w, y - 5 - 2 * k, x + 1 + w, y - 4 - 2 * k), c(('#24492f', '#2f5c39')[k % 2]))
for x, y, h in ((84, 110, 7), (56, 110, 6), (20, 110, 9), (30, 112, 7), (190, 110, 7), (220, 110, 9), (8, 112, 6)): pinheiro(x, y, h)
# chão em blocos de grama, terra e minério
q = random.Random(4)
for x in range(0, W, 8):
    for n, y in enumerate(range(109, H, 8)):
        if n == 0: bloco(x, y, x + 7, y + 7, ('#79553a', '#8a6244', '#664630'), x, 1); bloco(x, y, x + 7, y + 2, ('#5f9b3c', '#74b548', '#4f8533'), x + 1, 1); [d.line((x + k, y + 3, x + k, y + 3 + q.randint(0, 1)), c('#5f9b3c')) for k in range(8) if q.random() < .6]
        else:
            bloco(x, y, x + 7, y + 7, ('#5a5c66', '#676974', '#4d4f59'), x * 3 + n, 1); m = q.random()
            if m < .22: [d.rectangle((x + a, y + b, x + a + 1, y + b), c(q.choice(('#f2d07a', '#e0a526') if m < .11 else ('#ff6b78', '#c4182c')))) for a, b in ((1, 2), (4, 1), (3, 5), (5, 4))]
for y in range(117, H): [px.__setitem__((x, y), tuple(int(v * (.62 - (y - 117) * .02)) for v in px[x, y])) for x in range(W)]
# raio e o Trovaal, com o modelo do próprio jogo
p = [(212, 0)]; rr = random.Random(12)
while p[-1][1] < 62: p.append((p[-1][0] + rr.choice((-5, -3, 3, 4)), p[-1][1] + rr.randint(5, 9)))
d.line(p, c('#7fd0ff'), 3); d.line(p, c('#f2fbff'), 1)
sys.argv = ['gerar.py']; render = runpy.run_path(str(A.parent / 'src/mods/trovaal/arte/gerar.py'))['render']
a = render('planar', 138, 22, 900, 8.5); t = Image.fromarray(np.dstack([a, (a != np.array([232, 236, 242])).any(2) * np.uint8(255)])); t = t.crop(t.getbbox()); k = 74 / t.width
al = t.getchannel('A').resize((74, round(t.height * k)), Image.BOX).point(lambda v: 255 if v > 90 else 0); t = t.convert('RGBa').resize(al.size, Image.BOX).convert('RGBA').convert('RGB').point(lambda v: min(255, int(v * 1.35 + 14))).quantize(20).convert('RGB')
pos = (146, 3); borda = Image.new('L', (al.width + 2, al.height + 2))
for x, y in ((0, 1), (2, 1), (1, 0), (1, 2)): borda.paste(255, (x, y), al)
im.paste(c('#120f26'), (pos[0] - 1, pos[1] - 1), borda); im.paste(t, pos, al)
# título em blocos de pedra com borda dourada (letras desenhadas aqui, 5x8)
L = {'E': '11111 10000 10000 11110 10000 10000 10000 11111', 'L': '10000 10000 10000 10000 10000 10000 10000 11111', 'D': '11110 10001 10001 10001 10001 10001 10001 11110', 'R': '11110 10001 10001 10001 11110 10100 10010 10001', 'A': '01110 10001 10001 10001 11111 10001 10001 10001', 'V': '10001 10001 10001 10001 10001 01010 01010 00100'}
G = 2; m = Image.new('L', (W, H)); x = 9
for ch in 'ELDRAVAR':
    for y, l in enumerate(L[ch].split()):
        for i, b in enumerate(l): b == '1' and m.paste(255, (x + i * G, 10 + y * G * 1, x + i * G + G, 10 + y * G + G))
    x += 6 * G
def pinta(cor, dx, dy): im.paste(c(cor), (dx, dy), m)
for dx in range(-1, 2):
    for dy in range(-1, 4): pinta('#0e0b1c', dx, dy)
for dy in (2, 1): pinta('#7a4d14' if dy > 1 else '#a8701f', 0, dy)
o = Image.new('RGB', (W, H)); od = ImageDraw.Draw(o); [od.line((0, y, W, y), c(('#fff2b8', '#fbdc82', '#f2c55c', '#e6b04a', '#d99c3a')[min(4, max(0, (y - 10) // 3))])) for y in range(H)]
[o.putpixel((x, y), c('#fff9dc')) for y in range(10, 26) for x in range(W) if r.random() < .05]; im.paste(o, (0, 0), m)
im.save(A / 'fundo.png'); im.resize((900, 520), 0).save(A / 'build/arte.png')
# ícone: cabeça de dragão 16x16
I = '''................
..s..........s..
..ss........ss..
...ss......ss...
...sbb.bb.bbs...
....bBBBBBBb....
...bBBBBBBBBb...
...bBcwBBcwBb...
...bBccBBccBb...
...bBBBBBBBBb...
....bBBBBBBb....
....bBLLLLBb....
....bLkLLkLb....
.....bLLLLb.....
......wbbw......
................'''.split('\n')
ic = Image.new('RGBA', (16, 16)); [ic.putpixel((x, y), c({'s': '#dfe5ee', 'b': '#16204a', 'B': '#2c4fa8', 'c': '#4fe3f0', 'w': '#ffffff', 'L': '#7f9be0', 'k': '#0d1230'}[ch]) + (255,)) for y, l in enumerate(I) for x, ch in enumerate(l) if ch != '.']; ic.save(A / 'icone.png')
