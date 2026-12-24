"""Gera a arte e os dados de Eldravar: castelo, NPCs, ofertas, pesca e reinos. Tudo original."""
import json, shutil
from pathlib import Path
from PIL import Image

R = Path(__file__).resolve().parents[1] / 'resources'; NS = 'eldravar'
shutil.rmtree(R, ignore_errors=True)
def grava(p, t):
    p = R / p; p.parent.mkdir(parents=True, exist_ok=True); p.write_text(t if isinstance(t, str) else json.dumps(t, ensure_ascii=False, indent=1), encoding='utf-8', newline='\n')
def funcao(n, linhas): grava(f'data/{NS}/function/{n}.mcfunction', '\n'.join(linhas) + '\n')
snbt = lambda v: json.dumps(v, ensure_ascii=False)

# --- arte 16x16
def icone(nome, linhas, cores):
    im = Image.new('RGBA', (16, 16))
    for y, l in enumerate(linhas):
        for x, c in enumerate(l):
            if c != '.': im.putpixel((x, y), cores[c] + (255,))
    p = R / f'assets/{NS}/textures/item/{nome}.png'; p.parent.mkdir(parents=True, exist_ok=True); im.save(p)
    grava(f'assets/{NS}/models/item/{nome}.json', {'parent': 'minecraft:item/' + ('handheld' if nome.startswith('espada') else 'generated'), 'textures': {'layer0': f'{NS}:item/{nome}'}})
icone('coroa', ['................', '................', '.....aaaaaa.....', '...aabbbbbbaa...', '..abbccccccbba..', '..abcbbbbbbcba..', '.abcbdbddbdbcba.', '.abcbdddddddcba.', '.abcbdddddddcba.', '.abcbbbbbbbbcba.', '.abcbddddddbcba.', '..abcbbbbbbcba..', '..abbccccccbba..', '...aabbbbbbaa...', '.....aaaaaa.....', '................'],
      {'a': (104, 66, 16), 'b': (232, 180, 52), 'c': (255, 224, 120), 'd': (156, 100, 24)})
PEIXE = ['................', '................', '................', '......cc........', '.....cbbc....a..', '...aabbbbaa.ab..', '..abccccccbabb..', '.abebcccccbbbb..', '.abbbccccccbbb..', '..abddddddbabb..', '...aabbbbaa.ab..', '.....cbbc....a..', '......cc........', '................', '................', '................']
for n, (a, b, c, d, e) in {
    'carpa_real': ((110, 50, 14), (222, 122, 36), (250, 178, 74), (255, 226, 170), (20, 16, 16)),
    'enguia_da_bruma': ((34, 52, 60), (84, 126, 134), (136, 184, 188), (206, 230, 228), (240, 220, 90)),
    'lucio_de_prata': ((58, 66, 84), (142, 156, 178), (200, 212, 226), (240, 246, 252), (20, 22, 30)),
    'peixe_dragao': ((60, 14, 44), (152, 32, 60), (226, 78, 52), (255, 190, 80), (120, 255, 214))}.items():
    icone(n, PEIXE, dict(zip('abcde', (a, b, c, d, e))))
ESPADA = ['.............aaa', '............abca', '...........abcba', '..........abcba.', '.........abcba..', '........abcba...', '.......abcba....', '..gg..abcba.....', '..gfgabcba......', '...gfgcba.......', '...ggfga........', '....hggfg.......', '...hih.ggg......', '..hih...gg......', '.gfh............', '.gg.............']
LAMINA = {'a': (52, 60, 78), 'h': (58, 36, 22), 'i': (112, 74, 42)}
for n, b, c, f, g in (('norvendal', (150, 190, 232), (226, 242, 255), (96, 150, 230), (30, 62, 132)), ('solmar', (226, 206, 150), (255, 246, 210), (255, 208, 84), (150, 98, 20)), ('brasmonte', (206, 146, 138), (255, 220, 208), (238, 86, 58), (112, 22, 22))):
    icone('espada_' + n, ESPADA, LAMINA | {'b': b, 'c': c, 'f': f, 'g': g})

# --- comércio
COROA = f'{NS}:coroa'
def pilha(i, n=1, nome=None, cor='white', **comp):
    if nome: comp['minecraft:custom_name'] = {'text': nome, 'color': cor, 'italic': False}
    return {'id': i if ':' in i else 'minecraft:' + i, 'count': n} | ({'components': {k if ':' in k else 'minecraft:' + k: v for k, v in comp.items()}} if comp else {})
