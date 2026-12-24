"""Dados de Norvendal, Solmar e Brasmonte. Rode depois de gerar.py: `ilhas.py <reino>` (um por vez ou em paralelo)."""
import random, sys
from base import *
from reinos import TEMAS, NOMES
OF = {n[0]: n[5] for n in NPCS}
CRIADOR = [vende(c, pilha('trovaal:ovo_' + o)) for o, c in (('fogo', 220), ('gelo', 220), ('raio', 260), ('trovaal', 300))] + [vende(5, pilha('glow_berries', 5)), vende(35, pilha('saddle')), vende(8, pilha('brush')), vende(6, pilha('golden_carrot', 4)), vende(4, pilha('salmon', 6)), vende(4, pilha('beef', 6))]
FEIRA = [('Mercador', 'cartographer', OF['negociante']), ('Caçadora', 'fletcher', OF['cacador']), ('Peixeiro', 'fisherman', OF['pescador']), ('Domadora', 'shepherd', OF['domador'])]
LOJAS = {'taverneiro': ('butcher', OF['taverneira']), 'cozinheiro': ('butcher', OF['taverneira']), 'ferreiro': ('weaponsmith', OF['espadeiro']), 'armeiro': ('armorer', OF['armeiro']), 'criador': ('leatherworker', CRIADOR)}
PROF = {'rei': 'cleric', 'conselheiro': 'librarian', 'guarda': 'armorer', 'sabio': 'librarian', 'professora': 'librarian', 'sacerdote': 'cleric', 'tratador': 'leatherworker', 'jardineiro': 'farmer', 'treinador': 'weaponsmith', 'guardiao': 'armorer', 'carcereiro': 'mason', 'mestre': 'cartographer', 'bardo': 'shepherd', 'aprendiz': 'toolsmith', 'criadora': 'shepherd'}
VARIOS = ['farmer', 'mason', 'fletcher', 'shepherd', 'butcher', 'toolsmith', 'none', 'nitwit']
BIOMA = {'norvendal': 'snow', 'solmar': 'desert', 'brasmonte': 'savanna'}
def funda(k):
    t = TEMAS[k]; titulo, cor = REINOS[k][:2]; rng = random.Random(t['seed']); fila = NOMES[:]; rng.shuffle(fila); feira = iter(FEIRA)
    ACAO = {'bencao': f'bencao-{k}', 'tesouro': f'tesouro-{k}', 'tesouro2': f'tesouro-labirinto_{k}', 'livro': f'livro-{4 + list(TEMAS).index(k)}'}
    def inaugurar(META):
        povo, falas = [], []
        for i, (x, y, z, g, papel) in enumerate(META['gente']):
            quem = fila[i % len(fila)]; mais = {}; ofertas = []
            if papel == 'feirante': tit, prof, ofertas = next(feira); rotulo = f'{quem}, {tit}'
            else:
                prof, ofertas = LOJAS.get(papel, (PROF.get(papel) or rng.choice(VARIOS), [])); rotulo = quem if papel in ('morador', 'crianca', 'aluno', 'aluna') else f'{quem}, {ROTULO.get(papel, papel.capitalize())}'
            if papel == 'rei': rotulo = t['rei']; quem = rotulo.split(',')[0].split()[1]
            if papel in ('crianca', 'aluno', 'aluna'): mais['Age'] = -2000000000
            povo.append(npc(f'{k}_{i}', rotulo, prof, (x, y, z), g, ofertas, BIOMA[k], papel in ('rei', 'feirante', *LOJAS), **mais))
            if not ofertas: falas.append(f'execute positioned ~{x} ~{y} ~{z} run ponto fala-{papel}-{quem}')
        bichos = [f'summon minecraft:{b} ~{x} ~{y} ~{z} {{PersistenceRequired:true,Tags:["eld_npc"]{e}}}' for b, x, y, z, e in (('cat', 4, 1, 32, ''), ('cat', -5, 1, 30, ''), ('cat', 60, 1, 60, ''), ('horse', -36, 6, -58, ',NoAI:true'), ('horse', -36, 6, -70, ',NoAI:true'), ('chicken', -64, 1, 30, ''), ('chicken', -60, 1, 50, ''), ('rabbit', -56, 1, 32, ''))]
        return ([f'kill @e[tag=eld_texto,{PERTO}]', f'kill @e[tag=eld_npc,{PERTO}]', 'ponto limpar', 'terreno proteger 13']
            + [f'execute positioned ~{x} ~{y} ~{z} run ponto {ACAO.get(a, a)}' for x, y, z, a, *_ in META['pontos'] if a != 'trono']
            + [letreiro(x, y + 1.6, z, s, cor) for x, y, z, _, _, s in META['pontos'] if s] + [letreiro(x, y, z, s, cor) for x, y, z, s in META['letreiros']]
            + povo + falas + bichos + [f'execute positioned ~ ~1 ~36 rotated 180 0 run marcarwarp {k}', 'tellraw @a ' + snbt({'text': f'{titulo} está de pé! Use /warp {k} para visitar.', 'color': cor})])
    total, META, _ = ilha(k, titulo, (0, 0), 170, inaugurar, k)
    print(k, total, 'pedaços;', len(META['pontos']), 'pontos;', len(META['gente']), 'moradores')
ROTULO = {'sabio': 'Guardião dos Livros', 'mestre': 'Mestre da Guilda', 'tratador': 'Tratador de Dragões', 'criador': 'Criador de Dragões', 'criadora': 'Criadora de Dragões', 'guardiao': 'Guardião dos Ovos', 'fregues': 'Freguês'}
if __name__ == '__main__':
    for k in sys.argv[1:] or TEMAS: funda(k)
