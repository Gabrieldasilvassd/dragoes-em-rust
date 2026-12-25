"""As cartas das torres em pixel art, desenhadas aqui: 108x108 por carta de src/torres.rs, dois pontos por ponto da interface, mostrada três casas de baú por três.
Cada peça é uma máscara com relevo: a luz vem de cima à esquerda e cai numa rampa de sete cores com pontilhado. Rode depois de gerar.py."""
import json, random, re, sys
from math import cos, pi, sin, tau
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFont
M = Path(__file__).resolve().parent.parent; R = M / 'resources/assets/eldravar'
RS = (M / 'src/torres.rs').read_text(encoding='utf-8').split('pub const CARTAS')[1].split('];')[0]
CARTAS = re.findall(r'\("(\w+)", "([^"]+)", "([^"]+)", (\d)\)', RS)
COR = dict(forca='b8402c', vida='b03a5c', ferro='54708c', passo='3f9a86', sangue='8a1c34', espinho='4c8234', critico='c08a24', cura='c4762c', carrasco='6a48a4', fenix='cc5a1c', ganancia='2c8c58', explosao='a8481c', maos='6c7488', geada='3c8cc4')
W, H = 76, 52; CX, CY = 38, 26
B4 = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16 - .47
rgb = lambda h: np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], float)
def rampa(h):
    """Escuro puxa para o roxo e claro para o amarelo, como se pinta à mão."""
    c = rgb(h); e, l = np.array([24, 12, 40.]), np.array([255, 246, 206.])
    return np.array([c + (e - c) * t for t in (.8, .6, .36, .15)] + [c] + [c + (l - c) * t for t in (.34, .72)])
ACO, OURO, PAU, COURO, OSSO = 'a4b2c8', 'dca032', '7c4c2a', '8a5430', 'd8ccaa'
def pol(*p): return lambda d: d.polygon([(round(x), round(y)) for x, y in p], fill=255)
def cir(x, y, r, s=None): return lambda d: d.ellipse((x - r, y - (s or r), x + r, y + (s or r)), fill=255)
def ret(a, b, c, e): return lambda d: d.rectangle((a, b, c, e), fill=255)
def lin(w, *p): return lambda d: d.line([(round(x), round(y)) for x, y in p], fill=255, width=w, joint='curve')
def gira(p, a, x=CX, y=CY, s=1): return [(x + s * (u * cos(a) - v * sin(a)), y + s * (u * sin(a) + v * cos(a))) for u, v in p]
def incha(m):
    n = m.copy(); n[1:] |= m[:-1]; n[:-1] |= m[1:]; n[:, 1:] |= m[:, :-1]; n[:, :-1] |= m[:, 1:]; return n
def fora_e_dentro(m, k):
    d, q = np.zeros(m.shape), m.copy()
    for _ in range(k): d += q; q = q & ~incha(~q)
    return d
