"""Os quatro chefes animados das torres, de Bosses of Mass Destruction (LGPL-3.0; barribob/miyo6032 e CERBON).
Rode depois de gerar.py: chefes.py <pasta .../assets/bosses_of_mass_destruction>. Com --previa <png>, desenha também cada um parado e atacando."""
import json, math, shutil, sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFont
R = Path(__file__).resolve().parent.parent / 'resources/assets/eldravar'
# nome no mod: (arquivo de origem, escala, animação da prévia, instante)
CHEFES = {'lich': ('lich', 1.0, 'summon_fireball', 2.2), 'obelisco': ('obsidilith', 1.0, 'summon', .6), 'manopla': ('gauntlet', 1.0, 'cast', 1.0), 'flor': ('void_blossom', 1.0, 'leaf_blade', 2.0)}
SONS = ['comet_prepare', 'comet_shoot', 'missile_prepare', 'missile_shoot', 'minion_summon', 'teleport_prepare', 'rage_prepare', 'gauntlet_cast', 'gauntlet_laser_charge', 'gauntlet_spin_punch', 'gauntlet_death',
        'obsidilith_burst', 'obsidilith_prepare_attack', 'wave_indicator', 'spike', 'spike_indicator', 'spore_prepare', 'spore_impact', 'petal_blade', 'void_blossom_spike', 'void_blossom_fall']
def grava(p, d): p = R / p; p.parent.mkdir(parents=True, exist_ok=True); p.write_text(json.dumps(d, ensure_ascii=False, separators=(',', ':')), encoding='utf-8')
def copia(B):
    for nosso, (deles, *_ ) in CHEFES.items():
        geo = json.loads((B / f'geo/{deles}.geo.json').read_text(encoding='utf-8')); ani = json.loads((B / f'animations/{deles}.animation.json').read_text(encoding='utf-8'))
        ani['animations'] = {k: v for k, v in ani['animations'].items() if v.get('bones')}  # as vazias só marcavam lugar no original
        raiz = next(b['name'] for b in geo['minecraft:geometry'][0]['bones'] if 'parent' not in b)
        ani['animations'].setdefault('idle', {'loop': True, 'animation_length': 4, 'bones': {raiz: {'position': {'0.0': {'vector': [0, 0, 0]}, '2.0': {'vector': [0, 3, 0], 'easing': 'easeInOutSine'}, '4.0': {'vector': [0, 0, 0], 'easing': 'easeInOutSine'}}}}})
        grava(f'geckolib/models/chefe_{nosso}.geo.json', geo); grava(f'geckolib/animations/chefe_{nosso}.animation.json', ani)
        for sub in ('entity', 'item'):
            (R / f'textures/{sub}').mkdir(parents=True, exist_ok=True); shutil.copy(B / f'textures/entity/{deles}.png', R / f'textures/{sub}/chefe_{nosso}.png')
        grava(f'models/item/chefe_{nosso}.json', {'parent': 'minecraft:item/generated', 'textures': {'layer0': f'eldravar:item/chefe_{nosso}'}})
        grava(f'moddedmc/rigs/chefe_{nosso}.json', {'geometry': f'eldravar:chefe_{nosso}', 'animations': f'eldravar:chefe_{nosso}', 'texture': f'eldravar:textures/entity/chefe_{nosso}.png', 'clip': 'idle', 'yaw_offset': 180, 'scale': 1.0,
            'transition_ticks': 5, 'controllers': [{'name': 'corpo', 'transition_ticks': 5}, {'name': 'ataque', 'transition_ticks': 3}]})
    (R / 'sounds/chefe').mkdir(parents=True, exist_ok=True)
    for s in SONS: shutil.copy(B / f'sounds/{s}.ogg', R / f'sounds/chefe/{s}.ogg')
    grava('sounds.json', {f'chefe.{s}': {'sounds': [f'eldravar:chefe/{s}']} for s in SONS})

# --- prévia: o mesmo cálculo do GeckoLib (x espelhado; giros z, y, x), com pontos bem juntos no lugar de triângulos
def gira(rx, ry, rz):
    a, b, c = (math.radians(v) for v in (-rx, -ry, rz)); X = np.array([[1, 0, 0], [0, math.cos(a), -math.sin(a)], [0, math.sin(a), math.cos(a)]])
    Y = np.array([[math.cos(b), 0, math.sin(b)], [0, 1, 0], [-math.sin(b), 0, math.cos(b)]]); Z = np.array([[math.cos(c), -math.sin(c), 0], [math.sin(c), math.cos(c), 0], [0, 0, 1]]); return Z @ Y @ X
def valor(canal, t, base):
    if canal is None: return np.array([base] * 3, float)
    if not isinstance(canal, dict) or 'vector' in canal: canal = {'0': canal}
    def v(k):
        k = k.get('vector', k.get('post', k)) if isinstance(k, dict) else k; k = k if isinstance(k, list) else [k] * 3
        if isinstance(k, dict): k = k['vector']
        return np.array([x if isinstance(x, (int, float)) else 0 for x in k], float)
    ks = sorted((float(k), v(x)) for k, x in canal.items()) if len(canal) < 2 else sorted(((float(k), v(x)) for k, x in canal.items()), key=lambda p: p[0])
    if t <= ks[0][0]: return ks[0][1]
    for (a, x), (b, y) in zip(ks, ks[1:]):
        if a <= t <= b: return x + (y - x) * (t - a) / max(b - a, 1e-6)
    return ks[-1][1]