compra = lambda i, n, coroas: {'buy': pilha(i, n), 'sell': pilha(COROA, coroas)}
vende = lambda coroas, p: {'buy': pilha(COROA, coroas), 'sell': p}
REINOS = {'norvendal': ('Norvendal', 'blue', 'lapis', 'silence'), 'solmar': ('Solmar', 'gold', 'gold', 'dune'), 'brasmonte': ('Brasmonte', 'red', 'redstone', 'rib')}
PECAS = (('helmet', 'Elmo', 30), ('chestplate', 'Peitoral', 48), ('leggings', 'Calças', 42), ('boots', 'Botas', 26))
armaduras = [vende(c, pilha('iron_' + p, 1, f'{t} de {n}', cor, trim={'material': 'minecraft:' + mat, 'pattern': 'minecraft:' + pad})) for n, cor, mat, pad in REINOS.values() for p, t, c in PECAS]
NPCS = [  # id, nome, profissão, posição, giro, ofertas
    ('negociante', 'Alden, o Negociante', 'cartographer', (-9, 9), 180, [compra('wheat', 20, 3), compra('coal', 16, 3), compra('iron_ingot', 4, 4), compra('gold_ingot', 3, 6), compra('diamond', 1, 16), compra('emerald', 1, 8), compra('oak_log', 32, 3), compra('leather', 6, 3)]),
    ('espadeiro', 'Brunna, a Espadeira', 'weaponsmith', (-15, 9), 180, [vende(40, pilha('iron_sword', 1, f'Lâmina de {n}', cor, item_model=f'{NS}:espada_{k}', enchantments={'minecraft:sharpness': 2})) for k, (n, cor, *_) in REINOS.items()] + [vende(18, pilha('bow')), vende(4, pilha('arrow', 16)), vende(22, pilha('shield'))]),
    ('armeiro', 'Godric, o Armeiro', 'armorer', (-21, 9), 180, armaduras),
    ('pescador', 'Tomé, o Pescador', 'fisherman', (12, 17), 90, [vende(8, pilha('fishing_rod')), vende(45, pilha('fishing_rod', 1, 'Vara do Lago', 'aqua', enchantments={'minecraft:luck_of_the_sea': 2, 'minecraft:lure': 2})), compra('cod', 6, 3), compra('salmon', 5, 3), compra(f'{NS}:carpa_real', 1, 4), compra(f'{NS}:enguia_da_bruma', 1, 7), compra(f'{NS}:lucio_de_prata', 1, 14), compra(f'{NS}:peixe_dragao', 1, 60)]),
    ('taverneira', 'Mirela, a Taverneira', 'butcher', (9, 9), 180, [vende(2, pilha('bread', 4)), vende(4, pilha('cooked_beef', 4)), vende(6, pilha('farmersdelight:beef_stew')), vende(6, pilha('farmersdelight:shepherds_pie')), vende(3, pilha('farmersdelight:apple_cider'))]),
    ('cacador', 'Rurik, o Caçador', 'fletcher', (15, 9), 180, [compra('rotten_flesh', 16, 3), compra('bone', 12, 3), compra('string', 12, 3), compra('spider_eye', 6, 3), compra('gunpowder', 6, 4), compra('ender_pearl', 2, 6), compra('blaze_rod', 2, 9)]),
    ('domador', 'Ysolde, a Domadora', 'shepherd', (21, 9), 180, [vende(5, pilha('glow_berries', 5)), vende(35, pilha('saddle')), vende(6, pilha('lead')), vende(3, pilha('stick', 1, 'Vara de Comando', 'aqua'))]),
]
def npc(i, nome, prof, pos, giro, ofertas):
    dados = {'CustomName': {'text': nome, 'color': 'gold'}, 'CustomNameVisible': True, 'NoAI': True, 'Invulnerable': True, 'PersistenceRequired': True, 'Silent': True, 'Rotation': [float(giro), 0.0], 'Tags': ['eld_npc', 'eld_' + i],
             'VillagerData': {'profession': 'minecraft:' + prof, 'level': 5, 'type': 'minecraft:plains'}, 'Offers': {'Recipes': [o | {'maxUses': 9999999, 'rewardExp': False, 'priceMultiplier': 0.0} for o in ofertas]}}
    return f'summon minecraft:villager ~{pos[0]} ~1 ~{pos[1]} {snbt(dados)}'
funcao('npcs', ['kill @e[type=minecraft:villager,tag=eld_npc]'] + [npc(*n) for n in NPCS])