class Cena:
    def __init__(s, cor, seed):
        s.rng = random.Random(seed); y, x = np.mgrid[0:H, 0:W]; r = rampa(cor); s.y, s.x = y, x; s.a = np.zeros((H, W, 3))
        # Fundo: parede de pedra no escuro, com o clarão da carta no meio e raios.
        d = np.hypot((x - CX) / 1.25, y - CY); raio = np.cos(np.arctan2(y - CY, x - CX) * 12) * .35
        fiada = y // 8; junta = (y % 8 == 0) | ((x + fiada % 2 * 7) % 14 == 0); pedra = np.random.RandomState(seed).rand(H // 8 + 2, W // 14 + 3)[fiada, (x + fiada % 2 * 7) // 14]
        v = 3.9 - d / 8.2 + np.where(d < 30, raio, 0) + (pedra - .5) * .9 - junta * .9 + B4[y % 4, x % 4]
        s.a[:] = r[np.clip(v.round(), 0, 4).astype(int)] * .8
    def mask(s, f):
        im = Image.new('L', (W, H)); [g(ImageDraw.Draw(im)) for g in (f if isinstance(f, (list, tuple)) else [f])]; return np.array(im) > 0
    def peca(s, f, cor, k=4, luz=3.6, tex=0., borda=True, dentro=None):
        m = s.mask(f)
        if dentro is not None: m &= dentro
        h = fora_e_dentro(m, k); gy, gx = np.gradient(np.pad(h, 1)); g = (gx + gy)[1:-1, 1:-1]; r = rampa(cor)
        v = luz + 1.5 * g + (CY - s.y) * .02 + B4[s.y % 4, s.x % 4] * .7
        if tex: v = v + (np.random.RandomState(len(cor) + int(m.sum())).rand(H, W) - .5) * tex
        if borda: s.a[incha(m) & ~m] = r[0] * .45
        s.a[m] = r[np.clip(v.round(), 1 if borda else 0, 6).astype(int)][m]; return m
    def px(s, cor, *p):
        for x, y in p:
            if 0 <= round(x) < W and 0 <= round(y) < H: s.a[round(y), round(x)] = rgb(cor)
    def brilho(s, x, y, n=2, cor='ffffff'): s.px(cor, (x, y), *[(x + i * a, y + i * b) for i in range(1, n + 1) for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1))])
    def faiscas(s, n, *cores, area=(3, 73, 2, 50)):
        for _ in range(n):
            x, y = s.rng.uniform(*area[:2]), s.rng.uniform(*area[2:]); c = s.rng.choice(cores); s.px(c, (x, y)); s.rng.random() < .4 and s.px(c, (x, y - 1))
    def chama(s, x, y, w, h, fase=0.):
        for k, c in ((1, 'b8301c'), (.74, 'ee7a1e'), (.48, 'ffc63a'), (.24, 'fff4b0')):
            e = [(x + w * k * (1 - t) ** .8 * (1 if t < .15 else .9) * sin(pi * min(1, .35 + t)) + sin(t * 5 + fase) * w * .28 * t, y - h * (.25 + .75 * k) * t) for t in np.linspace(0, 1, 9)]
            d = [(x - w * k * (1 - t) ** .8 * sin(pi * min(1, .35 + t)) + sin(t * 5 + fase) * w * .28 * t, y - h * (.25 + .75 * k) * t) for t in np.linspace(1, 0, 9)]
            s.peca(pol(*e, *d), c, 1, 4, borda=k == 1)
    def espada(s, a, x=CX, y=CY, e=1., lamina=ACO, guarda=OURO, joia='c8283c'):
        g = lambda *p: gira(p, a, x, y, e)
        s.peca(pol(*g((-1.6, 12), (1.6, 12), (1.6, 20), (-1.6, 20))), COURO, 2)
        for i in range(3): s.px('c89a5a', *g((-1, 13 + 2.4 * i), (0, 13.6 + 2.4 * i), (1, 14.2 + 2.4 * i)))
        s.peca(pol(*g((0, -26), (4, -20), (3.4, 10), (-3.4, 10), (-4, -20))), lamina, 3, 3.8)
        s.a[s.mask(lin(1, *g((0, -19), (0, 8))))] = rampa(lamina)[2]
        s.peca(pol(*g((-10, 9), (-8, 7.4), (0, 9.4), (8, 7.4), (10, 9), (8, 12), (0, 13.4), (-8, 12))), guarda, 2)
        p = g((0, 11), (0, 22)); s.peca(cir(*p[0], 1.7 * e), joia, 2, 4); s.peca(cir(*p[1], 2.4 * e), guarda, 2); s.px('ffffff', (p[0][0] - 1, p[0][1] - 1))
    def caveira(s, x, y, e=1.):
        s.peca([cir(x, y, 8 * e, 7 * e), ret(round(x - 4.5 * e), round(y + 4 * e), round(x + 4.5 * e), round(y + 10 * e))], OSSO, 4, 4)
        for q in (-1, 1): s.peca(cir(x + q * 3.4 * e, y + 1.5 * e, 2.1 * e, 2.4 * e), '3a1c3c', 1, 1, borda=False); s.px('ff5a3c', (x + q * 3.4 * e, y + 1.5 * e))
        s.px('3a1c3c', (x, y + 4.4 * e), (x, y + 5.4 * e)); [s.px('6a5444', (x + i * 2, y + 8 * e), (x + i * 2, y + 9 * e)) for i in (-1, 0, 1)]
