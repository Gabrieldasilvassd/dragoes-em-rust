"""Desenha os efeitos de vestir: modelos 3D, texturas (algumas animadas) e as definições de item. Tudo original.
Cada modelo é centrado em (8,8,8); o tamanho, a altura e o giro ficam em src/formas.rs."""
import json, random, shutil, sys
from math import sin, cos, pi, tan, hypot, atan2
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
R = Path(__file__).parent.parent / 'resources/assets/eldravar'
def limpa():
    for d in ('items/fx', 'models/item/fx', 'textures/item/fx'): shutil.rmtree(R / d, ignore_errors=True); (R / d).mkdir(parents=True)
def textura(nome, quadros, tempo=2, mistura=False):
    q = quadros if isinstance(quadros, list) else [quadros]; w, h = q[0].size; im = Image.new('RGBA', (w, h * len(q)))
    for i, x in enumerate(q): im.paste(x, (0, i * h))
    im.save(R / f'textures/item/fx/{nome}.png')
    if len(q) > 1: (R / f'textures/item/fx/{nome}.png.mcmeta').write_text(json.dumps({'animation': {'frametime': tempo, 'interpolate': mistura, 'width': w, 'height': h}}))
def modelo(nome, pecas, texturas):
    for p in pecas: assert all(-16 <= v <= 32 for v in p['from'] + p['to']), (nome, p)
    r3 = lambda v: [round(x, 3) for x in v]
    for p in pecas: p['from'], p['to'], p['shade'] = r3(p['from']), r3(p['to']), False
    (R / f'models/item/fx/{nome}.json').write_text(json.dumps({'texture_size': [16, 16], 'textures': {'particle': f'eldravar:item/fx/{texturas[0]}'} | {str(i): f'eldravar:item/fx/{t}' for i, t in enumerate(texturas)}, 'elements': pecas}, separators=(',', ':')))
    (R / f'items/fx/{nome}.json').write_text(json.dumps({'model': {'type': 'minecraft:model', 'model': f'eldravar:item/fx/{nome}'}}))

# --- peças
LADOS = [(b, a) for b in (0, 90, 180, 270) for a in (-22.5, 0, 22.5, 45)]
def volta(i):  # posição i de 16 na roda: lado e giro que o jogo aceita
    g = i % 16 * 22.5; b = round((g - 11) / 90) % 4 * 90; a = (g - b + 180) % 360 - 180; return b, a
def gira(p, a):
    if a: p['rotation'] = {'origin': [8, 8, 8], 'axis': 'y', 'angle': a}
    return p
def caixa(c, t, tex=0, uv=(0, 0, 16, 16)):
    return {'from': [8 + c[k] - t[k] / 2 for k in range(3)], 'to': [8 + c[k] + t[k] / 2 for k in range(3)], 'faces': {f: {'uv': list(uv), 'texture': f'#{tex}'} for f in ('north', 'south', 'east', 'west', 'up', 'down')}}
def na_roda(i, r, y, t, tex=0, fora=0, lado=0, uv=(0, 0, 16, 16)):
    """Caixa na posição i de 16; t = (ao longo da volta, altura, para fora). `lado` anda pela tangente."""
    b, a = volta(i); r += fora
    c, tt = {0: ((lado, y, r), t), 90: ((r, y, -lado), (t[2], t[1], t[0])), 180: ((-lado, y, -r), t), 270: ((-r, y, lado), (t[2], t[1], t[0]))}[b]
    return gira(caixa(c, tt, tex, uv), a)
def parede(r, y0, y1, tex=0, quais=range(16), larg=None):
    """Cilindro de 16 lados com a textura dando a volta inteira."""
    v = []; w = larg or 2 * r * tan(pi / 16) + .02
    for i in quais:
        b, a = volta(i); u0, u1 = (0, 16) if larg else (i % 16, i % 16 + 1); F, D = [u0, 0, u1, 16], [u1, 0, u0, 16]
        lo, hi = {0: ((-w / 2, r), (w / 2, r)), 180: ((-w / 2, -r), (w / 2, -r)), 90: ((r, -w / 2), (r, w / 2)), 270: ((-r, -w / 2), (-r, w / 2))}[b]
        f, d = {0: ('south', 'north'), 180: ('north', 'south'), 90: ('east', 'west'), 270: ('west', 'east')}[b]
        v.append(gira({'from': [8 + lo[0], 8 + y0, 8 + lo[1]], 'to': [8 + hi[0], 8 + y1, 8 + hi[1]], 'faces': {f: {'uv': F, 'texture': f'#{tex}'}, d: {'uv': D, 'texture': f'#{tex}'}}}, a))
    return v
def disco(r, y=0, tex=0):
    return {'from': [8 - r, 8 + y, 8 - r], 'to': [8 + r, 8 + y, 8 + r], 'faces': {f: {'uv': [0, 0, 16, 16], 'texture': f'#{tex}'} for f in ('up', 'down')}}

