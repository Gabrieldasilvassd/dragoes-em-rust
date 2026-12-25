"""As plantas dos vinte andares das torres: labirinto, salas dos selos, arena, armadilhas e segredos. Sai um mapa de letras por andar,
que torres.py desenha, e src/torres.json, que o servidor lê. As quatro torres usam as mesmas plantas."""
import json, random
from collections import deque
from math import atan2, cos, hypot, pi, sin, tau
from pathlib import Path
RAIO, GALERIA, MIOLO, P = 52, 46, 45, 7   # parede de fora, corredor em volta, labirinto e passo da grade
giro = lambda n: -pi / 2 + 3.63 * (n - 1)  # onde começa a escada do andar n
dif = lambda a, b: (a - b + pi) % tau - pi
VIZ = ((1, 0), (-1, 0), (0, 1), (0, -1))
def planta(n):
    rng = random.Random(7000 + n); arena = 22 if n % 5 == 0 else 17
    m = {(x, z): '#' for x in range(-RAIO, RAIO + 1) for z in range(-RAIO, RAIO + 1) if hypot(x, z) <= RAIO + .4}
    cel = [(i, j) for i in range(-6, 7) for j in range(-6, 7) if hypot(abs(7 * i) + 2, abs(7 * j) + 2) <= MIOLO - 1 and hypot(max(0, abs(7 * i) - 2), max(0, abs(7 * j) - 2)) > arena + 2]
    livres = set(cel); salas = []
    # salas dos selos, uma em cada lado enquanto houver espaço
    quero = min(3 + n // 5, 6)
    for lado in (3, 2):
        for _ in range(400):
            if len(salas) == quero: break
            i, j = rng.choice(cel); s = {(i + a, j + b) for a in range(lado) for b in range(lado)}
            if s <= livres and all(hypot(i - a, j - b) >= 4 for a, b, _ in salas): salas.append((i, j, lado)); livres -= s
    def cava(x0, z0, x1, z1, c):
        for x in range(x0, x1 + 1):
            for z in range(z0, z1 + 1):
                if (x, z) in m: m[x, z] = c
    for x, z in m:
        d = hypot(x, z)
        if d <= arena: m[x, z] = 'a'
        elif d >= GALERIA: m[x, z] = 'g'
    centro_sala = [(7 * i + P * (l - 1) // 2, 7 * j + P * (l - 1) // 2) for i, j, l in salas]
    for i, j, l in salas: cava(7 * i - 2, 7 * j - 2, 7 * (i + l - 1) + 2, 7 * (j + l - 1) + 2, 'r')
    # labirinto: busca em profundidade; o que sobra solto vira esconderijo
    def abre(a, b, c='.'):
        (i, j), (u, v) = a, b; larg = 1 if rng.random() < .7 else 2
        if i != u: k = 7 * min(i, u); cava(k + 3, 7 * j - larg, k + 4, 7 * j + larg, c)
        else: k = 7 * min(j, v); cava(7 * i - larg, k + 3, 7 * i + larg, k + 4, c)
    grupo = {}; pontas = []
    for c in sorted(livres):
        if c in grupo: continue
        pilha = [c]; grupo[c] = c
        while pilha:
            a = pilha[-1]; op = [b for dx, dz in VIZ if (b := (a[0] + dx, a[1] + dz)) in livres and b not in grupo]
            if not op: pilha.pop(); continue
            b = rng.choice(op); grupo[b] = c; abre(a, b); pilha.append(b)
    for i, j in livres: cava(7 * i - 2, 7 * j - 2, 7 * i + 2, 7 * j + 2, '.')
    vizinhas = lambda a: [(a[0] + dx, a[1] + dz) for dx, dz in VIZ]
    for a in sorted(livres):  # alguns atalhos, para os monstros cercarem e ninguém ficar sem saída
        for b in vizinhas(a):
            if b in livres and rng.random() < .07: abre(a, b)
    dono = {(i + a, j + b): k for k, (i, j, l) in enumerate(salas) for a in range(l) for b in range(l)}
    portas = []
    for k in range(len(salas)):  # duas portas por sala
        op = [(a, b) for a in sorted(dono) if dono[a] == k for b in vizinhas(a) if b in livres]; rng.shuffle(op)
        for a, b in op[:2]: abre(a, b)
    # da galeria para dentro: raios largos nos grupos do labirinto
    def raio(ang, de, ate, c, larg=1):
        q = de
        while q <= ate:
            for w in range(-larg, larg + 1):
                p = (round(cos(ang) * q - sin(ang) * w), round(sin(ang) * q + cos(ang) * w))
                if m.get(p) == '#': m[p] = c
            q += .5
    def alcance(de, veta=''):
        v = {de}; f = deque([de])
        while f:
            x, z = f.popleft()
            for dx, dz in VIZ:
                p = (x + dx, z + dz)
                if p not in v and m.get(p, '#') not in '#' + veta: v.add(p); f.append(p)
        return v
    chega = pi / 2 if n == 1 else giro(n - 1) + 24.5 / 54.5
    entrada = (round(cos(chega) * 49), round(sin(chega) * 49))
    # entra-se longe da chegada: três bocas, nunca em frente a ela
    for k in (1.3, 3.0, 4.6): 
        a = chega + k + rng.uniform(-.3, .3); raio(a, 30 if arena == 22 else 34, 47, '.')
    for _ in range(40):  # qualquer célula ou sala ainda isolada ganha passagem
        v = alcance(entrada); falta = [c for c in sorted(livres) if (7 * c[0], 7 * c[1]) not in v] + [(i, j) for i, j, l in salas if (7 * i, 7 * j) not in v]
        if not falta: break
        i, j = max(falta, key=lambda c: hypot(*c)); a = atan2(j, i); raio(a, hypot(7 * i, 7 * j), 47, '.')
    # a arena: quatro portas gradeadas, cada uma cavada até o labirinto
    for k in range(4):
        a = k * pi / 2 + .4 * (n % 3); q = arena; antes = dict(m)
        while q < GALERIA:
            for w in (-2, -1, 0, 1, 2):
                p = (round(cos(a) * q - sin(a) * w), round(sin(a) * q + cos(a) * w))
                if m.get(p) == '#': m[p] = 'b' if q < arena + 3 else '.'
            if q >= arena + 3 and all(antes.get((round(cos(a) * q - sin(a) * w), round(sin(a) * q + cos(a) * w)), '.') in '.rg' for w in (-1, 0, 1)): break
            q += .5
    # os becos guardam baús; dois deles ficam atrás de uma parede falsa
    def vaos(c): 
        x, z = 7 * c[0], 7 * c[1]; return [(dx, dz) for dx, dz in VIZ if any(m.get((x + 3 * dx + w * dz, z + 3 * dz + w * dx)) != '#' for w in range(-2, 3))]
    becos = [c for c in sorted(livres) if len(vaos(c)) == 1]; rng.shuffle(becos)
    outros = [c for c in sorted(livres) if c not in becos]; rng.shuffle(outros)
    segredos = []
    for c in becos[:2]:
        (dx, dz), x, z = vaos(c)[0], 7 * c[0], 7 * c[1]; par = [(x + 3 * dx + w * dz, z + 3 * dz + w * dx) for w in range(-2, 3)]; par = [p for p in par if m[p] != '#']
        guarda = {p: m[p] for p in par}
        for p in par: m[p] = 's'
        v = alcance(entrada, 'bs')
        if any(p not in v for p in centro_sala): m.update(guarda); continue
        segredos.append({'bau': [x - dx, z - dz], 'parede': [list(p) for p in sorted(par)]})
    fechados = {tuple(s['bau']) for s in segredos}; baus = []
    for c in becos + outros:
        x, z = 7 * c[0], 7 * c[1]; dx, dz = (vaos(c) or [(0, 0)])[0]
        if len(baus) < 5 + n // 4 and (x - dx, z - dz) not in fechados: baus.append([x - dx, z - dz])
    usados = {tuple(b) for b in baus} | fechados
    arm = [c for c in outros if (7 * c[0], 7 * c[1]) not in usados and not any(hypot(7 * c[0] - b[0], 7 * c[1] - b[1]) < 4 for b in usados)][:4 + n // 3]
    for i, j in arm:
        for x in range(-1, 2):
            for z in range(-1, 2): m[7 * i + x, 7 * j + z] = 't'
    v = alcance(entrada, 'bs')
    assert all(p in v for p in centro_sala) and all(tuple(b) in v for b in baus), (n, 'sala ou baú sem caminho')
    assert (0, 0) in alcance(entrada, 's') and (0, 0) not in v, (n, 'arena')
    assert len(salas) >= 3 and len(baus) >= 5 and arm, (n, len(salas), len(baus))
    g = giro(n); grade = sorted({(x, z) for x in range(-54, 55) for z in range(-54, 55) if RAIO < hypot(x, z) + .1 and hypot(x, z) < 53.4 and -4.5 <= dif(atan2(z, x), g) * 54.5 < -.2}) if n < 20 else []
    return m, {'arena': arena, 'entrada': list(entrada), 'salas': [[*c, 7 * l // 2 - 1] for c, (_, _, l) in zip(centro_sala, salas)], 'portas': sorted([x, z] for (x, z), c in m.items() if c == 'b'),
        'grade': [list(p) for p in grade], 'baus': baus, 'segredos': segredos, 'armadilhas': [[7 * i, 7 * j] for i, j in arm],
        # miolo de cada trecho do labirinto: onde os monstros soltos podem nascer
        'corredor': [[7 * i, 7 * j] for i, j in sorted(livres) if m.get((7 * i, 7 * j)) == '.']}
def mapa(m): return [''.join(m.get((x, z), ' ') for x in range(-RAIO, RAIO + 1)) for z in range(-RAIO, RAIO + 1)]
TODAS = [planta(n) for n in range(1, 21)]
if __name__ == '__main__':
    (Path(__file__).resolve().parents[1] / 'src/torres.json').write_text(json.dumps([d for _, d in TODAS], separators=(',', ':')), encoding='utf-8')
    for n in (1, 10): print(n, *mapa(TODAS[n - 1][0])[::2], sep='\n')
    print([(len(d['salas']), len(d['baus']), len(d['segredos']), len(d['armadilhas'])) for _, d in TODAS])
