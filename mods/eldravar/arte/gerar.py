"""Gera a arte e os dados de Eldravar: castelo, NPCs, ofertas, pesca e reinos. Tudo original."""
import shutil
from PIL import Image
from base import *
# assets/minecraft é a HUD, que sai do hud.py: não apagar.
for velho in [*R.glob('data'), *R.glob('assets/eldravar')]: shutil.rmtree(velho, ignore_errors=True)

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

# materiais da evolução
CASCA = ['................', '.....aaaa.......', '....abbbba......', '...abccbbba.....', '..abcbbbcbba....', '..abbbabbcbba...', '.abcbbabbbcba...', '.abbbcabbabbba..', '..abbbbacabcba..', '..abcbbbabbbba..', '...abbcbabbcba..', '....abbbbacba...', '.....abcbbba....', '......aabba.....', '........aa......', '................']
OSSO = ['................', '..........aa....', '.........abba...', '.........abcba..', '..........bccba.', '.........abcbba.', '........abcbaa..', '.......abcba....', '......abcba.....', '.....abdba......', '..aaabcba.......', '.abbbcba........', '.abccba.........', '..abcba.........', '...abba.........', '....aa..........']
BRASA = ['................', '.......a........', '......aba.......', '......abba......', '.....abcba......', '....abccba.a....', '...abccdcbaba...', '...abcddcbbba...', '..abccddccbba...', '..abcdddddcba...', '..abcddeddcba...', '..abbcdeedcba...', '...abccddcba....', '....abbccba.....', '.....aaaaa......', '................']
CORACAO = ['................', '................', '...aaa...aaa....', '..abbba.abbba...', '.abccbbabbbbba..', '.abcdbbbbbbbba..', '.abcbbbbdbbbba..', '.abbbbbdedbbba..', '..abbbbbdbbba...', '...abbbbbbba....', '....abbbbba.....', '.....abbba......', '......aba.......', '.......a........', '................', '................']
icone('casca_ancestral', CASCA, dict(zip('abc', ((44, 28, 18), (104, 72, 44), (126, 160, 74)))))
icone('osso_maldito', OSSO, dict(zip('abcd', ((58, 40, 78), (190, 182, 200), (236, 230, 240), (150, 80, 210)))))
icone('brasa_viva', BRASA, dict(zip('abcde', ((92, 18, 12), (206, 62, 16), (246, 132, 28), (255, 204, 74), (255, 246, 200)))))
icone('coracao_do_dragao', CORACAO, dict(zip('abcde', ((52, 8, 20), (168, 22, 40), (226, 76, 80), (255, 190, 80), (255, 244, 190)))))

funcao('npcs', [f'kill @e[type=minecraft:villager,tag=eld_npc,{PERTO}]'] + [npc(*n) for n in NPCS])

# --- o reino: arte/reino.py desenha; aqui o desenho vira pedaços de 32x32 que o servidor coloca aos poucos
WARPS = {'spawn': (0, -9, 104, 180), 'castelo': (0, 1, 21, 180), 'porto': (0, -9, 157, 0), 'arena': (57, -9, 66, -90), 'ninho': (-88, 35, 30, 180), 'mago': (66, -9, 119, 0)}
def inaugurar(META): return ([f'kill @e[tag=eld_texto,{PERTO}]', 'kill @e[type=minecraft:marker,tag=eld_botao]', 'ponto limpar', 'terreno proteger 10', 'execute positioned ~82 ~ ~66 run terreno arena 2']
    + [f'execute positioned ~{x} ~{y} ~{z} run ponto {a}' for x, y, z, a, *_ in META['pontos']]
    + [f'summon minecraft:marker ~{x} ~{y} ~{z} {{Tags:["eld_botao","eld_b_{n}"]}}' for x, y, z, n, *_ in META['botoes']]
    + ['summon minecraft:marker ~82 ~-9 ~66 {Tags:["eld_botao","eld_arena"]}']
    + [letreiro(x, y + 1.6, z, t) for x, y, z, _, _, t in META['pontos'] + META['botoes'] if t]
    + [f'execute positioned ~{x} ~{y} ~{z} rotated {g} 0 run marcarwarp {n}' for n, (x, y, z, g) in WARPS.items()]
    + [f'function {NS}:npcs', 'setworldspawn ~ ~-9 ~104', 'tellraw @a {"text":"O reino de Eldravar está de pé! Use /spawn para chegar.","color":"gold"}'])
total, META, CENTRO = ilha('reino', 'o reino de Eldravar', (0, 50), 146, inaugurar)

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
import efeitos
efeitos.limpa(); efeitos.arte(); efeitos.modelos(); efeitos.loja()
