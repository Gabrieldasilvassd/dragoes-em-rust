"""Gera a arte e os dados de Eldravar: castelo, NPCs, ofertas, pesca e reinos. Tudo original."""
import gzip, json, shutil, struct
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
    ('negociante', 'Alden, o Negociante', 'cartographer', (-12, -9, 83), 0, [compra('wheat', 20, 3), compra('coal', 16, 3), compra('iron_ingot', 4, 4), compra('gold_ingot', 3, 6), compra('diamond', 1, 16), compra('emerald', 1, 8), compra('oak_log', 32, 3), compra('leather', 6, 3)]),
    ('espadeiro', 'Brunna, a Espadeira', 'weaponsmith', (-30, -9, 103), 0, [vende(40, pilha('iron_sword', 1, f'Lâmina de {n}', cor, item_model=f'{NS}:espada_{k}', enchantments={'minecraft:sharpness': 2})) for k, (n, cor, *_) in REINOS.items()] + [vende(18, pilha('bow')), vende(4, pilha('arrow', 16)), vende(22, pilha('shield'))]),
    ('armeiro', 'Godric, o Armeiro', 'armorer', (-26, -9, 104), 0, armaduras),
    ('pescador', 'Tomé, o Pescador', 'fisherman', (3, -10, 168), 0, [vende(8, pilha('fishing_rod')), vende(45, pilha('fishing_rod', 1, 'Vara do Lago', 'aqua', enchantments={'minecraft:luck_of_the_sea': 2, 'minecraft:lure': 2})), compra('cod', 6, 3), compra('salmon', 5, 3), compra(f'{NS}:carpa_real', 1, 4), compra(f'{NS}:enguia_da_bruma', 1, 7), compra(f'{NS}:lucio_de_prata', 1, 14), compra(f'{NS}:peixe_dragao', 1, 60)]),
    ('taverneira', 'Mirela, a Taverneira', 'butcher', (-20, -9, 78), 90, [vende(2, pilha('bread', 4)), vende(4, pilha('cooked_beef', 4)), vende(6, pilha('farmersdelight:beef_stew')), vende(6, pilha('farmersdelight:shepherds_pie')), vende(3, pilha('farmersdelight:apple_cider'))]),
    ('cacador', 'Rurik, o Caçador', 'fletcher', (11, -9, 83), 0, [compra('rotten_flesh', 16, 3), compra('bone', 12, 3), compra('string', 12, 3), compra('spider_eye', 6, 3), compra('gunpowder', 6, 4), compra('ender_pearl', 2, 6), compra('blaze_rod', 2, 9)]),
    ('domador', 'Ysolde, a Domadora', 'shepherd', (11, -9, 100), 0, [vende(5, pilha('glow_berries', 5)), vende(35, pilha('saddle')), vende(6, pilha('lead')), vende(3, pilha('stick', 1, 'Vara de Comando', 'aqua'))]),
]
def npc(i, nome, prof, pos, giro, ofertas):
    dados = {'CustomName': {'text': nome, 'color': 'gold'}, 'CustomNameVisible': True, 'NoAI': True, 'Invulnerable': True, 'PersistenceRequired': True, 'Silent': True, 'Rotation': [float(giro), 0.0], 'Tags': ['eld_npc', 'eld_' + i],
             'VillagerData': {'profession': 'minecraft:' + prof, 'level': 5, 'type': 'minecraft:plains'}, 'Offers': {'Recipes': [o | {'maxUses': 9999999, 'rewardExp': False, 'priceMultiplier': 0.0} for o in ofertas]}}
    return f'summon minecraft:villager ~{pos[0]} ~{pos[1]} ~{pos[2]} {snbt(dados)}'
funcao('npcs', ['kill @e[type=minecraft:villager,tag=eld_npc]'] + [npc(*n) for n in NPCS])

