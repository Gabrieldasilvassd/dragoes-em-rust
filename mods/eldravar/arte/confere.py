"""Anda pelo reino pronto a partir da praça e acusa ponto, morador ou porta aonde não se chega a pé."""
import gzip, json, struct, sys
from collections import deque
def ler(d):
    i = 0
    def p(f):
        nonlocal i; v = struct.unpack_from('>'+f,d,i); i += struct.calcsize('>'+f); return v[0]
    def tx():
        nonlocal i; n = p('H'); i += n; return d[i-n:i].decode()
    def v(t):
        nonlocal i
        if t == 7: n = p('i'); i += n; return d[i-n:i]
        if t == 8: return tx()
        if t == 9: k = p('b'); return [v(k) for _ in range(p('i'))]
        if t == 10:
            c = {}
            while k := p('b'): n = tx(); c[n] = v(k)
            return c
        if t in (11,12): return [p('i' if t == 11 else 'q') for _ in range(p('i'))]
        return p('?bhiqfd'[t])
    t = p('b'); tx(); return v(t)
LIVRE = ('air','carpet','pressure_plate','short_grass','fern','poppy','dandelion','cornflower','oxeye_daisy','banner','button','lever','torch','candle','snow','_door','tall_grass','rail','lightning_rod','lily_pad')
def carrega(nome):
    S = ler(gzip.decompress(open(nome+'.schem','rb').read())); S = S.get('Schematic',S); G = S.get('Blocks') or {'Palette':S['Palette'],'Data':S['BlockData']}
    n = {v:k for k,v in G['Palette'].items()}; b = []; a = g = 0
    for c in G['Data']:
        a |= (c&127)<<g; g += 7
        if c < 128: b.append(a); a = g = 0
    return S['Width'],S['Height'],S['Length'],n,b
def confere(nome):
    J = json.load(open(nome+'.json',encoding='utf-8')); ox,oy,oz = J['origem']; W,HH,L,n,b = carrega(nome)
    def tipo(k):
        q = k.split(':')[1].split('[')[0]
        if q in ('water','lava','iron_door'): return 1 if q != 'iron_door' else 0
        return 0 if any(q == f or q.endswith(f) for f in LIVRE) else 2 if ('fence' in q and 'gate' not in q) or q.endswith('_wall') or 'pane' in q or q == 'iron_bars' else 1
    T = [0]*(max(n)+1)
    for i,k in n.items(): T[i] = tipo(k)
    def t(x,y,z):
        x -= ox; y -= oy; z -= oz
        return T[b[x+z*W+y*W*L]] if 0<=x<W and 0<=y<HH and 0<=z<L else (0 if y>=HH else 1)
    ini = (0,1,34); vis = {ini}; fila = deque([ini]); pe = lambda x,y,z: t(x,y,z)==0 and t(x,y+1,z)==0
    assert pe(*ini)
    while fila:
        x,y,z = fila.popleft()
        for dx,dz in ((1,0),(-1,0),(0,1),(0,-1)):
            for dy in (1,0,-1,-2,-3):
                q = (x+dx,y+dy,z+dz)
                if not pe(*q) or t(q[0],q[1]-1,q[2])!=1: continue
                if dy==1 and t(x,y+2,z)!=0 or dy<0 and any(t(q[0],yy,q[2]) for yy in range(q[1]+2,y+2)): continue
                if q not in vis: vis.add(q); fila.append(q)
                break
    perto = lambda x,y,z,r: any((x+a,y+c,z+d) in vis for a in range(-r,r+1) for d in range(-r,r+1) for c in (-2,-1,0,1))
    ruim = [('ponto',p[3],p[:3]) for p in J['pontos'] if not perto(*p[:3],2)]
    ruim += [('morador',g[4],g[:3],'preso' if not pe(*g[:3]) else 'no ar' if t(g[0],g[1]-1,g[2])==0 else 'sem caminho') for g in J['gente'] if not (pe(*g[:3]) and t(g[0],g[1]-1,g[2]) and perto(*g[:3],2))]
    camas = [i for i,k in n.items() if '_bed[' in k]; cs = set(camas); tot = fora = 0; maus = []
    for i,v in enumerate(b):
        if v in cs:
            y,r = divmod(i,W*L); z,x = divmod(r,W); tot += 1
            if not perto(x+ox,y+oy,z+oz,2): fora += 1; maus.append((x+ox,y+oy,z+oz))
    print(nome, len(vis),'lugares a pé;', 'camas sem acesso:',f'{fora}/{tot}',maus[:4]); [print('  ',r) for r in ruim]; return not ruim and not fora
if __name__ == '__main__': sys.exit(0 if all([confere(q) for q in sys.argv[1:]]) else 1)
