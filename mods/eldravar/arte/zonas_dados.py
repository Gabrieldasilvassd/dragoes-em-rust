"""Dados das ilhas no céu. Rode depois de gerar.py: `zonas_dados.py <zona>` (uma por vez ou em paralelo). `/zonas erguer` chama `erguer_zonas`."""
import re, sys
from math import cos, sin, tau
from base import *
CEU = 215
# Os mesmos centros de src/zonas.rs; a ordem é a de erguer.
CENTROS = {'lobby': (20000, 20000), 'duelo': (20600, 20000), 'pvp': (19400, 20000), 'bosque': (20000, 20600), 'cripta': (20600, 20600), 'fornalha': (19400, 20600), 'masmorra': (20000, 19400)}
TITULOS = {'lobby': 'o Lobby', 'duelo': 'a Arena de Duelo', 'pvp': 'o Campo de Batalha', 'bosque': 'o Bosque Sombrio', 'cripta': 'a Cripta Esquecida', 'fornalha': 'a Fornalha', 'masmorra': 'a Masmorra'}
AREA = {'lobby': 9, 'duelo': 6, 'pvp': 8, 'bosque': 8, 'cripta': 8, 'fornalha': 8, 'masmorra': 7}
LIVRE = {'air', 'short_grass', 'fern', 'poppy', 'dandelion', 'cornflower', 'dead_bush', 'azure_bluet', 'oxeye_daisy', 'moss_carpet', 'red_mushroom', 'brown_mushroom'}
RS = (Path(__file__).resolve().parent.parent / 'src/zonas.rs').read_text(encoding='utf-8')
CHEGADAS = {k: [(0, int(c))] for k, c in re.findall(r'chave: "(\w+)".*?chegada: (\d+)', RS)}
CHEGADAS['pvp'] = [(int(a), int(c)) for a, c in re.findall(r'\[(-?\d+), (-?\d+)\]', RS.split('CHEGADAS_PVP')[1].split(';')[2])]
CHEGADAS['duelo'] += [(-13, 0), (13, 0)]; CHEGADAS['lobby'] += [(46, 0), (0, -60)]
CHEGADAS['masmorra'] += [(round(cos(i * tau / n) * 18), round(sin(i * tau / n) * 18)) for n in (6, 8, 10, 12, 14) for i in range(n)] + [(0, -10)]
def dados(k):
    x, z = CENTROS[k]; ordem = list(CENTROS); prox = ordem[ordem.index(k) + 1:][:1]; la = f'positioned {x} {CEU} {z}'
    def inaugurar(META):
        return ([f'kill @e[tag=eld_texto,distance=..160]', 'ponto limpar', f'terreno {"arena" if k == "pvp" else "proteger"} {AREA[k]}']
            + [f'execute positioned ~{a} ~{b} ~{c} run ponto {acao}' for a, b, c, acao, *_ in META['pontos']] + [letreiro(a, b + 1.6, c, s, 'aqua') for a, b, c, _, _, s in META['pontos'] if s]
            + [f'say Pronto: {TITULOS[k]}.'] + [f'schedule function {NS}:zonas/{p} 1s' for p in prox] + ([] if prox else ['say As sete ilhas estão de pé. Use /lobby.']))
    total, META, _ = ilha(k, TITULOS[k], (0, 0), 0, inaugurar, k, CEU)
    # Quem chega precisa de chão embaixo e espaço para o corpo.
    for a, c in CHEGADAS[k]:
        chao, corpo = META['em'](a, 0, c), [META['em'](a, h, c) for h in (1, 2)]
        if chao in ('air', 'lava', 'water') or any(b not in LIVRE for b in corpo): print('CHEGADA RUIM', k, (a, c), chao, corpo)
    # Espera o terreno do centro carregar antes de pôr o marcador.
    funcao(f'zonas/{k}', [f'execute {la} run function {NS}:segurar_{k}', f'execute {la} if loaded ~ ~ ~ run function {NS}:{k}/erguer', f'execute {la} unless loaded ~ ~ ~ run schedule function {NS}:zonas/{k} 2s'])
    f = R / f'data/{NS}/function/fundar_{k}.mcfunction'; so = [l for l in f.read_text(encoding='utf-8').splitlines() if l.startswith('forceload')]; f.unlink(); funcao(f'segurar_{k}', so)
    if k == 'lobby': funcao('erguer_zonas', ['scoreboard objectives add eld dummy', f'function {NS}:zonas/lobby'])
    print(k, total, 'pedaços;', len(META['pontos']), 'pontos')
if __name__ == '__main__':
    for k in sys.argv[1:] or CENTROS: dados(k)