# --- o reino: arte/reino.py desenha; aqui o desenho vira pedaços de 32x32 que o servidor coloca aos poucos
def ler_nbt(d):
    i = 0
    def pega(f):
        nonlocal i
        v = struct.unpack_from('>' + f, d, i); i += struct.calcsize('>' + f); return v[0]
    def texto():
        nonlocal i
        n = pega('H'); i += n; return d[i - n:i].decode()
    def valor(t):
        nonlocal i
        if t == 7: n = pega('i'); i += n; return d[i - n:i]
        if t == 8: return texto()
        if t == 9: k = pega('b'); return [valor(k) for _ in range(pega('i'))]
        if t == 10:
            c = {}
            while k := pega('b'): n = texto(); c[n] = valor(k)
            return c
        if t in (11, 12): return [pega('i' if t == 11 else 'q') for _ in range(pega('i'))]
        return pega('?bhiqfd'[t])
    t = pega('b'); texto(); return valor(t)
A = Path(__file__).resolve().parent
S = ler_nbt(gzip.decompress((A / 'reino.schem').read_bytes())); S = S.get('Schematic', S)
META = json.loads((A / 'reino.json').read_text(encoding='utf-8')); OX, OY, OZ = META['origem']
LX, LY, LZ = S['Width'], S['Height'], S['Length']
G = S.get('Blocks') or {'Palette': S['Palette'], 'Data': S['BlockData']}
NOMES = {v: k for k, v in G['Palette'].items()}; MAR = -13
blocos, n, giro = [], 0, 0
for c in G['Data']:
    n |= (c & 127) << giro; giro += 7
    if c < 128: blocos.append(n); n = giro = 0
assert len(blocos) == LX * LY * LZ
def nome(t): b = t.encode(); return struct.pack('>H', len(b)) + b
def pedaco(x0, z0):
    pal, lista, prova = {}, [], None
    for y in range(LY):
        for z in range(z0, min(z0 + 32, LZ)):
            for x in range(x0, min(x0 + 32, LX)):
                b = blocos[x + z * LX + y * LX * LZ]
                vazio = NOMES[b] == 'minecraft:air'
                # Ar só onde o mar entraria; acima dele a área já foi limpa.
                if vazio and (y + OY > MAR or (x + OX) ** 2 + (z + OZ - 50) ** 2 > 146 ** 2): continue
                base = NOMES[b].partition('[')[0]
                if prova is None or any(t in base for t in ('stone', 'planks', 'brick', 'andesite', 'grass_block', 'concrete', 'tuff', 'terracotta')) and 'wall' not in base: prova = (x + OX, y + OY, z + OZ, base)
                lista.append(b'\x09\0\x03pos\x03\0\0\0\x03' + struct.pack('>iii', x - x0, y, z - z0) + b'\x03\0\x05state' + struct.pack('>i', pal.setdefault(b, len(pal))) + b'\0')
    if not lista: return None, None
    paleta = b''
    for b in pal:
        base, _, props = NOMES[b].partition('[')
        paleta += b'\x08\0\x04Name' + nome(base)
        if props: paleta += b'\x0a\0\x0aProperties' + b''.join(b'\x08' + nome(k) + nome(v) for k, v in (q.split('=') for q in props[:-1].split(','))) + b'\0'
        paleta += b'\0'
    return prova, gzip.compress(b'\x0a\0\0\x03\0\x0bDataVersion' + struct.pack('>i', S['DataVersion']) + b'\x09\0\x04size\x03\0\0\0\x03' + struct.pack('>iii', 32, LY, 32)
        + b'\x09\0\x08entities\x0a\0\0\0\0\x09\0\x07palette\x0a' + struct.pack('>i', len(pal)) + paleta + b'\x09\0\x06blocks\x0a' + struct.pack('>i', len(lista)) + b''.join(lista) + b'\0', mtime=0)
