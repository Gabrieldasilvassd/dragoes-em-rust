"""Prévia dos efeitos fora do jogo: usa os modelos, as texturas e os giros de verdade. python efeitos_previa.py formas.json saida"""
import json, sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFont
R = Path(__file__).parent.parent / 'resources/assets/eldravar'; W, H, E = 250, 290, 74; NQ = 36
def mat(q):
    x, y, z, w = q; return np.array([[1-2*(y*y+z*z), 2*(x*y-z*w), 2*(x*z+y*w)], [2*(x*y+z*w), 1-2*(x*x+z*z), 2*(y*z-x*w)], [2*(x*z-y*w), 2*(y*z+x*w), 1-2*(x*x+y*y)]])
def eixo(a, g): c, s = np.cos(g), np.sin(g); return np.array({'y': [[c, 0, s], [0, 1, 0], [-s, 0, c]], 'z': [[c, -s, 0], [s, c, 0], [0, 0, 1]], 'x': [[1, 0, 0], [0, c, -s], [0, s, c]]}[a])
# cantos de cada face: (u0v0, u1v0, u0v1)
F = {'south': 'fTb tTb fFb'.split(), 'north': 'tTa fTa tFa'.split(), 'east': 'tTb tTa tFb'.split(), 'west': 'fTa fTb fFa'.split(), 'up': 'fTa tTa fTb'.split(), 'down': 'fFb tFb fFa'.split()}
def ponto(c, a, b): return np.array([b[0] if c[0] == 't' else a[0], b[1] if c[1] == 'T' else a[1], b[2] if c[2] == 'b' else a[2]], float)
def carrega(nome):
    m = json.loads((R / f'models/item/fx/{nome}.json').read_text()); tex = {}
    for k, v in m['textures'].items():
        f = R / f"textures/item/fx/{v.split('/')[-1]}.png"; im = np.asarray(Image.open(f).convert('RGBA'), float); mc = Path(str(f) + '.mcmeta')
        a = json.loads(mc.read_text())['animation'] if mc.exists() else {'height': im.shape[0], 'frametime': 1}; tex['#' + k] = (im.reshape(-1, a['height'], *im.shape[1:]), a['frametime'])
    q = []
    for e in m['elements']:
        a, b = e['from'], e['to']; r = e.get('rotation'); M = eixo(r['axis'], np.radians(r['angle'])) if r else np.eye(3); o = np.array(r['origin'] if r else [8, 8, 8], float)
        for f, d in e['faces'].items(): q.append(([M @ (ponto(c, a, b) - o) + o - 8 for c in F[f]], d['uv'], d['texture'], {'up': 1, 'down': .72, 'east': .86, 'west': .86}.get(f, .95)))
    return q, tex
def pinta(tela, P, U, V, im, uv, luz):
    """Paralelogramo: P canto, U e V lados, em pontos da tela."""
    det = U[0] * V[1] - U[1] * V[0]
    if abs(det) < .3: return
    xs = [P[0], P[0]+U[0], P[0]+V[0], P[0]+U[0]+V[0]]; ys = [P[1], P[1]+U[1], P[1]+V[1], P[1]+U[1]+V[1]]
    x0, x1, y0, y1 = max(0, int(min(xs))), min(W, int(max(xs)) + 2), max(0, int(min(ys))), min(H, int(max(ys)) + 2)
    if x0 >= x1 or y0 >= y1: return
    X, Y = np.meshgrid(np.arange(x0, x1) + .5 - P[0], np.arange(y0, y1) + .5 - P[1]); s = (X * V[1] - Y * V[0]) / det; t = (Y * U[0] - X * U[1]) / det; ok = (s >= 0) & (s < 1) & (t >= 0) & (t < 1)
    h, w = im.shape[:2]; u = ((uv[0] + (uv[2] - uv[0]) * s) / 16 * w).astype(int).clip(0, w - 1); v = ((uv[1] + (uv[3] - uv[1]) * t) / 16 * h).astype(int).clip(0, h - 1)
    c = im[v, u]; a = c[..., 3:] / 255 * ok[..., None]; z = tela[y0:y1, x0:x1]; z[:] = z * (1 - a) + c[..., :3] * luz * a
CORPO = [((-.25, 0, -.13), (0, .75, .13), (52, 60, 96)), ((0, 0, -.13), (.25, .75, .13), (58, 66, 104)), ((-.25, .75, -.13), (.25, 1.45, .13), (120, 52, 48)), ((-.45, .75, -.13), (-.25, 1.45, .13), (138, 62, 54)), ((.25, .75, -.13), (.45, 1.45, .13), (138, 62, 54)), ((-.25, 1.45, -.25), (.25, 1.95, .25), (206, 162, 132))]
def ladrilho(arg):
    chave, nome, partes = arg; costas = chave.startswith('asas'); C = eixo('x', .3) @ eixo('y', np.pi + .5 if costas else -.5); cx, cy = W / 2, H - 70
    P = lambda v: (lambda r: np.array([cx + r[0] * E, cy - r[1] * E, r[2]]))(C @ v); pecas = [(carrega(m), alt, esc, rot) for m, alt, esc, rot in partes]; saida = []
    for f in range(NQ):
        tela = np.zeros((H, W, 3)); tela[:] = (24, 27, 36); fila = []
        for a, b, cor in CORPO:
            im = np.full((1, 1, 4), 255.); im[..., :3] = cor
            for n, c in F.items(): q = [P(ponto(k, a, b)) for k in c]; fila.append((q, [0, 0, 16, 16], im, {'up': 1.1, 'down': .5, 'east': .75, 'west': .75}.get(n, .95)))
        for (quads, tex), alt, esc, rot in pecas:
            M = mat(rot[f]) @ np.diag([-1, 1, -1]) * esc / 16  # o jogo desenha itens virados meia volta
            for cantos, uv, tx, luz in quads: im, ft = tex[tx]; fila.append(([P(M @ c + (0, alt, 0)) for c in cantos], uv, im[(f * 2 // ft) % len(im)], luz))
        fila.sort(key=lambda z: (z[0][1][2] + z[0][2][2]) / 2)
        for q, uv, im, luz in fila: pinta(tela, q[0], q[1] - q[0], q[2] - q[0], im, uv, luz)
        i = Image.fromarray(tela.clip(0, 255).astype('uint8')); ImageDraw.Draw(i).text((W / 2, H - 18), nome, font=ImageFont.truetype('C:/Windows/Fonts/constanb.ttf', 18), fill=(236, 196, 104), anchor='mm'); saida.append(i)
    return saida
if __name__ == '__main__':
    tudo = json.loads(Path(sys.argv[1]).read_text(encoding='utf-8')); so = sys.argv[3:]; tudo = [t for t in tudo if not so or t[0] in so]
    with ProcessPoolExecutor(4) as ex: L = list(ex.map(ladrilho, tudo))
    col = min(6, len(L)); Q = []
    for f in range(NQ):
        o = Image.new('RGB', (col * W, -(-len(L) // col) * H), (24, 27, 36)); [o.paste(l[f], (i % col * W, i // col * H)) for i, l in enumerate(L)]; Q.append(o)
    Q[9].save(sys.argv[2] + '.png'); p = Q[9].quantize(255); Q = [q.quantize(palette=p, dither=0) for q in Q]; Q[0].save(sys.argv[2] + '.gif', save_all=True, append_images=Q[1:], duration=100, loop=0)