# --- tintas
def tela(w, h=None): return Image.new('RGBA', (w, h or w))
def brilho(im, raio, forca=1.0):
    """Luz em volta do traço: a cor se espalha e o miolo continua nítido."""
    m = Image.new('RGBA', (im.width * 3, im.height)); [m.paste(im, (im.width * k, 0)) for k in range(3)]
    a = np.asarray(m, float); f = a[..., 3:] / 255; pre = np.dstack([a[..., :3] * f, a[..., 3]])
    b = np.dstack([np.asarray(Image.fromarray(pre[..., k].astype('uint8')).filter(ImageFilter.GaussianBlur(raio)), float) for k in range(4)])[:, im.width:im.width * 2]
    al = np.clip(b[..., 3:] * forca, 0, 255); cor = np.where(b[..., 3:] > 0, b[..., :3] / np.maximum(b[..., 3:], 1) * 255, 0)
    o = Image.fromarray(np.dstack([np.clip(cor, 0, 255), al]).astype('uint8'), 'RGBA'); return Image.alpha_composite(o, im)
def campo(w, h, f): return Image.fromarray(np.clip(np.array([[f((x + .5) / w, (y + .5) / h) for x in range(w)] for y in range(h)], float), 0, 255).astype('uint8'), 'RGBA')
def mistura(a, b, t): return tuple(a[k] + (b[k] - a[k]) * max(0, min(1, t)) for k in range(3))
def rampa(cores, t):
    t = max(0, min(.9999, t)) * (len(cores) - 1); i = int(t); return mistura(cores[i], cores[i + 1], t - i)
def material(nome, claro, medio, escuro, semente=1, veio=None):
    """Bloco 16x16 com borda clara em cima, sombra embaixo e um pouco de grão."""
    s = random.Random(semente); im = tela(16)
    for y in range(16):
        for x in range(16):
            t = (x + y) / 30 + s.uniform(-.09, .09); c = rampa([claro, medio, escuro], t)
            if x in (0, 15) or y in (0, 15): c = mistura(c, claro if x == 0 or y == 0 else escuro, .6)
            if veio and (x * 3 + y * 5 + s.randrange(3)) % 13 == 0: c = veio
            im.putpixel((x, y), tuple(map(int, c)) + (255,))
    textura(nome, im)
FOGO = [(90, 10, 4), (214, 44, 8), (255, 128, 20), (255, 214, 84), (255, 250, 214)]