CENTRO = 'execute at @e[type=minecraft:marker,tag=eld_centro,limit=1]'
pedacos = []
for z0 in range(0, LZ, 32):
    for x0 in range(0, LX, 32):
        prova, p = pedaco(x0, z0)
        if p is None: continue
        k, x, z = len(pedacos), x0 + OX, z0 + OZ; pedacos.append(k)
        # O `place template` do servidor só procura no espaço `minecraft`.
        arq = R / f'data/minecraft/structure/eldravar/{k}.nbt'; arq.parent.mkdir(parents=True, exist_ok=True); arq.write_bytes(p)
        limpar = [f'fill ~{x} ~{y} ~{z} ~{x + 31} ~{y + 31} ~{z + 31} minecraft:air' for y in (MAR + 1, MAR + 33, MAR + 65)]
        # Pilar até o fundo do mar, para a ilha não ficar suspensa.
        if max(abs(x + 16), abs(z + 16 - 50)) < 110: limpar.append(f'fill ~{x} ~{OY - 26} ~{z} ~{x + 31} ~{OY - 1} ~{z + 31} minecraft:stone replace minecraft:water')
        funcao(f'reino/{k}', limpar + [f'place template minecraft:eldravar/{k} ~{x} ~{OY} ~{z}', f'execute if block ~{prova[0]} ~{prova[1]} ~{prova[2]} {prova[3]} run scoreboard players add #pedacos eld 1'])
        # Terreno ainda carregando: tenta de novo em um segundo, sem pular o pedaço.
        carregado = f'positioned ~{x} ~ ~{z} if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~{-x} ~ ~{-z}'
        funcao(f'tentar/{k}', [f'scoreboard players set #ok eld 0', f'{CENTRO} {carregado} run scoreboard players set #ok eld 1',
            f'execute if score #ok eld matches 1 {CENTRO[8:]} run function {NS}:reino/{k}', f'execute if score #ok eld matches 0 run schedule function {NS}:tentar/{k} 1s'])
total = len(pedacos)
# O `tentar` exige os 32x32 inteiros de cada pedaço, então a área passa da borda do reino.
quadras = [f'~{a} ~{b} ~{c} ~{d}' for a, c in ((-150, 12), (13, 175)) for b, d in ((-100, 62), (63, 225))]
# Sem jogador perto o centro ainda não está carregado, e um marcador criado ali se perderia.
funcao('fundar', [f'forceload add {q}' for q in quadras] + ['execute unless loaded ~ ~ ~ run say Carregando o terreno. Repita o comando em 20 segundos.', f'execute if loaded ~ ~ ~ run function {NS}:erguer'])
funcao('erguer', ['kill @e[type=minecraft:marker,tag=eld_centro]', 'scoreboard players set #pedacos eld 0']
    # O mar fica em y=62: a altura do reino é fixa, só importa onde a pessoa está.
    + ['execute align xyz positioned ~0.5 ~ ~0.5 run summon minecraft:marker ~ 75 ~ {Tags:["eld_centro"]}', 'say Erguendo o reino de Eldravar. Leva cerca de um minuto.']
    + [f'schedule function {NS}:tentar/{k} {100 + 6 * k}t' for k in pedacos] + [f'schedule function {NS}:conferir {100 + 6 * total}t'])
funcao('conferir', [f'execute if score #pedacos eld matches ..{total - 1} run schedule function {NS}:conferir 1s', f'execute if score #pedacos eld matches {total}.. {CENTRO[8:]} run function {NS}:inaugurar'])
def letreiro(x, y, z, t): return f'summon minecraft:text_display ~{x} ~{y} ~{z} ' + snbt({'Tags': ['eld_texto'], 'billboard': 'center', 'text': {'text': t, 'color': 'gold', 'bold': True}})
WARPS = {'spawn': (0, -9, 104, 180), 'castelo': (0, 1, 21, 180), 'porto': (0, -9, 157, 0), 'arena': (57, -9, 66, -90), 'ninho': (-88, 35, 30, 180), 'mago': (66, -9, 119, 0)}
funcao('inaugurar', ['kill @e[tag=eld_texto]', 'kill @e[type=minecraft:marker,tag=eld_botao]', 'ponto limpar', 'terreno proteger 10', 'execute positioned ~82 ~ ~66 run terreno arena 2']
    + [f'execute positioned ~{x} ~{y} ~{z} run ponto {a}' for x, y, z, a, *_ in META['pontos']]
    + [f'summon minecraft:marker ~{x} ~{y} ~{z} {{Tags:["eld_botao","eld_b_{n}"]}}' for x, y, z, n, *_ in META['botoes']]
    + ['summon minecraft:marker ~82 ~-9 ~66 {Tags:["eld_botao","eld_arena"]}']
    + [letreiro(x, y + 1.6, z, t) for x, y, z, _, _, t in META['pontos'] + META['botoes'] if t]
    + [f'execute positioned ~{x} ~{y} ~{z} rotated {g} 0 run marcarwarp {n}' for n, (x, y, z, g) in WARPS.items()]
    + [f'function {NS}:npcs', 'setworldspawn ~ ~-9 ~104'] + [f'forceload remove {q}' for q in quadras]
    + ['tellraw @a {"text":"O reino de Eldravar está de pé! Use /spawn para chegar.","color":"gold"}'])

