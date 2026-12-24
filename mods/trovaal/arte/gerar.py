"""Gera o modelo, a textura e as animações do Trovaal (arte original deste projeto)."""
import json, math, random, sys
from pathlib import Path
import numpy as np
from PIL import Image
R = Path(__file__).resolve().parent.parent / 'resources' / 'assets' / 'trovaal'
N = 256
bones, tex, shelf = [], np.zeros((N, N, 4), np.uint8), [0, 0, 0]
rng = random.Random(7)
PAL = {'azul': (27, 44, 88), 'prata': (176, 190, 208), 'membrana': (58, 92, 158), 'chifre': (214, 222, 232), 'olho': (120, 235, 255), 'ventre': (112, 130, 160)}

def pack(w, h):
    x, y, r = shelf
    if x + w > N: x, y, r = 0, y + r, 0
    if y + h > N: sys.exit('textura cheia')
    shelf[:] = [x + w, y, max(r, h)]
    return x, y

def paint(u, v, w, h, mat):
    c = PAL[mat]
    for j in range(h):
        for i in range(w):
            k = 1 + rng.uniform(-.07, .07)
            if mat == 'azul' and (i + (j // 2) * 2) % 4 == 0 and j % 2 == 0: k *= .78      # escamas
            if mat == 'prata' and j % 4 == 3: k *= .8                                      # placas
            if mat == 'membrana': k *= 1.25 if (i * 2 + j) % 13 == 0 else .92 + .12 * j / h  # nervuras
            tex[v + j, u + i] = [min(255, int(x * k)) for x in c] + [255]

def bone(name, parent, pivot, rot=(0, 0, 0), cubes=()):
    """cubes: (origem, tamanho, material); o osso '_e' ganha um espelho '_d' com a mesma textura."""
    out = []
    for o, s, m in cubes:
        w, h, d = s
        u, v = pack(2 * (w + d), d + h); paint(u, v, 2 * (w + d), d + h, m)
        out.append({'origin': list(o), 'size': list(s), 'uv': [u, v]})
    bones.append({'name': name, **({'parent': parent} if parent else {}), 'pivot': list(pivot), 'rotation': list(rot), 'cubes': out})
    if name.endswith('_e'):
        mir = [{'origin': [-c['origin'][0] - c['size'][0], *c['origin'][1:]], 'size': c['size'], 'uv': c['uv'], 'mirror': True} for c in out]
        p = parent[:-2] + '_d' if parent.endswith('_e') else parent
        bones.append({'name': name[:-2] + '_d', 'parent': p, 'pivot': [-pivot[0], *pivot[1:]], 'rotation': [rot[0], -rot[1], -rot[2]], 'cubes': mir})

bone('raiz', None, (0, 0, 0))
bone('corpo', 'raiz', (0, 20, 0), cubes=[((-5, 15, -12), (10, 10, 24), 'azul'), ((-4, 14, -11), (8, 1, 22), 'ventre'), ((-2, 25, -10), (4, 2, 6), 'prata'), ((-2, 25, -2), (4, 2, 6), 'prata'), ((-2, 25, 6), (4, 1, 5), 'prata')])
bone('pescoco1', 'corpo', (0, 21, -11), (-28, 0, 0), [((-3, 18, -21), (6, 6, 11), 'azul'), ((-1, 24, -19), (2, 2, 7), 'prata')])
bone('pescoco2', 'pescoco1', (0, 21, -20), (10, 0, 0), [((-2.5, 18.5, -29), (5, 5, 10), 'azul'), ((-1, 23.5, -28), (2, 1, 7), 'prata')])
bone('cabeca', 'pescoco2', (0, 21, -28), (20, 0, 0), [((-3.5, 18.5, -36), (7, 6, 8), 'azul'), ((-2, 19, -43), (4, 3, 7), 'azul'), ((-1, 22, -42), (2, 1, 6), 'prata'), ((-3, 24.5, -35), (6, 1, 6), 'prata')])
bone('olho_e', 'cabeca', (3.5, 22, -34), cubes=[((3.1, 21.5, -35), (1, 2, 2), 'olho')])
bone('mandibula', 'cabeca', (0, 19, -34), cubes=[((-2, 17.5, -42), (4, 1, 8), 'ventre')])
bone('chifre_e', 'cabeca', (2.5, 24, -29), (-26, 14, 0), [((1.5, 23, -29), (2, 2, 9), 'chifre')])
bone('ponta_e', 'chifre_e', (2.5, 24, -20), (16, 0, 0), [((2, 23.5, -20), (1, 1, 10), 'chifre')])
for i, (z, s, l) in enumerate([(12, 7, 11), (22, 5, 11), (32, 4, 11), (42, 2, 11)], 1):
    bone(f'cauda{i}', 'corpo' if i == 1 else f'cauda{i-1}', (0, 20, z), (-4 if i < 3 else 3, 0, 0), [((-s / 2, 20 - s / 2, z - 1), (s, s, l), 'azul'), ((-.5, 20 + s / 2, z + 1), (1, 2, 6), 'prata')])
bone('leque_e', 'cauda4', (1, 20, 50), (0, 28, 0), [((0, 19.5, 50), (6, 1, 12), 'prata')])
def asa(n, y, z, l1, l2, c1, c2, sweep):
    bone(f'{n}_e', 'corpo', (4, y, z), (0, -sweep, 12), [((4, y - 1, z - 1), (l1, 2, 2), 'prata'), ((4, y - .5, z + 1), (l1, 1, c1), 'membrana')])
    bone(f'{n}_ponta_e', f'{n}_e', (4 + l1, y, z), (0, -sweep, -10), [((4 + l1, y - .5, z - .5), (l2, 1, 1), 'prata'), ((4 + l1, y - .4, z + .5), (l2, 1, c2), 'membrana')])
asa('asa', 24, -7, 20, 24, 15, 12, 8)          # par da frente, maior
asa('asinha', 21, 5, 14, 16, 10, 8, 22)        # par de trás, menor
for n, x, z in (('braco', 3, -8), ('perna', 3.5, 8)):
    bone(f'{n}_e', 'corpo', (x + 1.5, 17, z), (12 if n == 'perna' else -8, 0, 0), [((x, 8, z - 2), (4, 10, 5), 'azul')])
    bone(f'{n}_pe_e', f'{n}_e', (x + 2, 9, z), (-12 if n == 'perna' else 8, 0, 0), [((x + .5, 1, z - 1), (3, 8, 3), 'azul'), ((x, 0, z - 4), (4, 1, 6), 'prata')])

geo = {'format_version': '1.12.0', 'minecraft:geometry': [{'description': {'identifier': 'geometry.trovaal', 'texture_width': N, 'texture_height': N, 'visible_bounds_width': 8, 'visible_bounds_height': 5, 'visible_bounds_offset': [0, 1.5, 0]}, 'bones': bones}]}

def clip(length, tracks, loop=True):
    """tracks: osso -> função(fase 0..1) -> rotação xyz; o lado '_d' é espelhado sozinho."""
    out = {}
    for b, f in tracks.items():
        chan, f = ('position', f[1]) if isinstance(f, tuple) else ('rotation', f)
        keys = {f'{length * k / 12:.4f}': [round(a, 2) for a in f(k / 12)] for k in range(13)}
        out.setdefault(b, {})[chan] = keys
        if b.endswith('_e'):
            out.setdefault(b[:-2] + '_d', {})[chan] = {t: [a[0], -a[1], -a[2]] for t, a in keys.items()}
    return {'loop': loop, 'animation_length': length, 'bones': out}
S = lambda p, o=0: math.sin(2 * math.pi * (p + o))
still = lambda *r: (lambda p: r)
fold = {'asa_e': lambda p: (0, -62, 26 + S(p)), 'asa_ponta_e': still(0, -50, -30), 'asinha_e': lambda p: (0, -46, 16 + S(p)), 'asinha_ponta_e': still(0, -46, -20)}
tail = lambda a: {f'cauda{i}': (lambda p, i=i: (0, a * S(p, -i * .12), 0)) for i in range(1, 5)}
def flap(a, base=0):   # o par de trás bate meio ciclo atrasado
    return {'asa_e': lambda p: (0, 0, base + a * S(p)), 'asa_ponta_e': lambda p: (0, 0, .7 * a * S(p, -.15)), 'asinha_e': lambda p: (0, 0, base + a * S(p, .4)), 'asinha_ponta_e': lambda p: (0, 0, .7 * a * S(p, .25))}
tuck = {'braco_e': still(55, 0, 0), 'braco_pe_e': still(35, 0, 0), 'perna_e': still(70, 0, 0), 'perna_pe_e': still(20, 0, 0)}
def step(a):
    d = {}
    for n, o in (('braco', 0), ('perna', .5)):
        for side, q in (('e', 0), ('d', .5)):
            d[f'{n}_{side}'] = lambda p, t=o + q: (a * S(p, t), 0, 0)
    return d
def walk(length, a):
    c = clip(length, {**fold, **tail(7)})
    for b, f in step(a).items(): c['bones'][b] = {'rotation': {f'{length * k / 12:.4f}': [round(x, 2) for x in f(k / 12)] for k in range(13)}}
    return c
anims = {
 'parado': clip(3, {**fold, **tail(5), 'pescoco1': lambda p: (1.5 * S(p), 0, 0)}),
 'andar': walk(1, 26),
 'pairar': clip(1, {**flap(34, 4), **tail(4), 'corpo': still(-16, 0, 0), 'cabeca': still(14, 0, 0), 'perna_e': still(28, 0, 0), 'raiz': ('position', lambda p: (0, -2 * S(p, .1), 0))}),
 'voar': clip(.8, {**flap(26), **tail(5), **tuck, 'pescoco1': still(22, 0, 0)}),
 'planar': clip(3, {**flap(3, 2), **tail(4), **tuck, 'pescoco1': still(26, 0, 0)}),
 'sentar': clip(3, {**fold, **tail(4), 'raiz': ('position', still(0, -13, 0)), 'pescoco1': lambda p: (20 + S(p), 0, 0), 'perna_e': still(-82, 0, 0), 'perna_pe_e': still(160, 0, 0), 'braco_e': still(70, 0, 0), 'braco_pe_e': still(12, 0, 0)}),
 'raio': clip(.6, {'mandibula': lambda p: (32 * math.sin(math.pi * p), 0, 0), 'cabeca': lambda p: (-12 * math.sin(math.pi * p), 0, 0)}, False),
}
def gira(r): return [round(-r[0], 2) + 0, r[1], round(-r[2], 2) + 0]   # o GeckoLib inverte X e Z em relacao a previa
def save(p, d):
    p = R / p; p.parent.mkdir(parents=True, exist_ok=True); p.write_text(json.dumps(d, separators=(',', ':')), encoding='utf-8', newline='\n')
geo_out = json.loads(json.dumps(geo)); anims_out = json.loads(json.dumps(anims))
for b in geo_out['minecraft:geometry'][0]['bones']: b['rotation'] = gira(b['rotation'])
for c in anims_out.values():
    for b in c['bones'].values():
        if 'rotation' in b: b['rotation'] = {t: gira(a) for t, a in b['rotation'].items()}
save('geckolib/models/trovaal.geo.json', geo_out)
save('geckolib/animations/trovaal.animation.json', {'format_version': '1.8.0', 'animations': anims_out})
save('moddedmc/rigs/trovaal_display.json', {'geometry': 'trovaal:trovaal', 'animations': 'trovaal:trovaal', 'texture': 'trovaal:textures/entity/trovaal.png', 'clip': 'parado', 'yaw_offset': 180, 'transition_ticks': 5, 'controllers': [{'name': 'corpo', 'transition_ticks': 5}, {'name': 'ataque', 'transition_ticks': 1}], 'rider_seats': [{'bone': 'corpo', 'y': 7, 'z': -5}]})
save('models/item/trovaal.json', {'parent': 'minecraft:item/generated', 'textures': {'layer0': 'trovaal:item/trovaal'}})
t = R / 'textures'; (t / 'entity').mkdir(parents=True, exist_ok=True); (t / 'item').mkdir(exist_ok=True)
Image.fromarray(tex).save(t / 'entity' / 'trovaal.png'); Image.fromarray(tex[24:40, 0:16]).save(t / 'item' / 'trovaal.png')
names = {b['name'] for b in bones}
for a, c in anims.items(): assert set(c['bones']) <= names, (a, set(c['bones']) - names)
print(len(bones), 'ossos', sum(len(b['cubes']) for b in bones), 'cubos', len(anims), 'animacoes; textura usada ate a linha', shelf[1] + shelf[2])

# --- previa simples (nao vai para o jogo) ---
def rot(r):
    x, y, z = np.radians(r); cx, sx, cy, sy, cz, sz = np.cos(x), np.sin(x), np.cos(y), np.sin(y), np.cos(z), np.sin(z)
    return np.array([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]]) @ np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]]) @ np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]])
