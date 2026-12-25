"""Funções que erguem as torres no mundo aberto. Rode depois de gerar.py. Cada tema pode ter várias cópias, erguidas uma de cada vez:
`execute positioned X 75 Z run function eldravar:fundar_<tema>`, onde X e Z são o centro. O chão fica em y=66."""
import sys
from base import *
NOMES_T = {'gelo': ('Torre de Hrimgar', 'aqua'), 'sol': ('Torre do Sol Caído', 'gold'), 'forja': ('Torre de Vulkar', 'red'), 'necropole': ('Torre de Morwen', 'light_purple')}
def funda(k):
    titulo, cor = NOMES_T[k]
    def inaugurar(META):
        return ([f'kill @e[tag=eld_texto,distance=..120]', 'ponto limpar', f'torre fundar {k}']
            + [f'execute positioned ~{x} ~{y} ~{z} run ponto {a}' for x, y, z, a, *_ in META['pontos']] + [letreiro(x, y + 1.8, z, s, cor) for x, y, z, _, _, s in META['pontos']]
            + [f'say Pronto: {titulo}'])
    total, *_ = ilha(k, titulo, (0, 0), 108, inaugurar, k, alto=150)
    print(k, total, 'pedaços')
if __name__ == '__main__':
    for k in sys.argv[1:] or NOMES_T: funda(k)