# --- eventos: botões de verdade, lidos a cada tique
def botao(n, f, cond='', espera=30):
    return [f'execute unless score #t_{n} eld matches 1.. as @e[type=minecraft:marker,tag=eld_b_{n}] at @s if block ~ ~ ~ {cond} run function {NS}:{f}', f'execute if score #t_{n} eld matches 1.. run scoreboard players remove #t_{n} eld 1']
trava = lambda n, t: f'scoreboard players set #t_{n} eld {t}'
aviso = lambda r, t, cor='yellow': f'tellraw @a[distance=..{r}] ' + snbt({'text': t, 'color': cor})
som = lambda s, r=40: f'playsound minecraft:{s} master @a[distance=..{r}] ~ ~ ~ 2 1'
ARENA = 'execute at @e[type=minecraft:marker,tag=eld_arena,limit=1]'
funcao('interagir', botao('arena', 'arena_chamar', 'minecraft:stone_button[powered=true]') + botao('altar', 'altar', 'minecraft:polished_blackstone_button[powered=true]') + botao('fogos', 'fogos', 'minecraft:stone_button[powered=true]')
    + botao('portao', 'portao_fechar', 'minecraft:stone_button[powered=true]') + botao('alvo', 'alvo_mosca', 'minecraft:target[power=15]')
    + ['execute if score #descanso eld matches 1.. run scoreboard players remove #descanso eld 1', f'execute if score #onda eld matches 1.. {ARENA[8:]} run function {NS}:arena_tique'])
funcao('alvo_mosca', [trava('alvo', 25), aviso(40, 'Na mosca!', 'green'), som('entity.player.levelup')])
funcao('fogos', [trava('fogos', 200)] + ['summon minecraft:firework_rocket ~%d ~2 ~%d ' % (x, z) + '{LifeTime:%d,FireworksItem:{id:"minecraft:firework_rocket",count:1,components:{"minecraft:fireworks":{flight_duration:2,explosions:[{shape:"large_ball",colors:[I;%d],has_trail:true}]}}}}' % (25 + 4 * i, cor) for i, (x, z, cor) in enumerate(((0, 0, 3381759), (4, 2, 16766720), (-4, 2, 16777215), (2, -4, 10040319), (-3, -3, 3381759)))])
funcao('portao_fechar', [trava('portao', 340), f'{CENTRO} run fill ~-2 ~1 ~32 ~2 ~4 ~32 minecraft:iron_bars', aviso(40, 'O portão desceu. Ele sobe em 15 segundos.'), som('block.chain.place'), f'schedule function {NS}:portao_abrir 15s'])
funcao('portao_abrir', [f'{CENTRO} run fill ~-2 ~1 ~32 ~2 ~4 ~32 minecraft:air replace minecraft:iron_bars'])
funcao('altar', [trava('altar', 12000), 'effect give @a[distance=..14] minecraft:resistance 120 0', 'effect give @a[distance=..14] minecraft:slow_falling 60 0', 'particle minecraft:electric_spark ~ ~2 ~ 3 2 3 0.2 200', som('entity.lightning_bolt.thunder', 120),
    'title @a[distance=..60] title {"text":"A tempestade responde","color":"aqua"}', f'execute unless entity @e[type=trovaal:trovaal,distance=..80] positioned ~ ~3 ~-6 run trovaal criar aqui', aviso(60, 'Um Trovaal ouviu o chamado. Ofereça bagas luminosas para conquistar a confiança dele.', 'aqua')])
# arena: três ondas, prêmio para quem ficou de pé
funcao('arena_chamar', [trava('arena', 30), f'execute if score #onda eld matches 1.. run tellraw @a[distance=..30] {{"text":"O desafio já começou!","color":"red"}}', 'execute unless score #onda eld matches 1.. if score #descanso eld matches 1.. run tellraw @a[distance=..30] {"text":"A arena está sendo limpa. Volte em alguns minutos.","color":"gray"}',
    f'execute unless score #onda eld matches 1.. unless score #descanso eld matches 1.. {ARENA[8:]} run function {NS}:arena_onda1'])
