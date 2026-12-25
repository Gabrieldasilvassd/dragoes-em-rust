"""Prévia das auras fora do jogo: pontos vindos do Rust e as figuras das partículas do Minecraft instalado (nada delas é copiado para o mod).
python movimentos_previa.py movimentos.json minecraft.jar saida [nomes separados por vírgula]"""
import io, json, random, sys, zipfile
import numpy as np
from PIL import Image, ImageDraw, ImageFont
W, H, E, NQ = 250, 290, 66, 60
z = zipfile.ZipFile(sys.argv[2]); fig = lambda n: np.asarray(Image.open(io.BytesIO(z.read(f'assets/minecraft/textures/particle/{n}.png'))).convert('RGBA'), float)
G = [fig(f'glitter_{i}') for i in range(7, -1, -1)]; GE = [fig(f'generic_{i}') for i in range(7, -1, -1)]
# figuras, vida em tiques, atrito, tamanho em blocos, cor, queda por tique
T = {'flame': ([fig('flame')], (12, 34), .96, .22, None, 0), 'soul_fire_flame': ([fig('soul_fire_flame')], (12, 34), .96, .22, None, 0), 'end_rod': (G, (60, 71), .91, .19, None, .0005),
     'enchant': ([fig(f'sga_{c}') for c in 'abcdefghij'], (30, 39), 1, .15, (.85, .75, 1), 0), 'electric_spark': ([fig('glow')], (2, 4), .96, .2, (.75, .9, 1), 0),
     'squid_ink': (GE, (8, 20), .92, .32, (.12, .1, .16), 0), 'totem_of_undying': (G, (60, 71), .6, .19, (.85, .9, .25), .02),
     'firefly': ([fig('firefly')], (40, 70), 1, .1, None, -.0002), 'happy_villager': ([fig('glint')], (16, 40), .9, .16, None, 0), 'wax_on': ([fig('glow')], (10, 30), .96, .16, (1, .75, .2), 0), 'portal': (GE[:3], (40, 50), 1, .1, (.6, .2, .9), 0), 'reverse_portal': (GE[:3], (40, 60), 1, .12, (.7, .25, 1), -.0004),
     'copper_fire_flame': ([fig('copper_fire_flame')], (12, 34), .96, .22, None, 0), 'glow': ([fig('glow')], (10, 30), .96, .18, (.4, 1, .85), 0), 'witch': ([fig(f'spell_{i}') for i in range(7, -1, -1)], (8, 40), .96, .18, (.75, .15, .9), -.0004),
     'firework': ([fig(f'spark_{i}') for i in range(7, -1, -1)], (48, 60), .91, .19, None, .002), 'enchanted_hit': ([fig('enchanted_hit')], (6, 14), .7, .2, (.3, .9, 1), .01), 'cherry_leaves': ([fig('cherry_0'), fig('cherry_4'), fig('cherry_8')], (60, 90), 1, .13, None, .0006), 'snowflake': ([fig(f'generic_{i}') for i in range(7, -1, -1)], (20, 50), .95, .14, (.92, .96, 1), .001),
     'heart': ([fig('heart')], (16, 17), .86, .26, None, -.002)}
