"""Ferramentas dos geradores: gravação de dados, comércio, NPCs e a ilha que o servidor ergue aos poucos."""
import gzip, json, struct
from pathlib import Path

R = Path(__file__).resolve().parents[1] / 'resources'; NS = 'eldravar'
def grava(p, t):
    p = R / p; p.parent.mkdir(parents=True, exist_ok=True); p.write_text(t if isinstance(t, str) else json.dumps(t, ensure_ascii=False, indent=1), encoding='utf-8', newline='\n')
def funcao(n, linhas): grava(f'data/{NS}/function/{n}.mcfunction', '\n'.join(linhas) + '\n')
snbt = lambda v: json.dumps(v, ensure_ascii=False)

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
def npc(i, nome, prof, pos, giro, ofertas, bioma='plains', visivel=True, **mais):
    dados = {'CustomName': {'text': nome, 'color': 'gold'}, 'CustomNameVisible': visivel, 'NoAI': True, 'Invulnerable': True, 'PersistenceRequired': True, 'Silent': True, 'Rotation': [float(giro), 0.0], 'Tags': ['eld_npc', 'eld_' + i],
             'VillagerData': {'profession': 'minecraft:' + prof, 'level': 5, 'type': 'minecraft:' + bioma}, 'Offers': {'Recipes': [o | {'maxUses': 9999999, 'rewardExp': False, 'priceMultiplier': 0.0} for o in ofertas]}} | mais
    return f'summon minecraft:villager ~{pos[0]} ~{pos[1]} ~{pos[2]} {snbt(dados)}'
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
MAR = -13
def nome(t): b = t.encode(); return struct.pack('>H', len(b)) + b
def letreiro(x, y, z, t, cor='gold'): return f'summon minecraft:text_display ~{x} ~{y} ~{z} ' + snbt({'Tags': ['eld_texto'], 'billboard': 'center', 'text': {'text': t, 'color': cor, 'bold': True}})
PERTO = 'distance=..260'
def ilha(arquivo, titulo, meio, raio, inaugurar, chave='', ceu=None, alto=0):
    """Parte o desenho em pedaços de 32x32 e escreve as funções que o erguem. `meio` e `raio` são do círculo da ilha; `inaugurar` recebe o total e devolve os comandos finais.
    `ceu` é a altura do chão de uma ilha voadora: sem mar em volta nem pilar embaixo. `alto` é até onde limpar o morro que houver no círculo; sem ele, limpa o quadrado."""
    A = Path(__file__).resolve().parent; pasta = chave + '/' if chave else ''; suf = '_' + chave if chave else ''
    S = ler_nbt(gzip.decompress((A / f'{arquivo}.schem').read_bytes())); S = S.get('Schematic', S)
    META = json.loads((A / f'{arquivo}.json').read_text(encoding='utf-8')); OX, OY, OZ = META['origem']
    LX, LY, LZ = S['Width'], S['Height'], S['Length']; G = S.get('Blocks') or {'Palette': S['Palette'], 'Data': S['BlockData']}
    NOMES = {v: k for k, v in G['Palette'].items()}; AR = next(k for k, v in NOMES.items() if v == 'minecraft:air')
    blocos, n, giro = [], 0, 0
    for c in G['Data']:
        n |= (c & 127) << giro; giro += 7
        if c < 128: blocos.append(n); n = giro = 0
    assert len(blocos) == LX * LY * LZ
    META['em'] = lambda x, y, z: NOMES[blocos[(x - OX) + (z - OZ) * LX + (y - OY) * LX * LZ]].partition('[')[0].removeprefix('minecraft:')
    solido = {b: any(t in v for t in ('stone', 'planks', 'brick', 'andesite', 'grass_block', 'concrete', 'tuff', 'terracotta')) and 'wall' not in v for b, v in ((b, v.partition('[')[0]) for b, v in NOMES.items())}
    def pedaco(x0, z0):
        pal, lista, prova, x1 = {}, [], None, min(x0 + 32, LX)
        for y in range(LY):
            seco = y + OY > MAR
            for z in range(z0, min(z0 + 32, LZ)):
                i = z * LX + y * LX * LZ; linha = blocos[i + x0:i + x1]
                if (seco or ceu) and linha.count(AR) == len(linha): continue
                for x, b in enumerate(linha, x0):
                    # Ar só onde o mar entraria; acima dele a área já foi limpa.
                    if b == AR and (ceu or seco or (x + OX - meio[0]) ** 2 + (z + OZ - meio[1]) ** 2 > raio ** 2): continue
                    if prova is None or solido[b]: prova = (x + OX, y + OY, z + OZ, NOMES[b].partition('[')[0])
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
    CENTRO = f'execute at @e[type=minecraft:marker,tag=eld_centro{suf},limit=1]'; CONTA = f'#pedacos{suf} eld'; OK = f'#ok{suf} eld'
    pedacos = []; passo = 20 if alto else 6
    for z0 in range(0, LZ, 32):
        for x0 in range(0, LX, 32):
            prova, p = pedaco(x0, z0)
            if p is None: continue
            k, x, z = len(pedacos), x0 + OX, z0 + OZ; pedacos.append(k)
            # O `place template` do servidor só procura no espaço `minecraft`.
            arq = R / f'data/minecraft/structure/eldravar/{pasta}{k}.nbt'; arq.parent.mkdir(parents=True, exist_ok=True); arq.write_bytes(p)
            limpar = [f'fill ~{x} ~{y} ~{z} ~{x + 31} ~{y + 31} ~{z + 31} minecraft:air' for y in (range(OY, OY + LY, 32) if ceu else (MAR + 1, MAR + 33, MAR + 65))]
            if alto:
                dentro = [(zz, [xx for xx in range(x, x + 32) if (xx - meio[0]) ** 2 + (zz - meio[1]) ** 2 <= raio ** 2]) for zz in range(z, z + 32)]
                cheio = all(len(f) == 32 for _, f in dentro)
                limpar = [f'fill ~{x} ~{y} ~{z} ~{x + 31} ~{min(y + 31, alto)} ~{z + 31} minecraft:air' for y in range(MAR + 1, alto + 1, 32)] if cheio else [f'fill ~{f[0]} ~{MAR + 1} ~{zz} ~{f[-1]} ~{alto} ~{zz} minecraft:air' for zz, f in dentro if f]
            # Pilar até o fundo do mar, para a ilha não ficar suspensa.
            if not ceu and max(abs(x + 16 - meio[0]), abs(z + 16 - meio[1])) < raio * .75: limpar.append(f'fill ~{x} ~{OY - 26} ~{z} ~{x + 31} ~{OY - 1} ~{z + 31} minecraft:stone replace minecraft:water')
            funcao(f'{pasta}reino/{k}', limpar + [f'place template minecraft:eldravar/{pasta}{k} ~{x} ~{OY} ~{z}', f'execute if block ~{prova[0]} ~{prova[1]} ~{prova[2]} {prova[3]} run scoreboard players add {CONTA} 1'])
            # Terreno ainda carregando: tenta de novo em um segundo, sem pular o pedaço.
            carregado = f'positioned ~{x} ~ ~{z} if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~{-x} ~ ~{-z}'
            funcao(f'{pasta}tentar/{k}', [f'scoreboard players set {OK} 0', f'{CENTRO} {carregado} run scoreboard players set {OK} 1',
                f'execute if score {OK} matches 1 {CENTRO[8:]} run function {NS}:{pasta}reino/{k}', f'execute if score {OK} matches 0 run schedule function {NS}:{pasta}tentar/{k} 1s'])
    total = len(pedacos)
    # O `tentar` exige os 32x32 inteiros de cada pedaço, então a área passa da borda do reino.
    fx, fz = OX + (LX + 31) // 32 * 32, OZ + (LZ + 31) // 32 * 32; mx, mz = (OX + fx) // 2, (OZ + fz) // 2
    quadras = [f'~{a} ~{b} ~{c} ~{d}' for a, c in ((OX, mx), (mx + 1, fx)) for b, d in ((OZ, mz), (mz + 1, fz))]
    # Sem jogador perto o centro ainda não está carregado, e um marcador criado ali se perderia.
    funcao('fundar' + suf, [f'forceload add {q}' for q in quadras] + ['execute unless loaded ~ ~ ~ run say Carregando o terreno. Repita o comando em 20 segundos.', f'execute if loaded ~ ~ ~ run function {NS}:{pasta}erguer'])
    funcao(pasta + 'erguer', [f'kill @e[type=minecraft:marker,tag=eld_centro{suf}]', f'scoreboard players set {CONTA} 0']
        # O mar fica em y=62: a altura do reino é fixa, só importa onde a pessoa está.
        + ['execute align xyz positioned ~0.5 ~ ~0.5 run summon minecraft:marker ~ %d ~ {Tags:["eld_centro%s"]}' % (ceu or 75, suf), f'say Erguendo {titulo}. Leva cerca de um minuto.']
        + [f'schedule function {NS}:{pasta}tentar/{k} {100 + passo * k}t' for k in pedacos] + [f'schedule function {NS}:{pasta}conferir {100 + passo * total}t'])
    funcao(pasta + 'conferir', [f'execute if score {CONTA} matches ..{total - 1} run schedule function {NS}:{pasta}conferir 1s', f'execute if score {CONTA} matches {total}.. {CENTRO[8:]} run function {NS}:{pasta}inaugurar'])
    funcao(pasta + 'inaugurar', inaugurar(META) + [f'forceload remove {q}' for q in quadras])
    return total, META, CENTRO