def arte():
    s = random.Random(7)
    # materiais
    material('ouro', (255, 244, 176), (240, 186, 56), (150, 92, 20)); material('ferro', (206, 212, 226), (120, 126, 144), (52, 56, 70), 2); material('rubi', (255, 196, 196), (232, 34, 60), (112, 6, 30), 3); material('safira', (206, 236, 255), (48, 120, 250), (16, 36, 130), 4)
    material('escama', (150, 255, 170), (34, 176, 92), (8, 74, 58), 5, (18, 110, 74)); material('ventre', (255, 246, 190), (226, 200, 110), (150, 120, 50), 6); material('osso', (255, 255, 246), (228, 220, 196), (150, 138, 112), 7); material('olho', (255, 255, 200), (255, 190, 20), (220, 90, 0), 8)
    material('nuvem', (188, 196, 214), (128, 136, 158), (72, 78, 98), 9); material('azul_neon', (240, 252, 255), (90, 200, 255), (30, 110, 240), 10); material('rosa_neon', (255, 240, 252), (255, 90, 190), (200, 20, 140), 11); material('verde_neon', (240, 255, 246), (70, 255, 190), (10, 190, 140), 12); material('branco', (255, 255, 255), (240, 248, 255), (200, 220, 255), 13)
    material('terra', (140, 220, 255), (40, 120, 220), (14, 50, 130), 14, (70, 180, 80)); material('marte', (255, 180, 130), (214, 84, 44), (110, 30, 20), 15, (150, 50, 30)); material('saturno', (255, 240, 200), (226, 186, 120), (150, 106, 60), 16, (196, 150, 90))
    # discos
    def linha(d, pts, cor, w): d.line(pts, fill=cor + (255,), width=w)
    def runa(fora):
        n = 128; k = 4; im = tela(n * k); d = ImageDraw.Draw(im); c = n * k / 2; roxo, ciano, claro = (178, 96, 255), (110, 226, 255), (240, 224, 255)
        P = lambda r, a: (c + cos(a) * r * k, c + sin(a) * r * k); circ = lambda r, cor, w: d.ellipse([c - r * k, c - r * k, c + r * k, c + r * k], outline=cor + (255,), width=round(w * k))
        if fora:
            circ(60, claro, 1.6); circ(56.5, roxo, 1); circ(44, roxo, 1.4)
            for i in range(20):  # letras inventadas, feitas de traços retos
                a = i * pi / 10; u, v = (cos(a), sin(a)), (-sin(a), cos(a)); G = lambda x, y: (c + (u[0] * (50 + y) + v[0] * x) * k, c + (u[1] * (50 + y) + v[1] * x) * k); r = random.Random(i * 5 + 3)
                linha(d, [G(0, -4), G(0, 4)], claro, 5)
                for _ in range(3): y0 = r.choice((-4, -1.5, 1.5, 4)); linha(d, [G(0, y0), G(r.choice((-3, 3)), max(-4, min(4, y0 + r.choice((-2.5, 2.5)))))], claro, 5)
            for i in range(60): a = i * pi / 30; linha(d, [P(42, a), P(44 if i % 5 else 38, a)], ciano, 4)
        else:
            circ(40, ciano, 1.4); circ(15, claro, 1.4)
            for g in (0, pi / 3): linha(d, [P(40, g + i * 2 * pi / 3) for i in range(4)], ciano, 7)
            linha(d, [P(27, i * pi / 4 * 3 + .2) for i in range(9)], roxo, 4)
            for i in range(6): x, y = P(40, i * pi / 3); d.ellipse([x - 5 * k, y - 5 * k, x + 5 * k, y + 5 * k], fill=(30, 14, 60, 255), outline=claro + (255,), width=5)
            for i in range(8): a = i * pi / 4; d.polygon([P(4, a - .6), P(13, a), P(4, a + .6)], fill=claro + (255,))
        return brilho(im.resize((n, n), Image.LANCZOS), 2.6, 1.5)
    textura('runa_fora', runa(True)); textura('runa_dentro', runa(False))
    def galaxia():
        n = 128; a = np.zeros((n, n, 4)); r = random.Random(3)
        for i in range(5200):
            d = r.random() ** .8; g = d * 5.4 + r.randrange(2) * pi + r.gauss(0, .13 + .16 * d); R_ = d * 60 + 2; x, y = int(64 + cos(g) * R_), int(64 + sin(g) * R_)
            if 0 <= x < n and 0 <= y < n: cor = rampa([(255, 240, 204), (255, 170, 214), (150, 120, 255), (70, 90, 240)], d * 1.05 + r.uniform(-.08, .08)); a[y, x, :3] = cor; a[y, x, 3] = min(255, a[y, x, 3] + 110 + 90 * (1 - d))
        im = brilho(Image.fromarray(a.astype('uint8'), 'RGBA'), 2.2, 1.7); d = ImageDraw.Draw(im); m = campo(n, n, lambda x, y: (255, 246, 220, max(0, 1 - hypot(x - .5, y - .5) * 6.5) ** 1.3 * 255)); im = Image.alpha_composite(im, m)
        for i in range(46): x, y = 64 + r.uniform(-58, 58), 64 + r.uniform(-58, 58); im.putpixel((int(x), int(y)), (255, 255, 255, 255)) if hypot(x - 64, y - 64) < 60 else None
        return im
    textura('galaxia', galaxia())
    def espiral(x, y):
        d, g = hypot(x - .5, y - .5) * 2, atan2(y - .5, x - .5); f = (sin(g * 3 - d * 9) * .5 + .5) ** 1.6; b = max(0, 1 - abs(d - .66) / .33) ** .7
        return (*rampa([(50, 8, 120), (150, 40, 240), (232, 150, 255), (255, 240, 255)], f * .95), 255 * f * b)
    textura('vortice', campo(64, 64, espiral))
    def onda(q):
        def f(x, y):
            d = hypot(x - .5, y - .5) * 2; al = 0; cor = FOGO[2]
            for k in range(2):
                p = (q / 16 + k / 2) % 1; t = 1 - abs(d - p) / .13
                if t > 0 and d < 1: al = max(al, t ** 1.2 * (1 - p) ** .6 * 255); cor = rampa(FOGO[1:], t)
            return (*cor, al)
        return campo(64, 64, f)
    textura('onda', [onda(q) for q in range(16)], 2)
    textura('luz', campo(32, 32, lambda x, y: (255, 226, 130, max(0, 1 - hypot(x - .5, y - .5) * 2) ** 1.4 * 150)))
    for n, cor in (('orbita_azul', (90, 210, 255)), ('orbita_rosa', (255, 100, 200)), ('orbita_verde', (120, 255, 170)), ('orbita_cinza', (150, 160, 190))):
        def cauda(x, y, cor=cor, fraca=n.endswith('cinza')):
            d, g = hypot(x - .5, y - .5) * 2, (atan2(x - .5, y - .5) / (2 * pi)) % 1  # cauda do elétron: some ao longo da volta
            t = max(0, 1 - abs(d - .93) / .055); return (*mistura(cor, (255, 255, 255), 0 if fraca else g ** 5), 255 * t * (.35 if fraca else .22 + .78 * g ** 2.2))
        textura(n, campo(128, 128, cauda))
    textura('anel_saturno', campo(32, 32, lambda x, y: (*rampa([(150, 120, 90), (250, 226, 170), (190, 150, 100)], (hypot(x - .5, y - .5) * 2 - .55) / .42), 235 if .55 < hypot(x - .5, y - .5) * 2 < .97 and not .74 < hypot(x - .5, y - .5) * 2 < .79 else 0)))
    # paredes que dão a volta
    def raios(cor, fraco, sem):
        v = []; r = random.Random(sem); vivos = []
        for q in range(16):
            vivos = [(p, t - 1) for p, t in vivos if t > 1]
            while len(vivos) < 4 + (q % 3 == 0):
                x = r.uniform(0, 128); y = r.uniform(0, 8); p = [(x, y)]
                while y < 47: y += r.uniform(3, 7); x += r.uniform(-7, 7); p.append((x, min(47, y)))
                i = r.randrange(1, len(p) - 1); g = [p[i]]; [g.append((g[-1][0] + r.uniform(2, 7) * (1 if sem % 2 else -1), g[-1][1] + r.uniform(1, 5))) for _ in range(3)]; vivos.append(((p, g), r.randrange(2, 5)))
            im = tela(128, 48); d = ImageDraw.Draw(im)
            for (p, g), t in vivos:
                for dx in (-128, 0, 128):
                    d.line([(x + dx, y) for x, y in p], fill=cor + (255,), width=3); d.line([(x + dx, y) for x, y in g], fill=cor + (230,), width=1)
                    if t > 1: d.line([(x + dx, y) for x, y in p], fill=(255, 255, 255, 255), width=1)
            v.append(brilho(im, 3, 1.5))
        return v
    textura('raios', raios((96, 170, 255), 0, 11), 2); textura('furia', raios((255, 36, 48), 0, 24), 2)
    def chamas(cores, sem, alto=1.0):
        r = random.Random(sem); L = [(r.randrange(1, 9), r.uniform(0, 2 * pi), r.choice((-2, -1, 1, 2)), r.uniform(.4, 1)) for _ in range(9)]
        def f(q):
            t = q / 16 * 2 * pi
            def g(x, y):
                h = sum(a * sin(2 * pi * n * x + p + v * t) for n, p, v, a in L) / 6; lg = abs(sin(2 * pi * 8 * x + .8 * sin(t + 6 * pi * x))) ** .7
                topo = alto * (.42 + .3 * h + .3 * lg); k = (topo - (1 - y)) / max(topo, .05); return (*rampa(cores, k), 0 if k <= 0 else min(1, k * 4) * 235)
            return campo(128, 32, g)
        return [f(q) for q in range(16)]
    textura('chamas', chamas(FOGO, 5), 2); textura('chamas_vermelhas', chamas([(60, 0, 8), (170, 8, 20), (255, 50, 40), (255, 160, 120)], 9, .8), 2)
    def labareda(q):
        def f(x, y):
            h = 1 - y; x0 = .5 + .1 * sin(h * 5 - q * pi / 4) * h; larg = .4 * (1 - h) ** .7 * min(1, .55 + h * 2.2); k = 1 - abs(x - x0) / max(larg, .01)
            return (*rampa(FOGO[1:], k * .9 + .25 * (1 - h) - .1), 0 if k <= 0 or h > .97 - .1 * (q % 3) else min(1, k * 3) * 255)
        return campo(16, 32, f)
    textura('labareda', [labareda(q) for q in range(8)], 2)
    def anel(x, y):
        d = hypot(x - .5, y - .5) * 2; a = max(0, 1 - abs(d - .93) / .05) ** .6 + .8 * max(0, 1 - abs(d - .7) / .03) + .3 * max(0, 1 - abs(d - .82) / .16)
        return (*rampa([(150, 6, 6), (255, 46, 20), (255, 150, 60)], a - .25), 255 * min(1, a))
    textura('anel_fogo', campo(128, 128, anel))
    textura('veu', [campo(64, 32, lambda x, y, q=q: (*mistura((110, 220, 255), (190, 110, 255), .5 + .5 * sin(2 * pi * x * 2 + q * pi / 4)), 175 * y ** 2.2 * (.62 + .38 * sin(2 * pi * x * 9 + sin(q * pi / 4 + x * 12.56) * 2)))) for q in range(8)], 3, True)
    ARCO = [(255, 60, 70), (255, 150, 40), (255, 236, 70), (80, 226, 100), (60, 170, 255), (150, 90, 255)]
    def fita(x, y):
        k = (y - (.12 + (1 - x) * .5)) / .26  # sobe ao longo da volta
        if not 0 <= k < 1: k2 = (y - (.12 + (1 - x) * .5) - .5) / .26; k = k2 if 0 <= k2 < 1 else -1
        return (0, 0, 0, 0) if k < 0 else (*mistura(ARCO[int(k * 6)], (255, 255, 255), .28 if (k * 6) % 1 < .25 else 0), 225)
    textura('arcoiris', campo(128, 64, fita))
    def hexagono(q):
        def f(x, y):
            a, b = abs(x - .5) * 2, abs(y - .5) * 2; d = max(b * .98, b * .5 + a * .92)
            if d > .96: return (0, 0, 0, 0)
            faixa = max(0, 1 - abs((x + y) / 2 - (q / 12 * 1.8 - .4)) / .1); borda = d > .82
            return (*mistura((40, 200, 255), (255, 255, 255), (.55 if borda else 0) + faixa * .7), 245 if borda else 66 + 120 * faixa + (34 if d > .7 else 0))
        return campo(32, 32, f)
    textura('hexagono', [hexagono(q) for q in range(12)], 2)
    gotas = [(s.randrange(32), s.randrange(64), s.randrange(4, 9)) for _ in range(13)]
    def chuva(q):
        im = tela(32, 64); d = ImageDraw.Draw(im)
        for x, y, c in gotas:
            for k in range(c): im.putpixel((x, (y + k + q * 4) % 64), (150, 200, 255, 60 + 170 * k // c))
        return im
    textura('chuva', [chuva(q) for q in range(16)], 1)
    def corisco():
        v = []; r = random.Random(2)
        for q in range(24):
            im = tela(32, 64)
            if q in (3, 4, 6, 15, 16):
                d = ImageDraw.Draw(im); p = [(16, 0)]
                while p[-1][1] < 60: p.append((max(5, min(27, p[-1][0] + r.uniform(-8, 8))), p[-1][1] + r.uniform(6, 12)))
                d.line(p, fill=(255, 226, 90, 255), width=4); d.line(p, fill=(255, 255, 240, 255), width=2); im = brilho(im, 2.5, 1.4)
            v.append(im)
        return v
    textura('corisco', corisco(), 2)

    # --- asas: 64x64, presas pelo canto esquerdo
    def suave(f):
        k = 4; im = tela(64 * k); f(ImageDraw.Draw(im), lambda p: [(x * k, y * k) for x, y in p], k); return im.resize((64, 64), Image.LANCZOS)
    def membrana(claro, medio, escuro, ossos, veia=None, luz=0):
        omb, cot, pul = (2, 34), (16, 13), (33, 5); dedos = [(62, 15), (59, 34), (47, 48), (31, 55), (13, 56)]
        def f(d, E, k):
            for i in range(4):
                a, b = dedos[i], dedos[i + 1]; m = ((a[0] + b[0]) / 2 * .8 + pul[0] * .2, (a[1] + b[1]) / 2 * .8 + pul[1] * .2)
                curva = [((1 - t) ** 2 * a[0] + 2 * t * (1 - t) * m[0] + t * t * b[0], (1 - t) ** 2 * a[1] + 2 * t * (1 - t) * m[1] + t * t * b[1]) for t in [j / 10 for j in range(11)]]
                for c in range(12):  # degradê do punho para a ponta
                    z = 1 - c / 12; d.polygon(E([pul] + [(pul[0] + (x - pul[0]) * z, pul[1] + (y - pul[1]) * z) for x, y in curva]), fill=tuple(map(int, rampa([claro, medio, escuro], 1 - z * .95 if i % 2 else 1.06 - z))) + (238,))
            d.polygon(E([omb, cot, pul, dedos[4], (4, 48)]), fill=tuple(map(int, mistura(medio, escuro, .55))) + (238,))
            if veia:
                r = random.Random(4)
                for i in range(9):
                    t, g = r.uniform(.25, .5), r.choice(dedos[:4]); p = [(pul[0] + (g[0] - pul[0]) * t, pul[1] + (g[1] - pul[1]) * t + 5)]
                    for _ in range(5): p.append((p[-1][0] + r.uniform(-1, 5) * (g[0] - pul[0]) / 30, p[-1][1] + r.uniform(1, 6)))
                    d.line(E(p), fill=veia + (255,), width=k)
            for g in dedos: d.line(E([pul, g]), fill=ossos + (255,), width=6); d.line(E([(pul[0], pul[1] - .5), (g[0], g[1] - .5)]), fill=tuple(map(int, mistura(ossos, (255, 255, 255), .45))) + (255,), width=2)
            d.line(E([omb, cot, pul]), fill=ossos + (255,), width=15, joint='curve'); d.line(E([(omb[0], omb[1] - 1), (cot[0], cot[1] - 1), (pul[0], pul[1] - 1)]), fill=tuple(map(int, mistura(ossos, (255, 255, 255), .4))) + (255,), width=4)
            d.polygon(E([(31, 7), (35, 0), (37, 7)]), fill=(250, 246, 226, 255))
        im = suave(f)
        if veia: # a veia passa por cima só onde há asa
            pass
        return brilho(im, 2, luz) if luz else im
    def penas(claro, medio, escuro, ponta=False, luz=0):
        def f(d, E, k):
            arco = lambda t: (2 + 42 * t, 34 - 27 * sin(min(1, t * 1.15) * pi / 2) + 5 * t * t)
            for fila, (n, comp, larg, t0) in enumerate(((13, 38, 3.6, 0), (11, 25, 3.4, .02), (9, 14, 3.1, .02))):
                for i in range(n):
                    t = t0 + (1 - t0) * i / (n - 1); x, y = arco(t); g = pi / 2 * (1.12 - 1.06 * t ** 1.25); c = comp * (.62 + .38 * t) * (1 if fila else .82 + .18 * t); ux, uy = cos(g), sin(g); nx, ny = -uy, ux
                    corpo = [(x + ux * c * z + nx * larg * w, y + uy * c * z + ny * larg * w) for z, w in ((0, .5), (.35, .95), (.75, .9), (.93, .45), (1, 0), (.93, -.45), (.75, -.9), (.35, -.95), (0, -.5))]
                    if ponta: corpo = [(x + ux * c * z + nx * larg * w, y + uy * c * z + ny * larg * w) for z, w in ((0, .5), (.5, 1), (1, 0), (.5, -1), (0, -.5))]
                    base = mistura(rampa([escuro, medio, claro], fila / 2 * .8 + .1), (255, 255, 255), .06 * (i % 2)); d.polygon(E(corpo), fill=tuple(map(int, base)) + (255,), outline=tuple(map(int, mistura(base, escuro, .55))) + (255,), width=3)
                    d.line(E([(x, y), (x + ux * c * .85, y + uy * c * .85)]), fill=tuple(map(int, mistura(base, (255, 255, 255), .55))) + (255,), width=2)
            d.line(E([arco(i / 12) for i in range(13)]), fill=tuple(map(int, claro)) + (255,), width=14, joint='curve')
        im = suave(f); return brilho(im, 2.2, luz) if luz else im
    textura('asas_dragao', membrana((120, 232, 130), (30, 128, 66), (8, 48, 36), (22, 60, 44))); textura('asas_fogo', membrana((255, 222, 96), (244, 96, 20), (120, 14, 8), (60, 16, 14), (255, 246, 180), 1.1)); textura('asas_raio', membrana((196, 170, 255), (92, 58, 214), (28, 16, 92), (40, 26, 92), (236, 230, 255), 1.1))
    textura('asas_anjo', penas((255, 255, 255), (240, 244, 255), (182, 196, 226), luz=.7)); textura('asas_reais', penas((255, 246, 186), (246, 194, 66), (166, 98, 18), luz=.6)); textura('asas_gelo', penas((240, 253, 255), (130, 212, 255), (44, 116, 216), True, .8))

def modelos():
    for n in ('dragao', 'fogo', 'raio', 'anjo', 'reais', 'gelo'):  # duas folhas quase juntas dão espessura à asa
        for lado, sx in (('e', 1), ('d', -1)):
            v = []
            for z in (2.2, 2.7):
                a, b = sorted((8 + sx * 1, 8 + sx * 23)); F, T = ([0, 0, 16, 16], [16, 0, 0, 16]) if sx > 0 else ([16, 0, 0, 16], [0, 0, 16, 16])
                v.append({'from': [a, -3, 8 + z], 'to': [b, 19, 8 + z], 'faces': {'south': {'uv': F, 'texture': '#0'}, 'north': {'uv': T, 'texture': '#0'}}})
            modelo(f'asas_{n}_{lado}', v, [f'asas_{n}'])
    modelo('halo', [na_roda(i, 7, 0, (2.9, 1.1, 1.3)) for i in range(16)] + [na_roda(i, 7, .1, (.8, 1.7, 1.9), 1) for i in range(0, 16, 4)] + [disco(13, -.3, 2)], ['ouro', 'branco', 'luz'])
    modelo('pulso', [disco(22)] + parede(9, 0, 5, 1), ['onda', 'chamas'])
    v = []
    for i in range(26):
        y = -12.5 + i
        for lado, t in ((0, 0), (8, 1)): v.append(na_roda(i + lado, 13, y, (3.4, 1.9, 1.9) if i % 4 else (3.8, 3, 3), t if i % 4 else 2))
    modelo('dna', v, ['azul_neon', 'rosa_neon', 'branco'])
    modelo('arcoiris', parede(14, -14, 14), ['arcoiris'])
    for n in ('azul', 'rosa', 'verde'): modelo(f'orbita_{n}', [disco(20), gira(caixa((0, 0, 18.6), (3.4, 3.4, 3.4), 1), 0), caixa((0, 0, 18.6), (2, 4.6, 2), 1)], [f'orbita_{n}', f'{n}_neon'])
    bolhas = [((0, 0, 0), (16, 5, 11)), ((-5, 2.5, 1), (8, 6, 8)), ((4, 3.5, -1), (9, 7, 8)), ((9, .5, 1), (7, 4, 7)), ((-10, .3, -1), (7, 3.6, 7)), ((1, 1, 5), (10, 4, 6)), ((-2, .6, -5.5), (11, 4, 5))]
    chuva = [{'from': [8 - 8, 8 - 30 + 6, 8 + z], 'to': [8 + 8, 8 - 2, 8 + z], 'faces': {f: {'uv': [0, 0, 16, 16], 'texture': '#1'} for f in ('north', 'south')}} for z in (-5, 5)] + [{'from': [8 + x, 8 - 24, 8 - 6], 'to': [8 + x, 8 - 2, 8 + 6], 'faces': {f: {'uv': [0, 0, 16, 16], 'texture': '#1'} for f in ('east', 'west')}} for x in (-8, 8)]
    modelo('nuvem', [caixa(c, t) for c, t in bolhas] + chuva + [{'from': [8 + 2, 8 - 24, 8 + 6.5], 'to': [8 + 12, 8 - 2, 8 + 6.5], 'faces': {f: {'uv': [0, 0, 16, 16], 'texture': '#2'} for f in ('north', 'south')}}], ['nuvem', 'chuva', 'corisco'])
    modelo('raios', parede(14, -11, 7), ['raios']); modelo('furia', parede(14, -11, 7) + parede(11, -11.5, -3, 1), ['furia', 'chamas_vermelhas'])
    modelo('runa_fora', [disco(23)] + parede(21.5, 0, 9, 1), ['runa_fora', 'veu']); modelo('runa_dentro', [disco(23)], ['runa_dentro'])
    for n, t, anel in (('terra', 4.6, 0), ('marte', 3.4, 0), ('saturno', 5, 1)): modelo(f'planeta_{n}', [disco(20), caixa((0, 0, 18.6), (t, t, t), 1)] + ([{'from': [8 - 5, 8, 8 + 18.6 - 5], 'to': [8 + 5, 8, 8 + 18.6 + 5], 'rotation': {'origin': [8, 8, 26.6], 'axis': 'z', 'angle': 22.5}, 'faces': {f: {'uv': [0, 0, 16, 16], 'texture': '#2'} for f in ('up', 'down')}}] if anel else []), ['orbita_cinza', n, 'anel_saturno'])
    modelo('escudo', [p for g in (0,) for p in parede(18, -6, 6, 0, range(0, 16, 2), 12)], ['hexagono'])
    modelo('vortice_a', [disco(r, y) for r, y in ((8, -11), (14, -3), (20, 5))], ['vortice']); modelo('vortice_b', [disco(r, y) for r, y in ((11, -7), (17, 1), (23, 9))], ['vortice'])
    v = []
    for i in range(16):
        L, H = 5.4, 2.6
        if i % 2: v += [na_roda(i, 17, y, (L, .9, 1.1)) for y in (-H / 2, H / 2)] + [na_roda(i, 17, 0, (.9, H, 1.1), lado=x) for x in (-L / 2 + .3, L / 2 - .3)]
        else: v += [na_roda(i, 17, 0, (L + .6, 1.1, .9), 1, fora=f) for f in (-H / 2, H / 2)] + [na_roda(i, 17, 0, (.9, 1.1, H), 1, lado=x) for x in (-L / 2, L / 2)]
    modelo('corrente', v, ['ferro', 'azul_neon'])
    v = []; N = 25; alt = lambda i: 4.6 * sin(i * .47)
    for i in range(N):  # da cauda (0) para a cabeça
        t = i / (N - 1); g = 1.4 + 3.4 * min(1, t * 1.5) * (1 if t < .85 else .86); y = alt(i) + (i - N / 2) * .62; L = 5.2 * 1.06
        v += [na_roda(i, 13, y, (L, g, g)), na_roda(i, 13, y - g * .42, (L * .96, g * .3, g * .7), 1)]
        if i > 2: v.append(na_roda(i, 13, y + g / 2 + .55, (1.3, 1.2 + g * .22, .6), 2))
        if i in (9, 17): v += [na_roda(i, 13, y - g / 2 - .7, (1.2, 2.2, 1.2), 0, fora=f) for f in (-1.6, 1.6)] + [na_roda(i, 13, y - g / 2 - 1.9, (2.2, .7, 1.7), 2, fora=f) for f in (-1.6, 1.6)]
    i = N; y = alt(N - 1) + (N - 1 - N / 2) * .62 + .8
    v += [na_roda(i, 13, y, (6, 5.2, 5.6)), na_roda(i, 13, y - .5, (4.4, 2.6, 4), lado=4.6), na_roda(i, 13, y - 2.3, (4.8, .9, 3.6), 1, lado=3.9)] + [na_roda(i, 13, y + 1.1, (1.5, 1.3, .5), 3, fora=f, lado=1.6) for f in (-2.85, 2.85)] + [na_roda(i, 13, y + 3.4 + k * 1.5, (1.5, 2, 1), 2, fora=f, lado=-1.6 - k * 1.3) for f in (-1.8, 1.8) for k in (0, 1)] + [na_roda(i, 13, y - .2, (.6, .6, 3), 2, lado=7), *[na_roda(i, 13, y - .4 , (3.4, .35, .35), 2, fora=f, lado=8) for f in (-1.9, 1.9)]]
    modelo('serpente', v, ['escama', 'ventre', 'osso', 'olho'])
    v = [na_roda(i, 8, 0, (3.3, 2.4, 1)) for i in range(16)] + [na_roda(i, 8, -1.4, (3.4, .6, 1.5)) for i in range(16)]
    for i in range(0, 16, 2): v += [na_roda(i, 8, 2.4, (2.2, 2.6, .9)), na_roda(i, 8, 4.4, (1.2, 2, .8)), na_roda(i, 8, 5.9, (1.6, 1.5, 1.5), 1 if i % 4 else 2), na_roda(i, 8, 0, (1.4, 1.4, 1.4), 2 if i % 4 else 1)]
    modelo('coroa', v + parede(6.6, .8, 9, 3), ['ouro', 'rubi', 'safira', 'chamas'])
    modelo('aura_fora', [disco(23)] + parede(21, 0, 9, 1, larg=5), ['anel_fogo', 'labareda'])
    modelo('aura_dentro', parede(14, 3, 13, 0, larg=4.6), ['labareda'])
    modelo('aura_alto', [disco(17)] + [na_roda(i, 16, 0, (1.4, 1.4, 1.4), 1) for i in range(0, 16, 2)], ['anel_fogo', 'branco'])
    modelo('galaxia', [disco(23)] + [gira(caixa((cos(i * 2.4) * (6 + i), 1.5 + i % 4 * 1.6, sin(i * 2.4) * (6 + i)), (.7, .7, .7), 1), 0) for i in range(15)], ['galaxia', 'branco'])
    for n, r in (('verde', 11), ('rosa', 11)):
        e = [((0, a, b), (2 * r + 1, 1, 1)) for a in (-r, r) for b in (-r, r)] + [((a, 0, b), (1, 2 * r + 1, 1)) for a in (-r, r) for b in (-r, r)] + [((a, b, 0), (1, 1, 2 * r + 1)) for a in (-r, r) for b in (-r, r)]
        modelo(f'cubo_{n}', [caixa(c, t) for c, t in e] + [caixa((a, b, c), (2.2, 2.2, 2.2), 1) for a in (-r, r) for b in (-r, r) for c in (-r, r)], [f'{n}_neon', 'branco'])
def loja():
    """Ícones da loja (arte/icones, feitos por icones.py): o normal, o de quem já tem e o trancado."""
    for d in ('items/loja', 'models/item/loja', 'textures/item/loja'): shutil.rmtree(R / d, ignore_errors=True); (R / d).mkdir(parents=True)
    for p in (Path(__file__).parent / 'icones').glob('*.png'):
        im = Image.open(p).convert('RGBA'); a = np.asarray(im).copy(); c = a[..., :3].mean(2, keepdims=True); a[..., :3] = (a[..., :3] * .25 + c * .3).astype('uint8'); preso = Image.fromarray(a, 'RGBA'); d = ImageDraw.Draw(preso)
        d.rectangle([21, 22, 30, 30], fill=(20, 16, 24, 255)); d.arc([22, 16, 29, 26], 180, 360, fill=(20, 16, 24, 255), width=4); d.arc([23, 17, 28, 26], 180, 360, fill=(200, 204, 214, 255), width=2); d.rectangle([22, 23, 29, 29], fill=(226, 176, 60, 255)); d.rectangle([25, 25, 26, 27], fill=(60, 40, 10, 255))
        seu = im.copy(); d = ImageDraw.Draw(seu); d.line([(20, 25), (24, 29), (30, 20)], fill=(12, 40, 16, 255), width=5); d.line([(20, 25), (24, 29), (30, 20)], fill=(90, 236, 90, 255), width=2)
        for s, i in (('', im), ('_seu', seu), ('_preso', preso)):
            n = p.stem + s; i.save(R / f'textures/item/loja/{n}.png', optimize=True)
            (R / f'models/item/loja/{n}.json').write_text(json.dumps({'parent': 'minecraft:item/generated', 'textures': {'layer0': f'eldravar:item/loja/{n}'}})); (R / f'items/loja/{n}.json').write_text(json.dumps({'model': {'type': 'minecraft:model', 'model': f'eldravar:item/loja/{n}'}}))
if __name__ == '__main__': limpa(); arte(); modelos(); loja(); print(len(list((R / 'items/fx').glob('*'))), 'modelos', sum(p.stat().st_size for p in (R / 'textures/item/fx').glob('*.png')) // 1024, 'KB de textura')