def desenha(nome, clipe, t, lado=620, giro=-.55):
    geo = json.loads((R / f'geckolib/models/chefe_{nome}.geo.json').read_text(encoding='utf-8'))['minecraft:geometry'][0]; ani = json.loads((R / f'geckolib/animations/chefe_{nome}.animation.json').read_text(encoding='utf-8'))['animations'][clipe]['bones']
    tex = np.asarray(Image.open(R / f'textures/entity/chefe_{nome}.png').convert('RGBA')).astype(float); th, tw = tex.shape[0] / geo['description']['texture_height'], tex.shape[1] / geo['description']['texture_width']
    ossos = {b['name']: b for b in geo['bones']}; mundo = {}
    def mat(n):
        if n in mundo: return mundo[n]
        b = ossos[n]; A, d = mat(b['parent']) if b.get('parent') in ossos else (np.eye(3), np.zeros(3)); k = ani.get(n, {})
        p = np.array(b.get('pivot', [0, 0, 0]), float) * (-1, 1, 1); g = np.array(b.get('rotation', [0, 0, 0]), float) + valor(k.get('rotation'), t, 0); pos = valor(k.get('position'), t, 0) * (-1, 1, 1)
        M = gira(*g) @ np.diag(valor(k.get('scale'), t, 1)); mundo[n] = (A @ M, A @ (p + pos - M @ p) + d); return mundo[n]
    pts, cor = [], []
    for b in geo['bones']:
        A, d = mat(b['name'])
        for c in b.get('cubes', []):
            w, h, q = c['size']; u, v = c['uv']; inf = c.get('inflate', 0); o = np.array([-(c['origin'][0] + w), c['origin'][1], c['origin'][2]], float)
            cp = np.array(c.get('pivot', [0, 0, 0]), float) * (-1, 1, 1); G = gira(*c.get('rotation', [0, 0, 0]))
            esp = c.get('mirror', b.get('mirror', False))
            for (u0, v0, du, dv), org, eu, ev, luz in [((u + q, v + q, w, h), (w, h, 0), (-1, 0, 0), (0, -1, 0), .8), ((u + 2 * q + w, v + q, w, h), (0, h, q), (1, 0, 0), (0, -1, 0), .8), ((u, v + q, q, h), (w, h, q), (0, 0, -1), (0, -1, 0), .6), ((u + q + w, v + q, q, h), (0, h, 0), (0, 0, 1), (0, -1, 0), .6),
                    ((u + q, v, w, q), (w, h, q), (-1, 0, 0), (0, 0, -1), 1.), ((u + q + w, v, w, q), (w, 0, 0), (-1, 0, 0), (0, 0, 1), .5)]:
                if du <= 0 or dv <= 0: continue
                n = 5; a, e = np.meshgrid((np.arange(math.ceil(du) * n) + .5) / n, (np.arange(math.ceil(dv) * n) + .5) / n); a, e = np.minimum(a, du).ravel(), np.minimum(e, dv).ravel()
                P = o + np.array(org, float) + a[:, None] * np.array(eu) + e[:, None] * np.array(ev); P = (P - cp) @ G.T + cp
                x = np.clip(((u0 + (du - a if esp else a)) * tw).astype(int), 0, tex.shape[1] - 1); y = np.clip(((v0 + e) * th).astype(int), 0, tex.shape[0] - 1); k = tex[y, x]; ok = k[:, 3] > 60
                pts.append((P @ A.T + d)[ok]); cor.append(k[ok, :3] * luz)
    P, C = np.concatenate(pts), np.concatenate(cor); cam = gira(-12, 0, 0) @ gira(0, math.degrees(giro), 0); Q = P @ cam.T
    lo, hi = Q.min(0), Q.max(0); e = min(lado * .9 / max(hi[0] - lo[0], hi[1] - lo[1]), 5 * 1.4); im = np.zeros((lado, lado, 3)) + (24, 26, 34)
    # olhando de frente (o modelo olha para -z)
    X = (lado / 2 - (Q[:, 0] - (lo[0] + hi[0]) / 2) * e).astype(int); Y = (lado / 2 - (Q[:, 1] - (lo[1] + hi[1]) / 2) * e).astype(int); ordem = np.argsort(-Q[:, 2])
    for dx in (0, 1):
        for dy in (0, 1): im[np.clip(Y[ordem] + dy, 0, lado - 1), np.clip(X[ordem] + dx, 0, lado - 1)] = C[ordem]
    return Image.fromarray(im.astype('uint8')), (P[:, 1].max() - P[:, 1].min()) / 16
if __name__ == '__main__':
    copia(Path(sys.argv[1]))
    if '--previa' in sys.argv:
        F = lambda s: ImageFont.truetype('C:/Windows/Fonts/georgiab.ttf', s); NOMES = {'lich': 'Hrimgar, o Rei Congelado', 'obelisco': 'O Monólito do Sol Caído', 'manopla': 'Vulkar, o Punho da Forja', 'flor': 'Morwen, a Flor do Vazio'}
        tela = Image.new('RGB', (4 * 480, 2 * 480 + 60), (24, 26, 34)); d = ImageDraw.Draw(tela)
        for i, (k, (_, _, clipe, t)) in enumerate(CHEFES.items()):
            d.text((i * 480 + 240, 32), NOMES[k], font=F(26), fill=(240, 214, 150), anchor='mm')
            for j, (c, q) in enumerate((('idle', .3), (clipe, t))): im, alto = desenha(k, c, q, 480); tela.paste(im, (i * 480, 60 + j * 480))
            print(k, round(alto, 1), 'blocos')
        tela.save(sys.argv[sys.argv.index('--previa') + 1])
