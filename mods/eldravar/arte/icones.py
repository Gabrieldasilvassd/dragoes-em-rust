"""Ícones da loja de efeitos (32x32), todos desenhados aqui. python icones.py formas.json movimentos.json -> arte/icones/*.png
O efeitos.py copia o resultado para o mod."""
import json, math, random, re, sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
import efeitos_previa as V
AQUI = Path(__file__).parent; SAI = AQUI / 'icones'; SAI.mkdir(exist_ok=True)
COR = {'flame': (255, 140, 24), 'soul_fire_flame': (60, 222, 236), 'copper_fire_flame': (110, 232, 120), 'end_rod': (255, 246, 226), 'enchant': (196, 160, 255), 'electric_spark': (120, 200, 255), 'squid_ink': (60, 48, 84), 'totem_of_undying': (206, 226, 60), 'firefly': (226, 255, 120), 'happy_villager': (60, 220, 90), 'wax_on': (255, 190, 50), 'portal': (156, 60, 236), 'reverse_portal': (190, 80, 255), 'glow': (90, 255, 214), 'witch': (206, 50, 226), 'firework': (255, 120, 150), 'enchanted_hit': (80, 226, 255), 'heart': (255, 60, 80), 'smoke': (126, 126, 136), 'snowflake': (226, 244, 255), 'note': (110, 220, 60), 'cherry_leaves': (255, 160, 206)}
def acaba(im):
    """Contorno escuro em volta, para ler em qualquer fundo."""
    a = im.getchannel('A').point(lambda v: 255 if v > 90 else 0); f = Image.new('RGBA', im.size, (18, 14, 28, 0)); f.putalpha(a.filter(ImageFilter.MaxFilter(3)).point(lambda v: v * 215 // 255)); return Image.alpha_composite(f, im)
def mix(a, b, t): return tuple(int(a[k] + (b[k] - a[k]) * t) for k in range(3))
def ponto(d, x, y, r, c, chama):
    esc, cla = mix(c, (0, 0, 0), .25), mix(c, (255, 255, 255), .7)
    if chama: d.polygon([(x - r, y), (x, y - r * 2.4), (x + r, y)], fill=esc + (255,)); d.ellipse([x - r, y - r, x + r, y + r], fill=c + (255,)); d.ellipse([x - r * .5, y - r * .4, x + r * .5, y + r * .6], fill=cla + (255,))
    else: d.ellipse([x - r, y - r, x + r, y + r], fill=c + (255,)); d.ellipse([x - r * .5, y - r * .5, x + r * .5, y + r * .5], fill=cla + (255,))
def forma(partes, frente):
    """O próprio modelo 3D do efeito, sem o corpo."""
    C = V.eixo('x', .5) @ V.eixo('y', math.pi if frente else -.5); T = 300; V.W = V.H = T; fila = []; pts = []
    for m, alt, esc, rot in partes:
        qs, tex = V.carrega(m); M = V.mat(rot[9]) @ np.diag([-1, 1, -1]) * esc / 16
        for c, uv, tx, luz in qs: im, ft = tex[tx]; q = [C @ (M @ x + (0, alt, 0)) for x in c]; pts += [q[1], q[2]]; fila.append((q, uv, im[8 // ft % len(im)], luz))
    pts = np.array(pts); lo, hi = pts.min(0), pts.max(0); e = 280 / max(hi[0] - lo[0], hi[1] - lo[1]); mx, my = (lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2
    fila.sort(key=lambda z: (z[0][1][2] + z[0][2][2]) / 2); saidas = []
    for fundo in (0., 255.):  # desenha sobre preto e sobre branco: a diferença é a transparência
        t = np.full((T, T, 3), fundo)
        for q, uv, im, luz in fila: q = [np.array([T / 2 + (x[0] - mx) * e, T / 2 - (x[1] - my) * e]) for x in q]; V.pinta(t, q[0], q[1] - q[0], q[2] - q[0], im, uv, luz)
        saidas.append(t)
    a = np.clip(1 - (saidas[1] - saidas[0]).mean(2, keepdims=True) / 255, 0, 1); cor = np.where(a > .01, saidas[0] / np.maximum(a, .01), 0)
    return Image.fromarray(np.dstack([cor.clip(0, 255), a * 255]).astype('uint8'), 'RGBA').resize((32, 32), Image.LANCZOS)
def aura(part, tiques):
    pts = []
    vida = 34 if 'flame' in part else 60
    for t in range(100 - vida, 100):
        for o, c in tiques[t]: k = min(100 - t, 12); pts.append([o[i] + c[i] * k for i in range(3)])
    if len(pts) > 60: pts = pts[::len(pts) // 60 + 1]
    mx = (max(p[0] for p in pts) + min(p[0] for p in pts)) / 2; P = [(p[0] - mx, p[1] * .95 - p[2] * .3, p[2]) for p in pts]; e = 104 / max(.8, max(abs(p[0]) for p in P) * 2, (max(p[1] for p in P) - min(p[1] for p in P))); my = (max(p[1] for p in P) + min(p[1] for p in P)) / 2
    im = Image.new('RGBA', (128, 128)); d = ImageDraw.Draw(im)
    for x, y, z in sorted(P, key=lambda p: p[2]): ponto(d, 64 + x * e, 64 - (y - my) * e, 5.2 + z * 1.2, mix(COR[part], (0, 0, 0), .0 if z > 0 else .3), 'flame' in part)
    return im.resize((32, 32), Image.LANCZOS)
def rastro(part):
    im = Image.new('RGBA', (128, 128)); d = ImageDraw.Draw(im); c = COR[part]; r = random.Random(part)
    for i, (x, y) in enumerate(((28, 104), (56, 84), (66, 52), (98, 34))):  # pegadas que vão ficando mais fortes
        k = mix((40, 34, 52), c, .4 + i * .2); s = 1 if i % 2 else -1; d.ellipse([x - 9, y - 14, x + 9, y + 8], fill=k + (255,)); d.ellipse([x - 7, y + 10, x + 7, y + 20], fill=k + (255,))
        for _ in range(3): ponto(d, x + r.uniform(-24, 24), y + r.uniform(-20, 20), 4.5, c, 'flame' in part)
    return im.resize((32, 32), Image.LANCZOS)
def acao(part):
    im = Image.new('RGBA', (128, 128)); d = ImageDraw.Draw(im); c = COR[part]
    for i in range(10): a = i * math.tau / 10; ponto(d, 78 + math.cos(a) * 40, 50 + math.sin(a) * 40, 6, c, 'flame' in part)
    d.line([(30, 98), (98, 30)], fill=(64, 70, 92, 255), width=20); d.line([(32, 96), (100, 28)], fill=(208, 216, 234, 255), width=12); d.line([(40, 86), (100, 26)], fill=mix(c, (255, 255, 255), .55) + (255,), width=4)
    d.line([(24, 74), (54, 104)], fill=(226, 176, 60, 255), width=11); d.line([(14, 114), (36, 92)], fill=(116, 70, 40, 255), width=11); d.ellipse([6, 106, 22, 122], fill=(226, 176, 60, 255)); return im.resize((32, 32), Image.LANCZOS)
if __name__ == '__main__':
    lista = re.findall(r'p\((\d), "(\w+)", "([^"]+)", (\d+), (\d+), "(?:minecraft:(\w+))?"\)', (AQUI.parent / 'src/zonas.rs').read_text(encoding='utf-8')); F = {a[0]: a[2] for a in json.load(open(sys.argv[1], encoding='utf-8'))}; A = {a[0]: a[2] for a in json.load(open(sys.argv[2], encoding='utf-8'))}
    for t, k, nome, _, _, part in lista: im = {'0': lambda: rastro(part), '1': lambda: aura(part, A[nome]), '4': lambda: acao(part)}.get(t, lambda: forma(F[k], t == '2'))(); acaba(im).save(SAI / f'{k}.png')
    print(len(lista), 'ícones')
