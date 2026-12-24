"""HUD medieval original de Eldravar: aço escuro, filetes de ouro e rubis. Desenha em 4x a resolução do jogo."""
from PIL import Image, ImageDraw, ImageFilter, ImageChops
from pathlib import Path
import json, math, random, sys
R = Path(__file__).parents[1] / 'resources/assets/minecraft/textures/gui/sprites'
E, S = 4, 4; K = E * S  # escala final e suavização
def cor(h): return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))
def tela(w, h): return Image.new('RGBA', (w * K, h * K), (0, 0, 0, 0))
def fim(im): return im.resize((im.width // S, im.height // S), Image.LANCZOS)
def salva(n, im, meta=None):
    # O Minecraft 26.3 perde imagens largas ao juntar as texturas (aparece rosa). Até 400 de largura, zero falha em 2.500 combinações: ferramentas/atlas/F.java.
    if im.width > 400: im = im.resize((im.width // 2, im.height // 2), Image.LANCZOS)
    p = R / f'{n}.png'; p.parent.mkdir(parents=True, exist_ok=True); im.save(p, optimize=True)
    if meta: Path(f'{p}.mcmeta').write_text(json.dumps({'gui': {'scaling': meta}}), encoding='utf-8')
def grad(t, paradas):
    w, h = t; col = Image.new('RGB', (1, h))
    for y in range(h):
        f = y / max(1, h - 1)
        for (a, ca), (b, cb) in zip(paradas, paradas[1:]):
            if a <= f <= b: k = (f - a) / (b - a or 1); col.putpixel((0, y), tuple(round(u + (v - u) * k) for u, v in zip(cor(ca), cor(cb)))); break
    return col.resize((w, h)).convert('RGBA')
ACO = [(0, '#8d97a8'), (.08, '#5d6675'), (.45, '#3b424e'), (.55, '#2f353f'), (1, '#1d2128')]
OURO = [(0, '#ffeeb0'), (.35, '#e0b04e'), (.6, '#a87424'), (1, '#6b4513')]
FUNDO = [(0, '#07080b'), (.3, '#101319'), (1, '#1c212a')]
def escovado(im, s=1):  # riscos finos do metal polido
    r = random.Random(s); m = Image.new('L', (1, im.height // S)); [m.putpixel((0, y), 118 + r.randint(0, 20)) for y in range(m.height)]
    t = Image.merge('RGBA', [m.resize(im.size, Image.NEAREST)] * 3 + [Image.new('L', im.size, 255)]); return ImageChops.overlay(im.convert('RGBA'), t)
def forma(t, f): m = Image.new('L', t, 0); f(ImageDraw.Draw(m)); return m
def cola(im, tinta, m, x=0, y=0): c = Image.new('RGBA', im.size, (0, 0, 0, 0)); c.paste(tinta, (x, y), m); im.alpha_composite(c)
def placa(im, x0, y0, x1, y1, p, r=1.2, s=1):
    b = [round(v * K) for v in (x0, y0, x1, y1)]; t = (b[2] - b[0], b[3] - b[1]); g = grad(t, p)
    cola(im, escovado(g, s) if p is ACO else g, forma(t, lambda d: d.rounded_rectangle((0, 0, t[0] - 1, t[1] - 1), r * K, 255)), b[0], b[1])
def moldura(im, x0, y0, x1, y1, e, p, r=1.2):
    b = [round(v * K) for v in (x0, y0, x1, y1)]; t = (b[2] - b[0], b[3] - b[1]); k = round(e * K)
    def f(d): d.rounded_rectangle((0, 0, t[0] - 1, t[1] - 1), r * K, 255); d.rounded_rectangle((k, k, t[0] - 1 - k, t[1] - 1 - k), max(0, r - e) * K, 0)
    cola(im, grad(t, p), forma(t, f), b[0], b[1])
def losango(im, x, y, r, p=(('#ff8d99'), '#c4182c', '#5d0713')):
    d = ImageDraw.Draw(im); x, y, r = x * K, y * K, r * K; o = r * 1.45
    d.polygon([(x, y - o), (x + o, y), (x, y + o), (x - o, y)], cor('#6b4513') + (255,)); o = r * 1.25; d.polygon([(x, y - o), (x + o, y), (x, y + o), (x - o, y)], cor('#e8bd5e') + (255,))
    d.polygon([(x, y - r), (x, y), (x - r, y)], cor(p[0])); d.polygon([(x, y - r), (x + r, y), (x, y)], cor(p[1])); d.polygon([(x - r, y), (x, y), (x, y + r)], cor(p[1])); d.polygon([(x, y), (x + r, y), (x, y + r)], cor(p[2]))
# --- corações: rubi lapidado em engaste de ouro
def curva(esc, cx=4.5, cy=4.35):
    return [((cx + esc * 16 * math.sin(a) ** 3 / 16) * K, (cy - esc * (13 * math.cos(a) - 5 * math.cos(2 * a) - 2 * math.cos(3 * a) - math.cos(4 * a)) / 16) * K) for a in [i * math.tau / 200 for i in range(200)]]
def metade(im): m = im.copy(); m.paste((0, 0, 0, 0), (im.width // 2, 0, im.width, im.height)); return m
def gema(c, claro, esc, cruz=False):
    im = tela(9, 9); t = im.size; m = forma(t, lambda d: d.polygon(curva(3.15), 255)); cola(im, grad(t, [(0, claro), (.3, c), (.6, c), (1, esc)]), m)
    luz = tela(9, 9); d = ImageDraw.Draw(luz); d.polygon([(4.5 * K, 2.7 * K), (7.6 * K, 2.2 * K), (6 * K, 5 * K), (4.5 * K, 7.4 * K)], (0, 0, 0, 38)); d.polygon([(1.5 * K, 3.4 * K), (3 * K, 5 * K), (4.5 * K, 7.4 * K)], (0, 0, 0, 45)); d.ellipse((2.0 * K, 1.75 * K, 3.5 * K, 2.75 * K), (255, 255, 255, 205)); d.ellipse((5.9 * K, 1.9 * K, 6.8 * K, 2.5 * K), (255, 255, 255, 105))
    if cruz: d.rectangle((4.2 * K, 2.9 * K, 4.8 * K, 6 * K), cor('#ffeeb0') + (255,)); d.rectangle((3.3 * K, 3.8 * K, 5.7 * K, 4.4 * K), cor('#ffeeb0') + (255,))
    luz.putalpha(ImageChops.multiply(luz.getchannel('A'), m)); im.alpha_composite(luz); return fim(im)
def engaste(p, v):
    im = tela(9, 9); t = im.size; cola(im, Image.new('RGBA', t, (10, 8, 8, 255)), forma(t, lambda d: d.polygon(curva(4.25), 255))); cola(im, grad(t, p), forma(t, lambda d: d.polygon(curva(3.9), 255))); cola(im, grad(t, v), forma(t, lambda d: d.polygon(curva(3.2), 255))); return fim(im)
for hc in ('', '_hardcore'):
    salva(f'hud/heart/container{hc}', engaste(OURO, [(0, '#0b0708'), (1, '#2c1215')])); salva(f'hud/heart/container{hc}_blinking', engaste([(0, '#ffffff'), (1, '#ffd66b')], [(0, '#4a1a1f'), (1, '#6d262d')]))
for n, a, b, e in (('', '#cf1730', '#ff7b86', '#6a0615'), ('poisoned_', '#7ba318', '#d9f27e', '#3b520a'), ('withered_', '#3c3846', '#8f889d', '#15131b'), ('frozen_', '#4ba7e0', '#d9f4ff', '#1c5f92'), ('absorbing_', '#eab02a', '#fff3b8', '#8d5a0c')):
    for hc in ('', 'hardcore_'):
        for suf, g in (('', gema(a, b, e, bool(hc))), ('_blinking', gema(b, '#ffffff', a, bool(hc)))):
            salva(f'hud/heart/{n}{hc}full{suf}', g); salva(f'hud/heart/{n}{hc}half{suf}', metade(g))
# --- armadura: escudo de aço com cruz de ouro
def escudo(e, vazio=False):
    c = lambda q: [((4.5 + (x - 4.5) * q) * K, (4.5 + (y - 4.5) * q) * K) for x, y in [(.5, .7), (4.5, .1), (8.5, .7), (8.4, 4.2), (7.4, 6.6), (4.5, 8.9), (1.6, 6.6), (.6, 4.2)]]
    im = tela(9, 9); t = im.size; pol = lambda q: forma(t, lambda d: d.polygon(c(q), 255)); cola(im, Image.new('RGBA', t, (8, 9, 12, 255)), pol(1)); cola(im, grad(t, [(0, '#59606d'), (1, '#262a32')] if vazio else OURO), pol(.9)); cola(im, grad(t, FUNDO if vazio else [(0, '#f1f5fb'), (.4, '#a7b0be'), (1, '#4c5563')]), pol(.72))
    if not vazio:
        cz = lambda d: (d.rectangle((4.05 * K, 1.7 * K, 4.95 * K, 7.2 * K), 255), d.rectangle((2.1 * K, 3.3 * K, 6.9 * K, 4.2 * K), 255)); cola(im, grad(t, OURO), forma(t, cz))
    return fim(im)
cheio, vazio = escudo(1), escudo(1, True); salva('hud/armor_full', cheio); salva('hud/armor_empty', vazio); m = vazio.copy(); m.paste(cheio.crop((0, 0, 18, 36)), (0, 0)); salva('hud/armor_half', m)
# --- comida: pernil assado
def pernil(p, osso, borda, enche=True):
    im = tela(9, 9); t = im.size
    def f(g, d): d.ellipse([v * K for v in (2.9 - g, .8 - g, 8.0 + g, 5.9 + g)], 255); d.polygon([(v * K, w * K) for v, w in ((3.1 - g, 2.9 - g), (5.6 + g, 5.6 + g), (3 + g, 6.7 + g), (2.2 - g, 5.9 - g))], 255)
    def o(g, d): d.line([(2.9 * K, 6 * K), (1.5 * K, 7.4 * K)], 255, round((1.1 + 2 * g) * K)); [d.ellipse([v * K for v in (x - .75 - g, y - .75 - g, x + .75 + g, y + .75 + g)], 255) for x, y in ((1.0, 7.0), (1.9, 7.9))]
    if borda: cola(im, grad(t, borda), forma(t, lambda d: (f(.55, d), o(.45, d)))); cola(im, grad(t, FUNDO), forma(t, lambda d: (f(0, d), o(0, d))))
    if enche:
        cola(im, grad(t, [(0, '#fffaf0'), (1, osso)]), forma(t, lambda d: o(0, d))); mk = forma(t, lambda d: f(0, d)); cola(im, grad(t, p), mk); l = tela(9, 9); ImageDraw.Draw(l).ellipse([v * K for v in (4.1, 1.4, 6.2, 2.7)], (255, 236, 200, 170)); im.alpha_composite(l.filter(ImageFilter.GaussianBlur(K * .18)))
    return fim(im)
for suf, p, b in (('', [(0, '#eda75c'), (.35, '#bd6a28'), (.7, '#5e2b0c'), (1, '#5e2b0c')], OURO), ('_hunger', [(0, '#c6d47a'), (.35, '#7f8f33'), (.7, '#3d4714'), (1, '#3d4714')], [(0, '#b7c46d'), (1, '#4a5520')])):
    salva(f'hud/food_empty{suf}', pernil(p, '#cbbd9c', b, False)); c = pernil(p, '#cbbd9c', None); salva(f'hud/food_full{suf}', c); h = c.copy(); h.paste((0, 0, 0, 0), (0, 0, 18, 36)); salva(f'hud/food_half{suf}', h)
# --- barra de itens
def nicho(im, x, y): placa(im, x - .7, y - .7, x + 16.7, y + 16.7, [(0, '#08090c'), (.8, '#39404c'), (1, '#79839a')], 1.3); placa(im, x, y, x + 16, y + 16, FUNDO, .9)
h = tela(182, 22); placa(h, 0, 0, 182, 22, [(0, '#050608'), (1, '#050608')], 2.4); placa(h, .5, .5, 181.5, 21.5, ACO, 2.1, 5); moldura(h, 1.15, 1.15, 180.85, 20.85, .5, OURO, 1.7)
for i in range(9): nicho(h, 3 + 20 * i, 3)
for i in range(1, 9): losango(h, 1 + 20 * i, 11, .85, ('#fff6cf', '#e0b04e', '#7a5118'))
salva('hud/hotbar', h.resize((364, 44), Image.LANCZOS))
s = tela(24, 23); moldura(s, 0, 0, 24, 23, 2.7, [(0, '#050608'), (1, '#050608')], 2.6); moldura(s, .5, .5, 23.5, 22.5, 1.9, OURO, 2.2); moldura(s, 1.1, 1.1, 22.9, 21.9, .35, [(0, '#fffbe6'), (1, '#c98f35')], 1.8)
for x in (1.9, 22.1):
    for y in (1.9, 21.1): losango(s, x, y, 1.15)
salva('hud/hotbar_selection', fim(s))
for lado, x in (('left', 0), ('right', 7)):
    o = tela(29, 24); placa(o, x, 1, x + 22, 23, [(0, '#050608'), (1, '#050608')], 2.4); placa(o, x + .5, 1.5, x + 21.5, 22.5, ACO, 2.1, 9); moldura(o, x + 1.15, 2.15, x + 20.85, 21.85, .5, OURO, 1.7); nicho(o, x + 3, 4); salva(f'hud/hotbar_offhand_{lado}', fim(o))
# --- barras de experiência e de chefes
def barra(p=None):
    b = tela(182, 5); placa(b, 0, 0, 182, 5, [(0, '#050608'), (1, '#050608')], 1.6); placa(b, .3, .3, 181.7, 4.7, OURO, 1.4); placa(b, .8, .8, 181.2, 4.2, FUNDO, 1.1)
    if p: placa(b, .8, .8, 181.2, 4.2, p, 1.1); placa(b, 1.4, 1.05, 180.6, 1.75, [(0, '#ffffff'), (1, p[0][1])], .3)
    for i in range(1, 10): placa(b, 18.2 * i - .2, .5, 18.2 * i + .2, 4.5, OURO, 0)
    return fim(b)
salva('hud/experience_bar_background', barra()); salva('hud/experience_bar_progress', barra([(0, '#b8ff9a'), (.4, '#46b552'), (1, '#135a24')]))
for n, a, c, e in (('red', '#ff9a9a', '#cf1730', '#5d0713'), ('blue', '#a9d2ff', '#2f6fd0', '#12306a'), ('green', '#b8f5b0', '#2f9c47', '#0e4a1e'), ('yellow', '#fff3b8', '#e0a526', '#7d4f0b'), ('purple', '#e3b8ff', '#8437bd', '#3a1259'), ('pink', '#ffc9e6', '#d04f98', '#6b1d49'), ('white', '#ffffff', '#cfd3da', '#777d88')):
    salva(f'boss_bar/{n}_background', barra()); salva(f'boss_bar/{n}_progress', barra([(0, a), (.4, c), (1, e)]))
# --- botões dos menus
for suf, corpo, filete in (('', ACO, [(0, '#aab4c5'), (1, '#4a5260')]), ('_highlighted', [(0, '#a6b1c6'), (.1, '#6c7890'), (.5, '#434d60'), (1, '#252c39')], OURO), ('_disabled', [(0, '#3a3e46'), (1, '#1a1c21')], [(0, '#4b5059'), (1, '#2a2d33')])):
    b = tela(200, 20); placa(b, 0, 0, 200, 20, [(0, '#050608'), (1, '#050608')], 2.2); placa(b, .5, .5, 199.5, 19.5, corpo, 1.9); moldura(b, 1.3, 1.3, 198.7, 18.7, .5, filete, 1.5)
    if suf != '_disabled':
        for x in (3.6, 196.4): losango(b, x, 10, 1.0, ('#fff6cf', '#e0b04e', '#7a5118') if not suf else ('#ff8d99', '#c4182c', '#5d0713'))
    salva(f'widget/button{suf}', fim(b), {'type': 'nine_slice', 'width': 200, 'height': 20, 'border': 6})
if __name__ == '__main__':
    fs = sorted(R.rglob('*.png')); print(len(fs), 'texturas', sum(f.stat().st_size for f in fs) // 1024, 'KB'); assert Image.open(R / 'hud/hotbar.png').size == (364, 44)
    p = Image.new('RGBA', (1600, 520), '#6b8f5a')
    def hb(n, x, y, c=None): i = Image.open(R / f'{n}.png').convert('RGBA'); p.alpha_composite(i.crop((0, 0, c * E, i.height)) if c else i, (x * E, y * E))
    hb('hud/hotbar', 10, 95); hb('hud/hotbar_selection', 49, 94); hb('hud/hotbar_offhand_right', 195, 94); hb('hud/experience_bar_background', 10, 87); hb('hud/experience_bar_progress', 10, 87, 110)
    for i in range(10):
        hb('hud/heart/container', 10 + 8 * i, 76); i < 8 and hb('hud/heart/full' if i < 7 else 'hud/heart/half', 10 + 8 * i, 76); hb('hud/armor_full' if i < 5 else 'hud/armor_half' if i == 5 else 'hud/armor_empty', 10 + 8 * i, 65)
        hb('hud/food_empty', 111 + 8 * i, 76); i > 1 and hb('hud/food_full' if i > 2 else 'hud/food_half', 111 + 8 * i, 76)
    hb('boss_bar/red_background', 10, 10); hb('boss_bar/red_progress', 10, 10, 120); hb('widget/button_disabled', 197, 5); hb('widget/button', 197, 30); hb('widget/button_highlighted', 197, 55)
    if len(sys.argv) > 1: p.convert('RGB').save(sys.argv[1])