# --- castelo Pedralva: 61x61, chão em ~, portão para o sul (+z)
C = []
def f(x0, y0, z0, x1, y1, z1, b, modo=''): C.append(f'fill ~{x0} ~{y0} ~{z0} ~{x1} ~{y1} ~{z1} minecraft:{b}{" " + modo if modo else ""}')
for y in range(1, 37, 6): f(-34, y, -34, 34, y + 5, 34, 'air')
f(-34, -6, -34, 34, -1, 34, 'dirt'); f(-34, 0, -34, 34, 0, 34, 'grass_block')
f(-30, 0, -30, 30, 0, 30, 'stone_bricks'); f(-26, 0, -26, 26, 0, 26, 'cobblestone')
def ameias(x0, z0, x1, z1, y):
    for x in range(x0, x1 + 1):
        for z in range(z0, z1 + 1):
            if (x in (x0, x1) or z in (z0, z1)) and (x + z) % 2 == 0: f(x, y, z, x, y, z, 'stone_brick_wall')
for lado in ((-30, -30, 30, -28), (-30, 28, 30, 30), (-30, -30, -28, 30), (28, -30, 30, 30)):
    f(lado[0], 1, lado[1], lado[2], 9, lado[3], 'stone_bricks')
ameias(-30, -30, 30, 30, 10)
for cx in (-30, 30):
    for cz in (-30, 30):
        f(cx - 4, 0, cz - 4, cx + 4, 15, cz + 4, 'deepslate_bricks'); f(cx - 3, 1, cz - 3, cx + 3, 14, cz + 3, 'air'); f(cx - 4, 15, cz - 4, cx + 4, 15, cz + 4, 'spruce_planks'); ameias(cx - 4, cz - 4, cx + 4, cz + 4, 16)
        sx, sz = (1 if cx < 0 else -1), (1 if cz < 0 else -1)
        f(min(cx + 4 * sx, cx + 3 * sx), 1, cz + 2 * sz, max(cx + 4 * sx, cx + 3 * sx), 3, cz + 2 * sz, 'air')
        f(cx, 1, cz - 3, cx, 15, cz - 3, 'ladder[facing=south]'); f(cx, 17, cz, cx, 22, cz, 'spruce_fence'); f(cx + 1, 20, cz, cx + 3, 22, cz, 'blue_wool' if cz < 0 else 'yellow_wool' if cx < 0 else 'red_wool')
f(-3, 1, 28, 3, 6, 30, 'air'); f(-2, 7, 28, 2, 7, 30, 'air'); f(-4, 1, 31, -4, 8, 31, 'deepslate_bricks'); f(4, 1, 31, 4, 8, 31, 'deepslate_bricks'); f(-3, 6, 29, 3, 7, 29, 'iron_bars')
f(-2, 0, -10, 2, 0, 34, 'polished_andesite')
# torre de menagem com a sala do trono
f(-11, 0, -26, 11, 20, -8, 'deepslate_bricks'); f(-10, 1, -25, 10, 19, -9, 'air'); f(-10, 0, -25, 10, 0, -9, 'polished_deepslate'); f(-10, 11, -25, 10, 11, -9, 'dark_oak_planks'); f(-11, 20, -26, 11, 20, -8, 'dark_oak_planks'); ameias(-11, -26, 11, -8, 21)
f(-2, 1, -8, 2, 5, -8, 'air'); f(-1, 1, -22, 1, 1, -9, 'red_carpet'); f(-4, 1, -25, 4, 1, -23, 'polished_blackstone'); f(0, 2, -24, 0, 2, -24, 'dark_oak_stairs[facing=north]'); f(-1, 2, -24, -1, 3, -24, 'gold_block'); f(1, 2, -24, 1, 3, -24, 'gold_block')
for x, cor in ((-6, 'blue'), (0, 'yellow'), (6, 'red')): f(x - 1, 5, -25, x + 1, 9, -25, cor + '_wool')
for x in (-11, 11):
    for z in (-22, -17, -12): f(x, 4, z, x, 7, z, 'glass_pane'); f(x, 14, z, x, 16, z, 'glass_pane')
f(7, 1, -25, 7, 11, -25, 'ladder[facing=south]')
for x in (-6, 6):
    for z in (-20, -13): f(x, 10, z, x, 10, z, 'lantern[hanging=true]')
# torreões com telhado pontudo: cantos da torre de menagem e casa de guarda do portão
for x, z, base, topo in [(x, z, 1, 26) for x in (-11, 11) for z in (-26, -8)] + [(x, 29, 1, 14) for x in (-7, 7)]:
    f(x - 2, base, z - 2, x + 2, topo, z + 2, 'polished_deepslate')
    f(x - 3, topo, z - 3, x + 3, topo, z + 3, 'deepslate_bricks')
    for i in range(4): f(x - 3 + i, topo + 1 + 2 * i, z - 3 + i, x + 3 - i, topo + 2 + 2 * i, z + 3 - i, 'blue_terracotta')
