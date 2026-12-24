"""Escreve tests/scenarios/reino_<nome>.txt a partir dos desenhos: ergue o reino e toca em cada coisa com um jogador comum."""
import json
from pathlib import Path
from reinos import TEMAS
D = Path(__file__).resolve().parents[3] / 'tests/scenarios'; A = Path(__file__).resolve().parent
ESPERA = {'refeicao': 'Que banquete|ainda est.{1,4} cheio', 'descanso': 'leva cansa|cansa.{1,4}o embora', 'poco': 'engole sua coroa|brilha e devolve', 'tesouro': 'achou 15 coroas', 'tesouro2': 'achou 10 coroas'}
MENU = {'livro': 'eldravar:menu', 'missao': 'eldravar:missao/entregar/', 'banco': 'eldravar:sacar/', 'warp': 'eldravar:warp/'}
EFEITO = {'norvendal': 'gelo de Norvendal', 'solmar': 'vento de Solmar', 'brasmonte': 'brasas de Brasmonte'}
for k, t in TEMAS.items():
    J = json.loads((A / f'{k}.json').read_text(encoding='utf-8')); CX = 1000 + 2048 * list(TEMAS).index(k); T = lambda x, y, z: (CX + x, 75 + y, 1000 + z)  # longe um do outro, para as fotos juntarem os três num mundo só
    o = [f'# {t["titulo"]}: gerado por arte/testes.py.', 'mods target/mods/eldravar.mmc target/mods/trovaal.mmc', 'start', 'wait 1', 'reject Failed to|panicked|Unknown function', 'botstart tester', 'wait 3', 'cmd op tester', 'cmd gamemode creative tester', f'cmd tp tester {CX}.5 190 1000.5', f'cmd forceload add {CX - 10} 990 {CX + 10} 1010', f'await-cmd 60 Test passed && execute if loaded {CX} 100 1000',
         f'cmd execute positioned {CX} 100 1000 run function eldravar:fundar_{k}', f'await 150 {t["titulo"]} est', 'cmd deop tester', 'cmd gamemode survival tester']
    def ir(x, y, z): o.extend([f'cmd tp tester {x} {y} {z}', 'wait 2'])
    ir(CX + .5, 76, 1034.5); o += ['bot cmd depositar', 'await 5 guardou 20 coroas']
    bencao = False
    for x, y, z, acao, *_ in J['pontos']:
        if acao in ('trono', 'cla', 'mercado'): continue
        X, Y, Z = T(x, y, z); ir(X + .5, Y + 1, Z + .5); o.append(f'bot use {X} {Y} {Z}')
        if acao in MENU: o += ['wait 1', f'bot click-match {MENU[acao]} {"menu" if acao == "livro" else "1" if acao != "warp" else k}'] if acao != 'livro' else ['wait 1', 'bot click-match eldravar:menu menu']
        elif acao == 'bencao': o.append(f'await 5 {"altar ainda descansa" if bencao else EFEITO[k]}'); bencao = True
        else: o.append(f'await 5 {ESPERA[acao]}')
        if acao == 'warp': o += ['await 5 Viagem em 3 segundos', 'wait 4']
    # segundo toque no tesouro do dia é recusado
    x, y, z = next(p[:3] for p in J['pontos'] if p[3] == 'tesouro'); X, Y, Z = T(x, y, z); ir(X + .5, Y + 1, Z + .5); o += [f'bot use {X} {Y} {Z}', 'await 5 pegou sua parte daqui']
    # o rei fala, o taverneiro vende, o trono serve de cadeira
    rei = next(g for g in J['gente'] if g[4] == 'rei'); X, Y, Z = T(*rei[:3]); ir(X + .5, Y, Z + 1.7); o += [f'bot interact villager {X + .5} {Y} {Z + .5} main', 'await 5 minha corte|Um reino se mede|O tesoureiro separa']
    tx, ty, tz = next(p[:3] for p in J['pontos'] if p[3] == 'trono'); X, Y, Z = T(tx, ty, tz); ir(X + .5, Y, Z + 1.5)
    o += ['cmd clear tester', 'wait 1', f'bot use {X} {Y} {Z}', 'await-cmd 5 Test passed && execute if entity @e[type=minecraft:item_display,distance=..400]'.replace('distance=..400', f'x={X},y={Y},z={Z},distance=..3'), f'await-cmd 5 Test passed && execute if entity @a[name=tester,x={X},y={Y - 1},z={Z},dx=0,dy=1,dz=0]',
          'bot input sneak', 'wait 1', 'bot input none', f'await-cmd 5 Test failed && execute if entity @e[type=minecraft:item_display,x={X},y={Y},z={Z},distance=..3]']
    # moradores em volta da praça e proteção contra quebra
    ir(CX + .5, 76, 1034.5); o += [f'await-cmd 5 Test passed. Count: [3-9][0-9] && execute if entity @e[type=minecraft:villager,tag=eld_npc,x={CX},y=76,z=1020,distance=..110]', f'bot break {CX} 75 1035', 'wait 1', f'await-cmd 5 Test failed && execute if block {CX} 75 1035 minecraft:air', 'stop']
    (D / f'reino_{k}.txt').write_text('\n'.join(o) + '\n', encoding='utf-8', newline='\n')