def render(anim, yaw, pitch, size=560, scale=5):
    img = np.full((size, size, 3), (232, 236, 242), np.uint8); zb = np.full((size, size), -1e9); mats = {}
    cam = rot((pitch, 0, 0)) @ rot((0, yaw, 0))
    for b in bones:
        a = anims[anim]['bones'].get(b['name'], {}); first = lambda c: np.array(list(a[c].values())[2], float) if c in a else np.zeros(3)
        p = np.array(b['pivot'], float); M = rot(np.array(b['rotation']) + first('rotation')); t0 = p - M @ p + first('position')
        if 'parent' in b: PM, Pt = mats[b['parent']]; M, t0 = PM @ M, PM @ t0 + Pt
        mats[b['name']] = (M, t0)
        for c in b['cubes']:
            o, s = np.array(c['origin'], float), np.array(c['size'], float); w, h, d = c['size']; u, v = c['uv']
            for ax, side, (fu, fv, fw, fh) in ((2, 0, (u + d, v + d, w, h)), (2, 1, (u + 2 * d + w, v + d, w, h)), (0, 0, (u, v + d, d, h)), (0, 1, (u + d + w, v + d, d, h)), (1, 1, (u + d, v, w, d)), (1, 0, (u + d + w, v, w, d))):
                i, j = [(2, 1), (0, 2), (0, 1)][ax]; n = np.zeros(3); n[ax] = 2 * side - 1; nn = cam @ M @ n
                if nn[2] <= 0: continue
                g, k = np.meshgrid(np.linspace(0, .999, int(s[i] * scale * 1.6) + 2), np.linspace(0, .999, int(s[j] * scale * 1.6) + 2)); g, k = g.ravel(), k.ravel()
                P = np.zeros((g.size, 3)); P[:, ax] = side * s[ax]; P[:, i] = g * s[i]; P[:, j] = k * s[j]
                Q = (cam @ (M @ (P + o).T + t0[:, None] - np.array([[0], [18], [0]]))).T
                X, Y = (Q[:, 0] * scale + size / 2).astype(int), (size / 2 - Q[:, 1] * scale).astype(int)
                col = tex[(fv + (1 - k - .001) * fh).astype(int) % N, (fu + g * fw).astype(int) % N, :3] * (.55 + .45 * max(0, nn @ np.array([.3, .75, .6])))
                for x, y, z, q in zip(X, Y, Q[:, 2], col):
                    if 0 <= x < size and 0 <= y < size and z > zb[y, x]: zb[y, x] = z; img[y, x] = q
    return img
if len(sys.argv) > 1:
    Image.fromarray(np.vstack([np.hstack([render('planar', 150, 28), render('pairar', 205, 12)]), np.hstack([render('parado', 140, 15), render('voar', 90, 8)])])).save(sys.argv[1])