C, S = np.cos(.3), np.sin(.3)
def P(p): x, y, d = p[0], p[1] - .95, p[2]; return W / 2 + x * E, H / 2 - 4 - (y * C - d * S) * E, y * S + d * C
def cola(t, im, cx, cy, tam, cor):
    n = max(2, round(tam * E)); i = im[(np.arange(n) * im.shape[0] // n)][:, (np.arange(n) * im.shape[1] // n)]; x, y = round(cx - n / 2), round(cy - n / 2)
    x0, y0, x1, y1 = max(0, x), max(0, y), min(W, x + n), min(H, y + n)
    if x0 >= x1 or y0 >= y1: return
    i = i[y0 - y:y1 - y, x0 - x:x1 - x]; a = i[..., 3:] / 255; t[y0:y1, x0:x1] = t[y0:y1, x0:x1] * (1 - a) + i[..., :3] * (cor or 1) * a
CORPO = [((-.25, 0), (0, .72), (52, 60, 96)), ((0, 0), (.25, .72), (58, 66, 104)), ((-.25, .72), (.25, 1.42), (120, 52, 48)), ((-.45, .72), (-.25, 1.42), (138, 62, 54)), ((.25, .72), (.45, 1.42), (138, 62, 54)), ((-.25, 1.42), (.25, 1.92), (206, 162, 132))]
def ladrilho(nome, part, tiques, anda=0):
    figs, vida, atr, tam, cor, queda = T[part.split(':')[1]]; r = random.Random(1); vivas = []; saida = []
    for t in range(240):
        for p in vivas: p[0] = p[0] + p[1] + (anda, 0, 0); p[1] *= atr; p[1][1] -= queda; p[2] += 1
        vivas = [p for p in vivas if p[2] < p[3]] + [[np.array(o) + (0, 1, 0), np.array(c, float), 0, r.randint(*vida), r.randrange(99)] for o, c in tiques[t]]
        if t < 240 - NQ * 2 or t % 2: continue
        im = np.zeros((H, W, 3)); im[:] = (62, 74, 96); L = sorted(((P(p[0]), p) for p in vivas), key=lambda q: q[0][2]); corpo = False
        def poe():
            for a, b, c in CORPO: x0, y0, _ = P((a[0], b[1], 0)); x1, y1, _ = P((b[0], a[1], 0)); im[round(y0):round(y1), round(x0):round(x1)] = c
        for (x, y, d), p in L:
            if d > 0 and not corpo: poe(); corpo = True
            k = p[2] / p[3]; f = figs[p[4] % len(figs)] if part.endswith('enchant') else figs[min(len(figs) - 1, int(k * len(figs)))]
            cola(im, f, x, y, tam * (1 - k * k * .5 if 'flame' in part else 1), cor)
        if not corpo: poe()
        i = Image.fromarray(im.clip(0, 255).astype('uint8')); ImageDraw.Draw(i).text((W / 2, H - 16), nome, font=ImageFont.truetype('C:/Windows/Fonts/constanb.ttf', 18), fill=(255, 222, 130), anchor='mm'); saida.append(i)
    return saida
tudo = json.load(open(sys.argv[1], encoding='utf-8')); so = sys.argv[4].split(',') if len(sys.argv) > 4 else []
rr = random.Random(4); esp = lambda c, s, v, n: [[[c[k] + rr.gauss(0, s) for k in range(3)], [rr.gauss(0, v) for _ in range(3)]] for _ in range(n)]
import math
def fogos(n, f): return [[[1.1, .6, 0], [math.sqrt(1 - (1 - 2 * (i + .5) / n) ** 2) * math.cos(i * 2.399963) * f, (1 - 2 * (i + .5) / n) * f, math.sqrt(1 - (1 - 2 * (i + .5) / n) ** 2) * math.sin(i * 2.399963) * f]] for i in range(n)]
if so and so[0] == 'rastros':  # quem anda para a direita: o mundo passa para a esquerda
    tudo = [(n, f'x:{p}', [esp((0, -.85, 0), .12, .01, 2) if t % 3 == 0 else [] for t in range(240)], -.1) for n, p in (('Vaga-lumes', 'firefly'), ('Pó de Esmeralda', 'happy_villager'), ('Pólen Dourado', 'wax_on'), ('Portal', 'portal'), ('Centelhas', 'electric_spark'), ('Fogo Verde', 'copper_fire_flame'), ('Tinta de Luz', 'glow'), ('Passos do Vazio', 'reverse_portal'))]
    tudo += [('Golpe', 'x:enchanted_hit', [esp((1.1, .2, 0), .3, .08, 12) if t % 20 == 0 else [] for t in range(240)]), ('Flecha', 'x:soul_fire_flame', [esp((-1.7 + (t % 24) * .15, .3 + .02 * (t % 24) * (24 - t % 24) / 6, .5), .05, 0, 2) for t in range(240)]), ('Abate', 'x:end_rod', [fogos(40, .22) if t % 60 == 30 else [] for t in range(240)]), ('Teleporte', 'x:flame', [esp((0, 0, 0), .5, .05, 25) if t % 40 == 10 else [] for t in range(240)])]
elif so: tudo = [a for a in tudo if a[0] in so]
L = [ladrilho(*a) for a in tudo]; col = 4; Q = []
for f in range(NQ):
    o = Image.new('RGB', (col * W, -(-len(L) // col) * H), (62, 74, 96)); [o.paste(l[f], (i % col * W, i // col * H)) for i, l in enumerate(L)]; Q.append(o)
Q[20].save(sys.argv[3] + '.png'); p = Q[20].quantize(255); Q = [q.quantize(palette=p, dither=0) for q in Q]; Q[0].save(sys.argv[3] + '.gif', save_all=True, append_images=Q[1:], duration=100, loop=0)