# barracas do mercado
for (i, _, _, (x, z), _, _), cor in zip([n for n in NPCS if n[0] != 'pescador'], ('white', 'red', 'gray', 'orange', 'green', 'cyan')):
    for dx in (-2, 2):
        for dz in (-1, 2): f(x + dx, 1, z + dz, x + dx, 3, z + dz, 'spruce_fence')
    f(x - 2, 4, z - 1, x + 2, 4, z + 2, cor + '_wool'); f(x - 1, 1, z - 1, x + 1, 1, z - 1, 'spruce_slab[type=top]'); f(x, 3, z, x, 3, z, 'lantern[hanging=true]')
# lago de pesca
f(14, 0, 14, 25, 0, 25, 'mossy_cobblestone'); f(15, -5, 15, 24, -5, 24, 'gravel'); f(15, -4, 15, 24, 0, 24, 'water'); f(14, 0, 18, 18, 0, 19, 'spruce_planks')
for x in (-22, -8, 8, 22):
    for z in (3, 23): f(x, 1, z, x, 2, z, 'cobblestone_wall'); f(x, 3, z, x, 3, z, 'lantern')
funcao('castelo', C + [f'function {NS}:npcs', 'setworldspawn ~ ~1 ~24', 'tellraw @a {"text":"Pedralva, a capital de Eldravar, está de pé!","color":"gold"}'])
funcao('fundar', ['kill @e[type=minecraft:marker,tag=eld_centro]', 'forceload add ~-40 ~-40 ~40 ~40', 'summon minecraft:marker ~ ~ ~ {Tags:["eld_centro"]}', f'schedule function {NS}:erguer 5s', 'say Fundando Pedralva em 5 segundos'])
funcao('erguer', [f'execute as @e[type=minecraft:marker,tag=eld_centro,limit=1] at @s run function {NS}:castelo'])

# --- reinos
funcao('carregar', ['scoreboard objectives add reino trigger'] + [l for k, (n, cor, *_) in REINOS.items() for l in (f'team add {k} {snbt({"text": n})}', f'team modify {k} color {cor}', f'team modify {k} friendlyFire false')])
funcao('tique', [f'execute as @a[tag=!eld_visto] run function {NS}:chegada', 'scoreboard players enable @a[tag=!eld_jurado] reino'] + [f'execute as @a[tag=!eld_jurado] if score @s reino matches {i} run function {NS}:jurar_{k}' for i, k in enumerate(REINOS, 1)])
opcoes = [t for i, (n, cor, *_) in enumerate(REINOS.values(), 1) for t in ({'text': f'[{n}]', 'color': cor, 'bold': True, 'click_event': {'action': 'run_command', 'command': f'/trigger reino set {i}'}}, '  ')]
funcao('chegada', ['tag @s add eld_visto', f'give @s {COROA} 20', 'title @s subtitle {"text":"Reinos de Dragões","color":"aqua"}', 'title @s title {"text":"Eldravar","color":"gold"}',
                   'tellraw @s {"text":"Você chegou a Eldravar com 20 coroas. Escolha seu reino, é para sempre:","color":"yellow"}', 'tellraw @s ' + snbt(['', *opcoes])])
for k, (n, cor, *_) in REINOS.items():
    funcao('jurar_' + k, ['tag @s add eld_jurado', f'team join {k} @s', f'give @s {COROA} 10', 'tellraw @a ' + snbt(['', {'selector': '@s'}, {'text': f' jurou lealdade a {n}!', 'color': cor}])])
for q in ('load', 'tick'): grava(f'data/minecraft/tags/function/{q}.json', {'values': [f'{NS}:' + ('carregar' if q == 'load' else 'tique')]})

# --- pesca
item = lambda i, w, q=0: {'type': 'minecraft:item', 'name': f'{NS}:{i}', 'weight': w, 'quality': q}
tabela = lambda t, w, q: {'type': 'minecraft:loot_table', 'value': f'minecraft:gameplay/fishing/{t}', 'weight': w, 'quality': q}
grava('data/minecraft/loot_table/gameplay/fishing.json', {'type': 'minecraft:fishing', 'pools': [{'rolls': 1, 'entries': [tabela('fish', 52, -1), tabela('junk', 8, -2), tabela('treasure', 4, 2), item('carpa_real', 18), item('enguia_da_bruma', 10, 1), item('lucio_de_prata', 6, 1), item('peixe_dragao', 2, 1)]}]})
print(len(C), 'comandos no castelo;', len(NPCS), 'NPCs;', sum(len(n[5]) for n in NPCS), 'ofertas')