capa = 'equipment:{head:{id:"minecraft:iron_helmet",count:1}%s}'
ONDAS = [[('husk', '')] * 5, [('husk', '')] * 3 + [('stray', ',mainhand:{id:"minecraft:bow",count:1}')] * 3, [('vindicator', ',mainhand:{id:"minecraft:iron_axe",count:1}')] * 2 + [('husk', '')] * 4 + [('stray', ',mainhand:{id:"minecraft:bow",count:1}')] * 2]
VAGAS = [(8, 0), (-8, 0), (0, -8), (6, -6), (-6, -6), (6, 6), (-6, 6), (0, 8)]
for i, onda in enumerate(ONDAS, 1):
    funcao(f'arena_onda{i}', [f'scoreboard players set #onda eld {i}', 'scoreboard players set #espera eld 40'] + [f'summon minecraft:{m} ~{x} ~ ~{z} {{Tags:["eld_onda"],PersistenceRequired:true,{capa % mao}}}' for (m, mao), (x, z) in zip(onda, VAGAS)]
        + [f'bossbar add {NS}:arena "Arena"', f'bossbar set {NS}:arena name {{"text":"Desafio da Arena: onda {i} de 3","color":"red"}}', f'bossbar set {NS}:arena color red', f'bossbar set {NS}:arena max {len(onda)}', f'bossbar set {NS}:arena value {len(onda)}', f'bossbar set {NS}:arena players @a[distance=..40]',
           f'title @a[distance=..40] title {{"text":"Onda {i}","color":"red"}}', som('event.raid.horn', 60)])
# Este servidor não tem `execute store`: a conta é feita somando um por inimigo vivo.
funcao('arena_tique', ['execute if score #espera eld matches 1.. run scoreboard players remove #espera eld 1', 'scoreboard players set #vivos eld 0', 'execute as @e[tag=eld_onda,distance=..60] run scoreboard players add #vivos eld 1']
    + [f'execute if score #espera eld matches ..0 if score #vivos eld matches {n} run bossbar set {NS}:arena value {n}' for n in range(len(max(ONDAS, key=len)) + 1)]
    + [f'execute unless entity @a[distance=..26] run function {NS}:arena_derrota', f'execute if score #onda eld matches 1.. if score #espera eld matches ..0 if score #vivos eld matches 0 run function {NS}:arena_proxima'])
funcao('arena_proxima', ['scoreboard players add #onda eld 1', f'execute if score #onda eld matches 2 run function {NS}:arena_onda2', f'execute if score #onda eld matches 3 run function {NS}:arena_onda3', f'execute if score #onda eld matches 4 run function {NS}:arena_vitoria'])
funcao('arena_vitoria', [f'give @a[distance=..26] {COROA} 15', 'title @a[distance=..40] title {"text":"Vitória!","color":"gold"}', aviso(40, 'Os campeões da arena receberam 15 coroas.', 'gold'), som('ui.toast.challenge_complete'), 'scoreboard players set #descanso eld 6000', f'function {NS}:arena_fim'])
funcao('arena_derrota', ['kill @e[tag=eld_onda]', 'tellraw @a {"text":"A arena venceu desta vez.","color":"gray"}', 'scoreboard players set #descanso eld 400', f'function {NS}:arena_fim'])
funcao('arena_fim', ['scoreboard players set #onda eld 0', f'bossbar remove {NS}:arena'])

# --- reinos
funcao('carregar', ['scoreboard objectives add reino trigger', 'scoreboard objectives add eld dummy'] + [l for k, (n, cor, *_) in REINOS.items() for l in (f'team add {k} {snbt({"text": n})}', f'team modify {k} color {cor}', f'team modify {k} friendlyFire false')])
funcao('tique', [f'function {NS}:interagir', f'execute as @a[tag=!eld_visto] run function {NS}:chegada', 'scoreboard players enable @a[tag=!eld_jurado] reino'] + [f'execute as @a[tag=!eld_jurado] if score @s reino matches {i} run function {NS}:jurar_{k}' for i, k in enumerate(REINOS, 1)])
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
print(total, 'pedaços do reino;', len(META['pontos']), 'pontos;', len(META['botoes']), 'botões;', len(NPCS), 'NPCs;', sum(len(n[5]) for n in NPCS), 'ofertas')