def desenho(k, c):
    if k == 'forca':
        for i, (x, h) in enumerate(((22, 20), (30, 32), (46, 34), (54, 21), (38, 24))): c.chama(x, 52, 6, h, i * 1.7)
        c.espada(0, CX, 27, 1.02); c.brilho(36, 8, 3); c.faiscas(26, 'ffc63a', 'ee7a1e', 'fff4b0')
    elif k == 'vida':
        cor = lambda s, y: [(CX + s * 16 * sin(t * tau / 48) ** 3, y - s * (13 * cos(t * tau / 48) - 5 * cos(2 * t * tau / 48) - 2 * cos(3 * t * tau / 48) - cos(4 * t * tau / 48))) for t in range(48)]
        for s in (-1, 1):
            for i in range(4): c.peca(pol((CX + s * 12, 30 - i * 3), (CX + s * (34 - i * 3), 12 + i * 7), (CX + s * (30 - i * 3), 19 + i * 7), (CX + s * 12, 38 - i * 2)), OURO, 2, 3 + i * .3)
        c.peca(pol(*cor(1.36, 24)), OURO, 3); m = c.peca(pol(*cor(1.12, 24)), 'd82848', 7, 3.3)
        for a in ((CX, 17, CX - 10, 26), (CX - 10, 26, CX, 41), (CX, 17, CX + 10, 26), (CX + 10, 26, CX, 41), (CX - 17, 20, CX - 10, 26), (CX + 17, 20, CX + 10, 26)): c.a[c.mask(lin(1, a[:2], a[2:])) & m] = rgb('ff8494')
        c.peca(pol((CX - 13, 15), (CX - 7, 12), (CX - 5, 15), (CX - 12, 20)), 'ffd0d4', 1, 5, borda=False); c.brilho(CX + 11, 14, 2); c.faiscas(18, 'ffb0bc', 'ffe0a0')
    elif k == 'ferro':
        e = lambda s: [(CX + s * x, 25 + s * y) for x, y in ((0, -23), (9, -20), (19, -20), (19, -2), (14, 11), (0, 23), (-14, 11), (-19, -2), (-19, -20), (-9, -20))]
        c.espada(.85, 38, 26, .98); c.espada(-.85, 38, 26, .98); c.peca(pol(*e(1)), OURO, 3); c.peca(pol(*e(.86)), ACO, 3, 3.2, .8); m = c.peca(pol(*e(.68)), '3c64a0', 5, 3, .5)
        c.peca([ret(CX - 2, 9, CX + 2, 41), ret(CX - 13, 19, CX + 13, 23)], ACO, 2, 4, dentro=m); c.peca(cir(CX, 21, 6), OURO, 3); c.peca(cir(CX, 21, 3), '3cc0e0', 3, 4)
        for x, y in ((-15, -17), (15, -17), (-15, -4), (15, -4), (-9, 12), (9, 12)): c.px('fff4c8', (CX + x, 25 + y)); c.px('4a3420', (CX + x + 1, 26 + y))
        c.brilho(26, 10, 2)
    elif k == 'passo':
        for i in range(5): c.peca(pol((34, 14 + i * 4), (8 + i * 4, 3 + i * 7), (6 + i * 4, 7 + i * 7), (14 + i * 3, 11 + i * 6), (34, 20 + i * 3)), 'e4f0ec', 2, 4.4 - i * .35)
        c.peca(pol((31, 6), (49, 6), (48, 28), (62, 34), (65, 42), (30, 42), (31, 26)), COURO, 5, 3.6, .7); c.peca(pol((29, 41), (66, 41), (65, 46), (44, 46), (43, 45), (40, 47), (29, 47)), '4a3028', 2)
        c.peca(pol((29, 4), (51, 4), (51, 10), (29, 10)), OURO, 2); c.peca(pol((30, 25), (49, 23), (50, 28), (31, 31)), OURO, 2); c.peca(cir(41, 27, 3), '30d0a8', 2, 4)
        for i in range(4): c.px('f0d8a0', (43 + i * 4, 32 + i * 1.6), (42 + i * 4, 34 + i * 1.6))
        for y in (12, 22, 44): c.px('c8fff0', *[(x, y) for x in range(2, 2 + y // 2)])
        c.brilho(63, 12); c.faiscas(14, 'c8fff0', '7ce0c8')
    elif k == 'sangue':
        c.peca(cir(CX, 20, 17), 'd8405a', 9, 3.4, .9)
        for s in (-1, 1):
            c.peca(pol((CX + s * 3, 18), (CX + s * 12, 6), (CX + s * 22, 3), (CX + s * 35, 12), (CX + s * 30, 15), (CX + s * 28, 23), (CX + s * 22, 19), (CX + s * 18, 28), (CX + s * 12, 23), (CX + s * 6, 31)), '4c2c54', 3, 3)
            for q in ((22, 19), (35, 12), (12, 23)): c.a[c.mask(lin(1, (CX + s * 13, 7), (CX + s * q[0], q[1])))] = rgb('8c5c90')
        c.peca([cir(CX, 20, 6, 8), pol((CX - 6, 15), (CX - 6, 7), (CX - 1, 12)), pol((CX + 6, 15), (CX + 6, 7), (CX + 1, 12))], '5c3460', 4, 3.4, 1); c.px('ff4040', (CX - 3, 17), (CX - 2, 17), (CX + 3, 17), (CX + 2, 17)); c.px('ffd040', (CX - 2, 16), (CX + 2, 16)); c.px('ffffff', (CX - 2, 22), (CX - 2, 23), (CX + 2, 22), (CX + 2, 23))
        for x, y, r in ((CX, 43, 5), (24, 40, 2.6), (53, 38, 2.6)): c.peca([cir(x, y, r), pol((x - r + .5, y - 1), (x, y - 2.4 * r), (x + r - .5, y - 1))], 'e01c38', 4, 3.4); c.px('ffc8d0', (x - r / 2, y - 1), (x - r / 2, y))
    elif k == 'espinho':
        for a in range(14):
            t = a * tau / 14; c.peca(pol(*gira(((-3, -14), (0, -24 - a % 2 * 3), (3, -14)), t)), 'b8d060' if a % 2 else '8cb048', 2, 3.8)
        c.peca(cir(CX, CY, 17), '3c6c2c', 4, 3.4, .8); c.peca(cir(CX, CY, 11), '281c30', 2, 2, .8)
        for a in range(20):
            t = a * tau / 20; q = 14 + 1.6 * sin(a * 2.2); c.px('9cd060', (CX + q * cos(t), CY + q * sin(t)), (CX + q * cos(t) + 1, CY + q * sin(t)))
        for a in range(7): c.peca(cir(CX + 5 * cos(a * tau / 7), CY + 5 * sin(a * tau / 7), 4), 'd02c50', 3, 3.6)
        for a in range(5): c.peca(cir(CX + 2.4 * cos(a * tau / 5 + .4), CY + 2.4 * sin(a * tau / 5 + .4), 2.4), 'f05070', 2, 3.8)
        c.px('ffd8a0', (CX, CY), (CX + 1, CY)); c.faiscas(12, 'c8e880', 'f07890')
    elif k == 'critico':
        for f, cr in ((1, 'e06a1c'), (.76, 'f8b428'), (.5, 'fff0a0')): c.peca(pol(*[(CX + f * (30 if i % 4 == 0 else 22 if i % 2 == 0 else 11) * cos(i * tau / 24), CY + f * (24 if i % 2 == 0 else 10) * sin(i * tau / 24)) for i in range(24)]), cr, 3, 4, borda=f == 1)
        c.espada(.8, 38, 25, 1.05, guarda='6c4ca0', joia='30c8e8'); c.brilho(54, 9, 4); c.faiscas(20, 'ffffff', 'fff0a0')
    elif k == 'cura':
        for s in (-1, 1):
            for i in range(3): c.peca(pol((CX + s * 9, 46), (CX + s * (22 + i * 3), 44 - i * 12), (CX + s * (30 - i * 2), 30 - i * 9), (CX + s * (15 + i), 34 - i * 5)), '4c9c3c', 2, 3.6 - .2 * i); c.a[c.mask(lin(1, (CX + s * 11, 44), (CX + s * (27 - i), 33 - i * 9)))] = rgb('a8dc70')
        c.peca([cir(CX, 32, 16), ret(CX - 5, 10, CX + 5, 20)], 'c8e4f0', 3, 4); m = c.peca(cir(CX, 32, 13), 'e83c50', 6, 3.4)
        c.peca(cir(CX, 25, 11, 3), 'ff8c8c', 2, 4, borda=False, dentro=m); c.peca(ret(CX - 7, 8, CX + 7, 11), OURO, 2); c.peca(ret(CX - 4, 2, CX + 4, 7), PAU, 2, 3.8, .8)
        c.peca([ret(CX - 2, 28, CX + 2, 40), ret(CX - 6, 32, CX + 6, 36)], 'ffffff', 1, 4.6); c.px('ffffff', *[(CX - 11 + i // 3, 30 - i) for i in range(7)]); [c.peca(cir(CX + x, y, 1), 'ffc0c0', 1, 5, borda=False) for x, y in ((8, 38), (-7, 41), (9, 30))]
        c.faiscas(12, 'ffe08c', 'ffffff')
    elif k == 'carrasco':
        c.peca(ret(CX - 2, 2, CX + 2, 51), PAU, 2, 3.6, .8); [c.px('d8a860', (CX - 2, y), (CX - 1, y + 1), (CX, y + 2), (CX + 1, y + 3)) for y in range(34, 48, 5)]
        for s in (-1, 1):
            c.peca(pol((CX + s * 3, 11), (CX + s * 12, 8), (CX + s * 23, 1), (CX + s * 30, 13), (CX + s * 31, 23), (CX + s * 27, 35), (CX + s * 22, 40), (CX + s * 13, 28), (CX + s * 3, 26)), '8c7cb8', 5, 3.2, .7)
            c.peca(pol((CX + s * 23, 1), (CX + s * 30, 13), (CX + s * 31, 23), (CX + s * 27, 35), (CX + s * 22, 40), (CX + s * 25, 30), (CX + s * 27, 21), (CX + s * 26, 12)), 'dce4f4', 2, 4.4, borda=False)
            c.a[c.mask(lin(1, (CX + s * 10, 13), (CX + s * 19, 11), (CX + s * 21, 21), (CX + s * 18, 28), (CX + s * 10, 23)))] = rgb('e0b8ff'); c.px('3c2458', (CX + s * 27, 27), (CX + s * 28, 28), (CX + s * 26, 28))
        c.peca(ret(CX - 5, 9, CX + 5, 28), OURO, 2); c.caveira(CX, 16, .85); c.peca(pol((CX - 2, 2), (CX, -3), (CX + 2, 2)), ACO, 1); c.faiscas(14, 'e0b8ff', 'a878e8')
    elif k == 'fenix':
        for i, a in enumerate((-.5, .5, -.25, .25, 0)): c.peca(pol(*gira(((-2, 2), (2, 2), (4, 17), (0, 25 + (i == 4) * 2), (-4, 17)), a, CX, 25)), 'd8401c' if i < 2 else 'f08020', 3, 3.6); p = gira(((0, 18),), a, CX, 25)[0]; c.peca(cir(*p, 2), 'ffe070', 1, 4)
        for s in (-1, 1):
            for i in range(7):
                a = -.15 - i * .23; q = 33 - abs(i - 3.2) * 2.4; c.peca(pol(*[(CX + s * (4 + x), 22 + y) for x, y in ((0, 0), (q * .55 * cos(a) + 2, q * .55 * sin(a) + 5), (q * cos(a), q * sin(a) * .9), (q * .6 * cos(a), q * .6 * sin(a) - 3))]), ('b82c1c', 'd8481c', 'ec6c1c', 'f4901c', 'f8b030', 'fcc84c', 'ffe07c')[i], 2, 3.7)
        c.peca([cir(CX, 25, 6, 9), cir(CX, 13, 4.4)], 'f49a24', 4, 3.7, 1.); [c.px('fff0a0', (CX + x, y)) for y in range(21, 32, 3) for x in (-2 + y % 2, 1 + y % 2)]
        c.peca(pol((CX - 1, 8), (CX - 5, 1), (CX + 1, 5), (CX + 2, 0), (CX + 4, 6), (CX + 7, 3), (CX + 3, 10)), 'ffd850', 1, 4); c.peca(pol((CX + 3, 12), (CX + 9, 14), (CX + 3, 16)), '6a4028', 1, 4); c.px('201028', (CX + 1, 12), (CX + 2, 12)); c.px('ffffff', (CX + 1, 11)); c.faiscas(24, 'ffe070', 'ff8c30')
    elif k == 'ganancia':
        c.peca(pol((13, 20), (17, 6), (24, 2), (54, 2), (60, 6), (63, 20)), PAU, 5, 3.2, .9); c.peca(pol((18, 19), (21, 9), (55, 9), (58, 19)), '2c1820', 2, 1.6)
        for x, x2 in ((22, 18), (52, 56)): c.peca(pol((x, 2), (x + 3, 2), (x2 + 3, 20), (x2, 20)), OURO, 2)
        for i in range(34): x, y = c.rng.uniform(17, 59), c.rng.uniform(17, 26); y -= 6 * cos((x - CX) / 15) - 2; c.peca(cir(x, y, 3, 2), 'f0b830', 2, 3.9); c.px('fff4b0', (x - 1, y - 1))
        for x, y, q in ((28, 13, 'e02c50'), (47, 14, '30a0f0'), (38, 9, '30d878')): c.peca(pol((x - 5, y), (x - 3, y - 4), (x + 3, y - 4), (x + 5, y), (x, y + 6)), q, 2, 3.8); c.a[c.mask([lin(1, (x - 4, y), (x + 4, y)), lin(1, (x - 1, y), (x, y + 5))])] = rampa(q)[5]; c.px('ffffff', (x - 2, y - 3), (x - 1, y - 3))
        c.peca(ret(12, 26, 64, 48), PAU, 4, 3.4, .9); [c.a.__setitem__((y, slice(13, 64)), rampa(PAU)[1]) for y in (33, 41)]
        for x in (12, 60): c.peca(ret(x, 25, x + 4, 49), OURO, 2); c.px('5a3818', (x + 2, 29), (x + 2, 37), (x + 2, 45))
        c.peca(ret(12, 25, 64, 28), OURO, 2); c.peca(pol((33, 25), (43, 25), (43, 35), (38, 39), (33, 35)), OURO, 3, 4); c.peca([cir(38, 30, 1.4), ret(38, 30, 38, 34)], '2a1418', 1, 1, borda=False); c.brilho(24, 9, 3); c.brilho(54, 12, 2)
    elif k == 'explosao':
        for i, (x, h) in enumerate(((12, 22), (22, 32), (54, 34), (64, 22), (32, 22), (46, 24))): c.chama(x, 52, 8, h, i * 2.1)
        c.peca(cir(35, 32, 17), '4c4c64', 9, 3., .6); c.peca(pol(*gira(((-6, -3), (6, -3), (6, 3), (-6, 3)), .7, 47, 18)), '7c7c94', 2)
        c.caveira(33, 31, .95); c.peca(pol((22, 24), (26, 19), (31, 17), (26, 23), (23, 28)), 'c8d0e8', 1, 5, borda=False)
        c.peca(lin(2, (49, 16), (53, 10), (58, 9), (62, 11)), 'c8a468', 1, 4)
        for f, q in ((1, 'e8501c'), (.7, 'ffb428'), (.4, 'fffad0')): c.peca(pol(*[(63 + f * (9 if i % 2 == 0 else 4) * cos(i * tau / 16), 11 + f * (9 if i % 2 == 0 else 4) * sin(i * tau / 16)) for i in range(16)]), q, 2, 4, borda=f == 1)
        c.faiscas(24, 'ffe070', 'ff8c30', 'fffad0')
    elif k == 'maos':
        for i in range(5):
            for s in (-1, 1): c.a[c.mask(lin(1, (CX + s * (36 - i * 2), 4 + i * 4), (CX + s * (18 - i), 1 + i * 2)))] = rgb('b8c8e8')
        for a, q in ((-.62, 'd0342c'), (.62, '2c8cd8')):
            for g, l in ((.34, 1), (.18, 2)): c.peca(pol(*gira(((0, -27), (3, -20), (2, 0), (-2, 0), (-3, -20)), a + (g if a > 0 else -g), CX - (12 if a > 0 else -12), 32, .95)), '5c6884', 2, l + 1, borda=False)
            c.espada(a, CX - (12 if a > 0 else -12) + (24 if a > 0 else -24) * .5, 26, .98, 'c4d4e8', '8c94ac', q)
        c.brilho(CX, 17, 4); c.faiscas(16, 'ffffff', 'ffe08c', area=(26, 50, 6, 28))
    else:
        for a in range(6):
            u = lambda r, e=0.: (CX + r * cos(a * tau / 6 + pi / 6 + e), CY + r * sin(a * tau / 6 + pi / 6 + e))
            c.peca([lin(3, u(4), u(25)), lin(2, u(14), u(21, .36)), lin(2, u(14), u(21, -.36)), lin(2, u(8), u(13, .5)), lin(2, u(8), u(13, -.5))], '9cdcf8', 2, 4.2)
        for x, y, a, s in ((14, 52, -.3, .9), (26, 54, -.1, .7), (62, 52, .3, .9), (50, 54, .1, .7)): p = gira(((-5, 0), (-6, -16), (0, -27), (6, -16), (5, 0)), a, x, y, s); m = c.peca(pol(*p), '3c98dc', 4, 3.4); c.peca(pol(p[0], p[1], p[2], gira(((-1, -14), ), a, x, y, s)[0], gira(((-1, 0), ), a, x, y, s)[0]), 'b8ecff', 2, 4.2, borda=False); c.px('ffffff', p[2])
        c.peca(pol(*[(CX + 7 * cos(i * tau / 6), CY + 7 * sin(i * tau / 6)) for i in range(6)]), '50b4f0', 4, 3.8); c.peca(cir(CX, CY, 2), 'ffffff', 1, 5, borda=False); c.faiscas(24, 'ffffff', 'c0f0ff')
FN = {n: ImageFont.truetype(f'C:/Windows/Fonts/{n}.ttf', 11) for n in ('tahoma', 'tahomabd')}
def quebra(d, t, f, larg):
    out, l = [], ''
    for w in t.split():
        if d.textlength((l + ' ' + w).strip(), font=f) > larg: out.append(l); l = w
        else: l = (l + ' ' + w).strip()
    return out + [l]
def carta(i, k, nome, faz, teto):
    c = Cena(COR[k], i + 7); desenho(k, c); im = Image.new('RGBA', (108, 108), (0, 0, 0, 0)); d = ImageDraw.Draw(im); d.fontmode = '1'
    o, r = [tuple(int(v) for v in q) for q in rampa('c88c30')], [tuple(int(v) for v in q) for q in rampa(COR[k])]; X0, X1 = 11, 96
    q = lambda a, cor: d.polygon([(X0 + a + 3, a), (X1 - a - 3, a), (X1 - a, a + 3), (X1 - a, 104 - a), (X1 - a - 3, 107 - a), (X0 + a + 3, 107 - a), (X0 + a, 104 - a), (X0 + a, a + 3)], fill=cor)
    q(0, (22, 12, 24)); q(1, o[2]); q(2, o[4]); q(3, o[1])
    d.line([(X0 + 5, 1), (X1 - 5, 1)], fill=o[6]); d.line([(X0 + 1, 5), (X0 + 1, 100)], fill=o[5]); d.line([(X0 + 5, 106), (X1 - 5, 106)], fill=o[1]); d.line([(X1 - 1, 5), (X1 - 1, 100)], fill=o[1])
    for y in range(9, 100, 6): d.point([(X0 + 2, y), (X1 - 2, y)], fill=o[2]); d.point([(X0 + 2, y + 1), (X1 - 2, y + 1)], fill=o[6])
    im.paste(Image.fromarray(c.a.clip(0, 255).astype('uint8')), (X0 + 5, 5)); d.rectangle((X0 + 4, 4, X1 - 4, 57), outline=(22, 12, 24))
    # pergaminho com a borda gasta
    rng = random.Random(i); d.rectangle((X0 + 4, 70, X1 - 4, 103), fill=(226, 200, 150), outline=(22, 12, 24))
    for _ in range(110): d.point((rng.randint(X0 + 5, X1 - 5), rng.randint(71, 102)), fill=rng.choice([(214, 186, 134), (236, 214, 168)]))
    for x in range(X0 + 5, X1 - 4): d.point([(x, 102)] + [(x, 101)] * rng.randint(0, 1), fill=(188, 152, 100)); d.point((x, 71), fill=(204, 172, 118))
    # faixa do nome, com as pontas dobradas
    for a, b in ((X0 - 5, X0 + 4), (X1 - 4, X1 + 5)): d.rectangle((a, 61, b, 73), fill=r[1], outline=(22, 12, 24))
    d.rectangle((X0 - 1, 56, X1 + 1, 70), fill=r[3], outline=(22, 12, 24)); d.line([(X0, 57), (X1, 57)], fill=r[5]); d.line([(X0, 58), (X1, 58)], fill=r[4]); d.line([(X0, 69), (X1, 69)], fill=r[1]); d.line([(X0, 68), (X1, 68)], fill=r[2])
    f = FN['tahomabd']; x = 54 - d.textlength(nome, font=f) // 2
    for a, b in ((-1, 0), (1, 0), (0, -1), (0, 1), (1, 1)): d.text((x + a, 56 + b), nome, font=f, fill=(30, 14, 26))
    d.text((x, 56), nome, font=f, fill=(255, 240, 200))
    f = FN['tahoma']; ls = quebra(d, faz, f, 74)
    for j, l in enumerate(ls): d.text((54 - d.textlength(l, font=f) // 2, 81 + round(10 * (j - (len(ls) - 1) / 2))), l, font=f, fill=(58, 30, 26))
    # cravos dos cantos e, em cima, quantas vezes a carta pode ser escolhida
    for a, b in ((X0 + 3, 3), (X1 - 3, 3), (X0 + 3, 104), (X1 - 3, 104)): d.polygon([(a - 3, b), (a, b - 3), (a + 3, b), (a, b + 3)], fill=r[4], outline=(22, 12, 24)); d.point((a - 1, b - 1), fill=r[6])
    n = int(teto)
    for j in range(n): a = 54 + round(7 * (j - (n - 1) / 2)); d.polygon([(a - 3, 3), (a, 0), (a + 3, 3), (a, 6)], fill=o[5], outline=(22, 12, 24)); d.point((a, 2), fill=(255, 255, 255))
    return im
def verso():
    """As costas, iguais em todas: o olho do dragão num losango de ouro."""
    c = Cena('4c3a78', 99); im = Image.new('RGBA', (108, 108), (0, 0, 0, 0)); d = ImageDraw.Draw(im); o = [tuple(int(v) for v in q) for q in rampa('c88c30')]; r = [tuple(int(v) for v in q) for q in rampa('4c3a78')]
    for a, cor in ((0, (22, 12, 24)), (1, o[2]), (2, o[4]), (3, o[1]), (5, (22, 12, 24)), (6, r[1])): d.polygon([(14 + a, a), (93 - a, a), (96 - a, 3 + a), (96 - a, 104 - a), (93 - a, 107 - a), (14 + a, 107 - a), (11 + a, 104 - a), (11 + a, 3 + a)], fill=cor)
    d.line([(16, 1), (91, 1)], fill=o[6]); d.line([(12, 5), (12, 100)], fill=o[5])
    for y in range(9, 99):
        for x in range(20, 88):
            m = (x + y) % 10 == 0 or (x - y) % 10 == 0; v = np.hypot(x - 53.5, (y - 53.5) * .8) / 9 + B4[y % 4, x % 4]; d.point((x, y), fill=r[int(np.clip(4.4 - v * .6 + m, 0, 5))])
    for y in range(12, 97, 10):
        for x in range(23, 87, 10): d.point((x, y), fill=o[4])
    for k, cor in ((34, (22, 12, 24)), (33, o[2]), (32, o[5]), (30, o[3]), (28, (22, 12, 24)), (27, r[0])): d.polygon([(53.5, 53.5 - k * 1.25), (53.5 + k * .9, 53.5), (53.5, 53.5 + k * 1.25), (53.5 - k * .9, 53.5)], fill=cor)
    s = Cena('4c3a78', 98)
    for a in range(12): s.peca(pol(*gira(((-1.6, -13), (0, -20 - a % 2 * 4), (1.6, -13)), a * tau / 12)), OURO, 1, 4)
    s.peca(pol(*[(CX + 19 * cos(t * tau / 24), CY + 12 * sin(t * tau / 24) * abs(sin(t * tau / 24)) ** .3) for t in range(24)]), 'e8d8b0', 3, 3.8); s.peca(cir(CX, CY, 9.5), 'e88c1c', 4, 3.6, .8); s.peca(cir(CX, CY, 6.5), 'ffc83c', 3, 3.8, .8); s.peca(pol((CX, CY - 9), (CX + 2.4, CY), (CX, CY + 9), (CX - 2.4, CY)), '1c0c1c', 1, 0, borda=False); s.px('ffffff', (CX - 4, CY - 4), (CX - 3, CY - 4), (CX - 4, CY - 3))
    olho = Image.fromarray(s.a.clip(0, 255).astype('uint8')).convert('RGBA'); masc = Image.new('L', (W, H)); ImageDraw.Draw(masc).polygon([(CX, CY - 27), (CX + 21, CY), (CX, CY + 27), (CX - 21, CY)], fill=255); im.paste(olho, (53 - CX, 54 - CY), masc)
    for a, b in ((14, 3), (93, 3), (14, 104), (93, 104)): d.polygon([(a - 3, b), (a, b - 3), (a + 3, b), (a, b + 3)], fill=r[5], outline=(22, 12, 24))
    return im
def reflexo(im, k):
    """Uma faixa de luz atravessa a carta quando ela para."""
    a = np.array(im).astype(float); y, x = np.mgrid[0:108, 0:108]; f = np.abs(x + y * .5 - (30 + k * 32)); a[..., :3] += (255 - a[..., :3]) * np.where(f < 7, .7, np.where(f < 11, .35, 0))[..., None] * (a[..., 3:] > 0); return Image.fromarray(a.astype('uint8'))
def giro():
    """Um quadro por tique, de 1 a 27: surge de costas, dá uma volta e meia e para de frente. (arte, largura, tamanho)"""
    q = [('v', 1, s) for s in (.15, .45, .8, 1.1, 1, 1, 1)]
    for i in range(1, 17): a = pi * 3 * (1 - (1 - i / 16) ** 2.2); q.append(('f' if cos(a) < 0 else 'v', max(.08, round(abs(cos(a)), 2)), round(1 + .1 * sin(pi * i / 16), 2)))
    return q + [(k, 1, 1.08 - .025 * k) for k in range(4)]
def grava(n, im, esc):
    im.save(R / f'textures/item/loja/{n}.png', optimize=True); t = f'eldravar:item/loja/{n}'
    modelo(n, n, esc, esc)
    (R / f'items/loja/{n}.json').write_text(json.dumps({'oversized_in_gui': True, 'model': {'type': 'minecraft:model', 'model': t}}))
def modelo(n, arte, x, y):
    t = f'eldravar:item/loja/{arte}'
    (R / f'models/item/loja/{n}.json').write_text(json.dumps({'gui_light': 'front', 'textures': {'0': t, 'particle': t}, 'elements': [{'from': [0, 0, 8], 'to': [16, 16, 8], 'faces': {'south': {'uv': [0, 0, 16, 16], 'texture': '#0'}}}], 'display': {'gui': {'scale': [min(x, 4), min(y, 4), 1]}}}))
def anima(k, im):
    """O servidor só manda o número do quadro; qual modelo aparece é escolhido aqui."""
    casos = []
    for i, (face, x, s) in enumerate(giro(), 1):
        if face == 'v': n = f'carta_verso_{i}'; arte = 'carta_verso'
        elif face == 'f': n = f'carta_{k}_{i}'; arte = f'carta_{k}'
        else: n = arte = f'carta_{k}_luz{face}'; reflexo(im, face).save(R / f'textures/item/loja/{n}.png', optimize=True)
        modelo(n, arte, 3.375 * x * s, 3.375 * s); casos.append({'threshold': i, 'model': {'type': 'minecraft:model', 'model': f'eldravar:item/loja/{n}'}})
    final = {'type': 'minecraft:model', 'model': f'eldravar:item/loja/carta_{k}'}
    (R / f'items/loja/carta_{k}.json').write_text(json.dumps({'oversized_in_gui': True, 'model': {'type': 'minecraft:range_dispatch', 'property': 'minecraft:custom_model_data', 'index': 0, 'entries': casos, 'fallback': final}}))
def filme(fotos, costas, arq):
    """A prévia da animação, com três cartas e o mesmo atraso do servidor."""
    tres, q, quadros = [fotos[k] for k in ('forca', 'fenix', 'geada')], giro(), []
    for t in range(0, 62):
        f = Image.new('RGB', (360, 132), (30, 27, 36))
        for i, im in enumerate(tres):
            n = t - 6 * i - 1
            if n < 0: continue
            face, x, s = q[n] if n < len(q) else ('f', 1, 1); a = costas if face == 'v' else im if face == 'f' else reflexo(im, face); a = a.resize((max(1, round(108 * x * s)), max(1, round(108 * s))), Image.NEAREST); f.paste(a, (62 + 118 * i - a.width // 2, 66 - a.height // 2), a)
        quadros.append(f.resize((1080, 396), Image.NEAREST).quantize(128))
    quadros[0].save(arq, save_all=True, append_images=quadros[1:], duration=[50] * 61 + [1800], loop=0)
if __name__ == '__main__':
    assert len(CARTAS) == 14 and {c[0] for c in CARTAS} == set(COR); fotos = {c[0]: carta(i, *c) for i, c in enumerate(CARTAS)}
    for k, im in fotos.items(): grava('carta_' + k, im, 3.375); anima(k, im)
    costas = verso(); grava('carta_verso', costas, 3.375)
    grava('sem_carta', Image.new('RGBA', (16, 16), (0, 0, 0, 0)), 1)
    if len(sys.argv) > 1:
        t = Image.new('RGB', (7 * 108, 2 * 114 + 6), (30, 27, 36))
        for i, im in enumerate(fotos.values()): t.paste(im, (i % 7 * 108, 6 + i // 7 * 114), im)
        t.resize((t.width * 3, t.height * 3), Image.NEAREST).save(sys.argv[1]); filme(fotos, costas, sys.argv[1].replace('.png', '.gif')); costas.resize((432, 432), Image.NEAREST).save(sys.argv[1].replace('.png', '-verso.png'))
    for l, nome in (('pt_br', 'Eldravar: esquivar rolando'), ('en_us', 'Eldravar: dodge roll')): p = R / f'lang/{l}.json'; p.parent.mkdir(exist_ok=True); p.write_text(json.dumps({'key.eldravar.esquiva': nome}, ensure_ascii=False), encoding='utf-8')
    print(len(fotos), 'cartas')
