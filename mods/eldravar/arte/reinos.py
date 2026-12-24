"""Projeto de Norvendal, Solmar e Brasmonte. Precisa do VibeSchem em 127.0.0.1:8765; grava <reino>.schem e <reino>.json.
Uso: reinos.py [reino...] [vista=nome...]. O chão da cidade fica em y=0, o mar em y=-13, a frente é o sul (+z)."""
import random
from math import hypot, cos, sin, pi
from pecas import *

M = 118  # raio da muralha da cidade
R = 170  # raio da ilha
H = 5    # altura do pátio do castelo
CZ = -62 # centro do castelo

TEMAS = {
 "norvendal": dict(titulo="Norvendal", bandeira="blue", lenho="spruce", arvores=("spruce","pine","birch"), monte=1, seed=11, rei="Rei Haldor, o Cinzento", bencao="resistência",
  perfil=[1,1,1.5,2,2,2.5,3,3,4], paleta={
  "parede":{"mix":{"stone_bricks":8,"andesite":2,"cracked_stone_bricks":2,"mossy_stone_bricks":1},"scale":3},"base":{"mix":{"cobbled_deepslate":4,"cobblestone":3,"tuff":2},"scale":3},"friso":"polished_andesite","escada":"stone_brick_stairs","laje":"stone_brick_slab",
  "telhado":{"mix":{"blue_concrete_stairs":5,"blue_wool_stairs":2},"scale":3},"telhado_casa":{"mix":{"dark_oak_stairs":4,"spruce_stairs":1},"scale":3},
  "reboco":{"mix":{"white_terracotta":4,"calcite":3},"scale":2},"reboco2":{"mix":{"light_gray_terracotta":3,"light_blue_terracotta":3},"scale":2},"reboco3":{"mix":{"spruce_planks":5,"stripped_spruce_log":1},"scale":2},
  "vidro":"light_blue_stained_glass_pane","grama":{"mix":{"grass_block":10,"moss_block":2,"snow_block":2},"scale":5},"monte":{"mix":{"stone":6,"andesite":3,"tuff":2},"scale":4},"pico":"snow_block","tapete":"blue_carpet","la":"blue_wool"}),
 "solmar": dict(titulo="Solmar", bandeira="yellow", lenho="acacia", arvores=("palm","acacia","palm"), monte=0, seed=23, rei="Rainha Samira, a Dourada", bencao="velocidade",
  perfil=None, paleta={
  "parede":{"mix":{"sandstone":5,"smooth_sandstone":4,"cut_sandstone":3},"scale":3},"base":{"mix":{"cut_red_sandstone":3,"red_sandstone":3,"terracotta":1},"scale":3},"friso":"chiseled_sandstone","escada":"sandstone_stairs","laje":"smooth_sandstone_slab",
  "telhado":{"mix":{"waxed_cut_copper_stairs":4,"waxed_exposed_cut_copper_stairs":2},"scale":3},"telhado_casa":{"mix":{"brick_stairs":4,"granite_stairs":2},"scale":3},
  "reboco":{"mix":{"smooth_sandstone":4,"white_terracotta":3},"scale":2},"reboco2":{"mix":{"yellow_terracotta":3,"orange_terracotta":2},"scale":2},"reboco3":{"mix":{"white_concrete":4,"calcite":3},"scale":2},
  "vidro":"orange_stained_glass_pane","grama":{"mix":{"grass_block":6,"sand":4,"sandstone":1},"scale":7},"monte":{"mix":{"sand":6,"sandstone":2},"scale":4},"pico":"red_sand","tapete":"yellow_carpet","la":"yellow_wool"}),
 "brasmonte": dict(titulo="Brasmonte", bandeira="red", lenho="dark_oak", arvores=("dark_oak","oak","cherry"), monte=1, seed=37, rei="Rei Torvald, o Punho de Brasa", bencao="força",
  perfil=[.5,1,1,1.5,1.5,2,2,3,3], paleta={
  "parede":{"mix":{"deepslate_bricks":6,"polished_blackstone_bricks":3,"cracked_deepslate_bricks":2},"scale":3},"base":{"mix":{"blackstone":4,"cobbled_deepslate":3,"basalt":1},"scale":3},"friso":"bricks","escada":"deepslate_brick_stairs","laje":"deepslate_brick_slab",
  "telhado":{"mix":{"red_nether_brick_stairs":4,"red_concrete_stairs":2},"scale":3},"telhado_casa":{"mix":{"red_nether_brick_stairs":3,"brick_stairs":2},"scale":3},
  "reboco":{"mix":{"white_terracotta":4,"mushroom_stem":2},"scale":2},"reboco2":{"mix":{"mud_bricks":4,"packed_mud":2},"scale":2},"reboco3":{"mix":{"bricks":4,"granite":1},"scale":2},
  "vidro":"red_stained_glass_pane","grama":{"mix":{"grass_block":10,"podzol":3,"coarse_dirt":2},"scale":4},"monte":{"mix":{"basalt":4,"blackstone":4,"deepslate":3},"scale":4},"pico":{"mix":{"magma_block":1,"blackstone":5},"scale":2},"tapete":"red_carpet","la":"red_wool"}),
}

NOMES = "Aldric Brida Cedric Dagna Edgar Freya Gael Hilda Ivar Jorun Kael Liv Magnus Nerys Orin Petra Quirin Runa Soren Thyra Ulric Vera Wulf Yrsa Zoran Amira Basil Celia Davi Elisa Farid Gilda Hugo Inara Jamil Kira Leandro Maia Nuno Olga Pavel Rosa Selim Talita Urien Valda Ximena Yara Zeno Anwen Bruno Clara Dario Elin Fausto Greta Heitor Irina Jonas Karina Lucio Mirna Nadir Otto Pilar Ramon Sigrid Tiago Ursula Vitor Wanda Yuri Zilda".split()
OFICIOS = ["farmer","shepherd","mason","librarian","butcher","toolsmith","leatherworker","fletcher","cartographer","nitwit"]
MOVEIS = lambda f, *at: A(f, *at)
LADO = {"S":0,"W":90,"N":180,"E":270}; GIRO = {"S":0,"W":90,"N":180,"E":-90}
def canto(mx, mz, W, D, lado): return {"S":(mx,mz),"W":(mx+D,mz),"N":(mx+W,mz+D),"E":(mx,mz+W)}[lado]
def gira(at, lado, x, z):
    a, b, c, d = {"S":(1,0,0,1),"W":(0,-1,1,0),"N":(-1,0,0,-1),"E":(0,1,-1,0)}[lado]
    return at[0]+a*x+b*z, at[1]+c*x+d*z
def subida(x0, x1, z, passo, y, n, bloco="escada", parar=None):
    """Escada reta: n degraus de y até y+n-1, andando de z em z com o passo dado, e o vão no piso de cima."""
    f = "south" if passo > 0 else "north"; o = []
    for k in range(n):
        zz = z + k*passo
        o += [B([x0,y+k,zz],[x1,y+k,zz],f"{bloco}[facing={f}]")] + ([B([x0,y,zz],[x1,y+k-1,zz],"base")] if k else [])
        o += [B([x0,y+k+1,zz],[x1,y+k+3,zz],"air")]
    return o

def casa_nova(t, W, D, reboco):
    """Dois andares mobiliados; a porta fica no meio da frente (z=D)."""
    l = t["lenho"]; m = W//2; o = [
     B([0,-3,0],[W,0,D],"base"),B([1,0,1],[W-1,0,D-1],"madeira"),B([0,1,0],[W,4,D],"parede",walls=True),B([1,1,1],[W-1,4,D-1],"air"),
     B([-1,5,-1],[W+1,5,D+1],"viga"),B([1,5,1],[W-1,5,D-1],"madeira"),B([-1,6,-1],[W+1,9,D+1],reboco,walls=True),B([0,6,0],[W,8,D],"air"),B([0,9,0],[W,9,D],"madeira"),
     *[B([x,6,z],[x,9,z],"viga") for x in (-1,m,W+1) for z in (-1,D+1)],*[B([x,6,D//2],[x,9,D//2],"viga") for x in (-1,W+1)],
     {"type":"roof","shape":"gable","axis":"x","from":[-1,10,-1],"to":[W+1,10,D+1],"block":"telhado_casa","pitch":1 if t["perfil"] is None else 1.5,"overhang":1,"gable":reboco,"eaves":f"{l}_stairs"},
     A(f"{l}_door[facing=north]",(m,1,D)),A("escada[facing=north]",(m-1,0,D+1),(m,0,D+1),(m+1,0,D+1)),
     *[B([x,2,D],[x+1,3,D],"vidro") for x in (1,W-2)],*[B([x,7,D+1],[x+1,8,D+1],"vidro") for x in (1,W-2)],
     *[B([x,2,D//2],[x,3,D//2+1],"vidro") for x in (0,W)],B([m,7,-1],[m+1,8,-1],"vidro"),
     A("lantern[hanging=true]",(m-2,4,D+1),(m+2,4,D+1)),
     B([W+1,-1,2],[W+1,15,3],"bricks"),A("campfire[lit=true]",(W+1,16,2),(W+1,16,3))]
    # escada encostada na parede do fundo, subindo para o leste
    for k in range(5):
        o += [A(f"{l}_stairs[facing=east]",(1+k,1+k,1))] + ([B([1+k,1,1],[1+k,k,1],"madeira")] if k else [])
    o += [B([2,5,1],[4,5,1],"air"),B([2,6,2],[4,6,2],f"{l}_fence")]
    # térreo: cozinha, mesa e baú; em cima: camas, armário e estante
    o += [A("furnace[facing=west]",(W-1,1,2)),A("smoker[facing=west]",(W-1,1,3)),A("crafting_table",(W-1,1,1)),A("barrel[facing=up]",(W-2,1,1)),A("water_cauldron[level=3]",(W-1,1,4)),
     A(f"{l}_fence",(2,1,D-3)),A(f"{l}_pressure_plate",(2,2,D-3)),A(f"{l}_stairs[facing=west]",(1,1,D-3)),A(f"{l}_stairs[facing=east]",(3,1,D-3)),
     A("lantern[hanging=true]",(m,4,D//2),(m,8,D//2)),A("tapete",(m,1,D-2),(m,1,D-3)),
     A(f"{t['bandeira']}_bed[facing=north]",(W-1,6,3),(W-2,6,3)),A("chest[facing=south]",(W-1,6,1)),A("bookshelf",(1,6,D-1),(1,7,D-1)),A(f"{l}_stairs[facing=west]",(1,6,D-3)),A("potted_poppy",(W-1,6,D-1)),A("loom[facing=north]",(m,6,D-1))]
    if W > 10: o += [A("bookshelf",(1,1,D-1),(1,2,D-1)),A("cartography_table",(W-1,1,D-2)),A(f"{t['bandeira']}_bed[facing=south]",(W-1,6,D-3)),A("chiseled_bookshelf[facing=east,slot_0_occupied=true,slot_3_occupied=true]",(1,7,D-2)),A("bookshelf",(1,6,D-2))]
    return {"operations":o}

def predio(t, W, D, alt, dentro, vidro="vidro", andar=None):
    """Salão público de um andar alto, com a porta dupla no meio da frente."""
    l = t["lenho"]; m = W//2
    return {"operations":[B([0,-3,0],[W,0,D],"base"),B([1,0,1],[W-1,0,D-1],"friso"),B([0,1,0],[W,alt,D],"parede",walls=True),B([1,1,1],[W-1,alt,D-1],"air"),
     *[B([x,1,D+1],[x,alt-1,D+1],"friso") for x in range(0,W+1,m//2) if abs(x-m)>2],
     *[B([x+1,3,D],[x+2,alt-2,D],vidro) for x in range(1,W-2,4) if abs(x+1-m)>2],*[B([x,3,z],[x,alt-2,z+1],vidro) for x in (0,W) for z in range(3,D-2,5)],
     {"type":"roof","shape":"gable","axis":"x","from":[0,alt+1,0],"to":[W,alt+1,D],"block":"telhado","pitch":1 if t["perfil"] is None else 1.5,"overhang":1,"gable":"parede","eaves":"escada"},
     B([m-1,1,D],[m+1,3,D],"air"),A("friso",(m-2,4,D+1),(m-1,4,D+1),(m,4,D+1),(m+1,4,D+1),(m+2,4,D+1)),A("lantern",(m-3,1,D+2),(m+3,1,D+2)),A("escada[facing=north]",(m-1,0,D+1),(m,0,D+1),(m+1,0,D+1)),
     *[A("lantern[hanging=true]",(x,alt,z)) for x in range(4,W-2,6) for z in (D//3,2*D//3)],*dentro]}

def mesa(l, x, z, y=1): return [A(f"{l}_fence",(x,y,z),(x+1,y,z)),A(f"{l}_pressure_plate",(x,y+1,z),(x+1,y+1,z)),A(f"{l}_stairs[facing=south]",(x,y,z+1),(x+1,y,z+1)),A(f"{l}_stairs[facing=north]",(x,y,z-1),(x+1,y,z-1))]

def castelo(t):
    l, f = t["lenho"], t["bandeira"]; o = []
    # muralha interna com caminho de ronda, cobrindo x -46..46 e z -32..32
    o += [B([-46,-2,-32],[46,12,32],"parede",walls=True,thickness=3),B([-46,12,-32],[46,12,32],"friso",walls=True,thickness=3),B([-46,13,-32],[46,13,32],"parede",walls=True),
          S("for(let i=-46;i<=46;i+=1)for(const z of[-32,32])if(((i%3)+3)%3!==2)set(i,14,z,'parede'); for(let i=-32;i<=32;i++)for(const x of[-46,46])if(((i%3)+3)%3!==2)set(x,14,i,'parede'); for(let i=-40;i<=40;i+=10)for(const z of[-32,32])set(i,15,z,'lantern')","dentes")]
    # escadas do pátio até a ronda
    for s in (-1,1):
        x0, x1 = sorted((s*42, s*43)); o += subida(x0,x1,16,1,1,12)
    for x in (-46,46):
        for z in (-32,32): o.append({"type":"place","component":"torre_canto","at":[x,0,z]})
        o.append({"type":"place","component":"torreta","at":[x,0,0]})
    # portão
    o += [B([-8,-2,28],[8,18,35],"parede"),B([-3,1,28],[3,8,36],"air"),{"type":"arch","from":[-4,6,28],"to":[4,12,36],"block":"friso","style":"pointed","rise":4,"cut":True},B([-3,6,33],[3,11,33],"iron_bars"),
          {"type":"roof","shape":"gable","axis":"x","from":[-8,19,28],"to":[8,19,35],"block":"telhado","pitch":1.5,"overhang":1,"gable":"parede","eaves":"escada"},
          *[{"type":"place","component":"torre_portao","at":[x,0,34]} for x in (-12,12)],*[A(f"{f}_wall_banner[facing=south]",(x,11,36)) for x in (-6,6)],B([-4,0,26],[4,0,36],"chao")]
    # torre de menagem: x -28..28, z -26..4, pisos em 0, 9 e 17
    o += [B([-29,-9,-27],[29,0,5],"base"),B([-28,1,-26],[28,25,4],"parede",walls=True,thickness=2),B([-26,1,-24],[26,24,2],"air"),B([-26,0,-24],[26,0,2],"friso"),
          B([-26,9,-24],[26,9,2],"madeira"),B([-26,17,-24],[26,17,2],"madeira"),B([-29,9,-27],[29,9,5],"friso",walls=True),B([-29,17,-27],[29,17,5],"friso",walls=True),B([-29,25,-27],[29,25,5],"friso",walls=True),
          B([-28,25,-26],[28,25,4],"madeira"),B([-29,25,-27],[29,25,5],"friso",walls=True),
          {"type":"roof","shape":"hip" if t["perfil"] is None else "gable","axis":"x","from":[-28,26,-26],"to":[28,26,4],"block":"telhado","pitch":1 if t["perfil"] is None else 1.5,"overhang":1,"gable":"parede","eaves":"escada","ridge":"friso"},
          *[B([x,1,5],[x,23,6],"parede") for x in (-28,-20,-12,12,20,28)],
          *[B([x,y,3],[x+2,y+4,4],"vidro") for x in (-25,-17,15,23) for y in (3,11,19)],*[B([x,y,-26],[x+2,y+4,-25],"vidro") for x in (-23,-15,-7,5,13,21) for y in (3,11,19)],
          *[B([x,y,z],[x+1,y+3,z+2],"vidro") for x in (-28,27) for y in (3,11,19) for z in (-20,-10)],
          # salão do trono, com dois andares de altura
          B([-13,1,-24],[-13,16,2],"parede"),B([13,1,-24],[13,16,2],"parede"),B([-12,9,-24],[12,9,2],"air"),
          B([-3,1,2],[3,6,5],"air"),{"type":"arch","from":[-4,5,2],"to":[4,9,5],"block":"friso","style":"pointed","rise":3,"cut":True},B([-6,12,3],[6,15,4],"vidro"),
          *[B([x,1,z],[x,15,z],"friso") for x in (-9,9) for z in (-20,-14,-8,-2)],*[A("lantern",(x+(1 if x<0 else -1),5,z)) for x in (-9,9) for z in (-20,-14,-8,-2)],*[A("friso",(x+(1 if x<0 else -1),4,z)) for x in (-9,9) for z in (-20,-14,-8,-2)],
          B([-1,1,-17],[1,1,3],"tapete"),B([-6,1,-24],[6,1,-19],"friso"),B([-4,2,-24],[4,2,-21],"friso"),A("escada[facing=north]",*[(x,1,-18) for x in range(-2,3)]),A("escada[facing=north]",*[(x,2,-20) for x in range(-2,3)]),
          B([-1,3,-24],[1,8,-24],"la"),B([0,4,-24],[0,7,-24],"gold_block"),A("quartz_stairs[facing=north]",(0,3,-23)),A(f"{l}_stairs[facing=north]",(-3,3,-23),(3,3,-23)),
          *[A(f"{f}_wall_banner[facing={'east' if x<0 else 'west'}]",(x,13,z)) for x in (-12,12) for z in (-22,-16,-10,-4)],
          *[B([x,16,z],[x,16,z],"sea_lantern") for x in (-5,0,5) for z in (-18,-10,-2)],
          # portas para as alas
          *[B([x,1,z],[x,3,z+1],"air") for x in (-13,13) for z in (-6,-17)],*[B([x,10,z],[x,12,z+1],"air") for x in (-13,13) for z in (-6,)],
          # galeria do primeiro andar ligando as alas
          B([-12,9,-1],[12,9,2],"madeira"),B([-12,10,-1],[12,10,-1],f"{l}_fence"),B([-12,9,-7],[-11,9,2],"madeira"),B([11,9,-7],[12,9,2],"madeira"),B([-10,10,-7],[-10,10,-2],f"{l}_fence"),B([10,10,-7],[10,10,-2],f"{l}_fence"),B([-12,10,-8],[-10,10,-8],f"{l}_fence"),B([10,10,-8],[12,10,-8],f"{l}_fence"),
          # divisórias das alas
          *[B([a,1,-12],[b,24,-12],"parede") for a,b in ((-26,-14),(14,26))],*[B([x,y,-12],[x+1,y+2,-12],"air") for x in (-18,17) for y in (1,10,18)]]
    # escadas das alas: térreo -> 1º (rumo ao sul) e 1º -> 2º (rumo ao norte)
    for x in (-26,25):
        o += subida(x,x+1,-10,1,1,9) + [B([x,9,-6],[x+1,9,-3],"air")] + [A("escada[facing=south]",(x,9,-2),(x+1,9,-2))]
        c = x+3 if x<0 else x-2
        o += subida(min(c,c+(1 if x<0 else -1)),max(c,c+(1 if x<0 else -1)),1,-1,10,8)
    o += [  # cozinha e refeitório (ala oeste, térreo)
          A("smoker[facing=south]",(-25,1,-24),(-23,1,-24)),A("furnace[facing=south]",(-24,1,-24),(-22,1,-24)),A("water_cauldron[level=3]",(-20,1,-24)),A("crafting_table",(-19,1,-24)),B([-17,1,-24],[-15,2,-24],"barrel[facing=south]"),B([-22,1,-18],[-20,1,-17],"smooth_stone"),A("cake",(-21,2,-18)),A("campfire[lit=true]",(-26,1,-20)),B([-26,1,-16],[-26,2,-14],"bookshelf"),
          *[x for z in (-7,-3) for x in mesa(l,-19,z)],
          # biblioteca e sala de armas (ala leste, térreo)
          *[B([x,1,-23],[x,4,-20],"bookshelf") for x in (16,19,22)],B([26,1,-22],[26,4,-14],"bookshelf"),A("lectern[facing=south]",(20,1,-16)),A("enchanting_table",(23,1,-16)),A("cartography_table",(15,1,-14)),
          A("anvil",(15,1,-1)),A("grindstone[face=floor]",(17,1,-1)),A("smithing_table",(19,1,-1)),A("stonecutter",(21,1,-1)),A("blast_furnace[facing=north]",(15,1,1)),A("target",(23,2,-11)),A("hay_block",(23,1,-11)),
          # primeiro andar: quartos e conselho
          *[A(f"{f}_bed[facing=north]",(x,10,-23)) for x in (-25,-22,-19,-16)],*[A("chest[facing=south]",(x,10,-24)) for x in (-24,-18)],A("jukebox",(-15,10,-15)),*[x for x in mesa(l,-18,-4,10)],
          A(f"{f}_bed[facing=north]",(19,10,-23),(20,10,-23)),A("bookshelf",(18,10,-24),(21,10,-24)),A("ender_chest[facing=south]",(23,10,-24)),A("tapete",(18,10,-20),(19,10,-20),(20,10,-20),(21,10,-20)),B([26,10,-20],[26,12,-15],"bookshelf"),
          B([17,10,-5],[20,10,-4],f"{l}_planks"),A("tapete",(17,11,-5),(20,11,-4)),A(f"{l}_stairs[facing=south]",(17,10,-3),(19,10,-3)),A(f"{l}_stairs[facing=north]",(17,10,-6),(19,10,-6)),
          # segundo andar: salão de festas e galeria dos ovos
          *[B([x,18,-22],[x,18,-22],"polished_deepslate") for x in range(-9,10,3)],A("dragon_egg",(0,19,-22)),*[A(b,(x,19,-22)) for x,b in ((-9,"lapis_block"),(-6,"amethyst_block"),(-3,"redstone_block"),(3,"gold_block"),(6,"emerald_block"),(9,"diamond_block"))],
          *[A("note_block",(x,18,0)) for x in range(-6,7,2)],A("jukebox",(8,18,0)),B([-6,18,-14],[6,18,-6],"tapete"),
          *[A("lantern[hanging=true]",(x,y,z)) for y in (8,16,24) for x in (-20,20) for z in (-18,-5)],*[A("lantern[hanging=true]",(x,24,z)) for x in (-8,0,8) for z in (-18,-6)],
          # masmorra: desce da ala leste
          B([14,-7,-24],[26,-1,-13],"air"),B([-10,-7,-24],[13,-3,-13],"air"),B([-10,-8,-24],[26,-8,-13],"base"),*[B([x,-7,-24],[x,-3,-19],"parede") for x in (-6,-2,2,6)],*[B([x,-7,-19],[x+2,-3,-19],"iron_bars") for x in (-9,-5,-1,3,7)],
          *[A("iron_door[facing=north]",(x,-7,-19)) for x in (-8,-4,0,4,8)],*[A("lever[face=wall,facing=south]",(x+1,-6,-18)) for x in (-9,-5,-1,3,7)],*[A("hay_block",(x,-7,-23)) for x in (-8,-4,0,4,8)],
          *[A("lantern[hanging=true]",(x,-3,-15)) for x in (-8,0,8)],A("lantern",(20,-7,-23)),
          B([24,0,-22],[25,0,-15],"air")]
    # degraus da masmorra (de cima, ao norte, para baixo, ao sul)
    for k in range(8): o += [B([24,-k,-22+k],[25,-k,-22+k],"escada[facing=north]"),*([B([24,-7,-22+k],[25,-k-1,-22+k],"base")] if k<7 else [])]
    o += [B([26,1,-22],[26,4,-14],"air"),A("bookshelf",(26,1,-13),(26,2,-13))]
    # pátio: jardim, estábulo dos dragões, capela, treino
    o += [B([-43,0,-29],[43,0,-28],"chao"),{"type":"cylinder","center":[-16,1,18],"radius":4,"height":1,"block":"friso","hollow":True},{"type":"cylinder","center":[-16,1,18],"radius":3,"height":1,"block":"water"},B([-16,1,18],[-16,4,18],"friso"),A("sea_lantern",(-16,5,18)),
          *[A("escada[facing=north]",(-17+i,1,24)) for i in range(3)],*[A("escada[facing=south]",(-17+i,1,12)) for i in range(3)],
          B([14,0,12],[34,0,26],"coarse_dirt"),*[A("hay_block",(x,1,13),(x,2,13)) for x in (16,20,24)],*[A("target",(x,3,13)) for x in (16,20,24)],B([14,1,24],[26,1,24],f"{l}_fence"),
          # estábulo: três baias grandes a oeste
          B([-42,1,-26],[-32,9,8],"air"),B([-43,10,-27],[-31,10,9],"madeira"),{"type":"roof","shape":"shed","rise":"west","from":[-43,11,-27],"to":[-31,11,9],"block":"telhado_casa","pitch":.5,"overhang":1},*[B([-31,1,z],[-31,9,z],"viga") for z in (-27,-15,-3,9)],
          *[B([-42,1,z],[-32,3,z],f"{l}_fence") for z in (-15,-3)],*[B([-41,0,z],[-34,0,z+8],"hay_block") for z in (-25,-13,-1)],*[A("water_cauldron[level=3]",(-42,1,z)) for z in (-24,-12,0)],*[A("lantern[hanging=true]",(-36,9,z)) for z in (-21,-9,3)],
          # capela a leste
          B([32,1,-26],[42,12,-6],"parede",walls=True),B([33,1,-25],[41,12,-7],"air"),B([33,0,-25],[41,0,-7],"friso"),{"type":"roof","shape":"gable","axis":"z","from":[32,13,-26],"to":[42,13,-6],"block":"telhado","pitch":1.5,"overhang":1,"gable":"parede","eaves":"escada"},
          B([36,1,-6],[38,4,-6],"air"),*[B([32,4,z],[32,9,z+1],"vidro") for z in (-22,-17,-12)],B([35,5,-26],[39,10,-26],"vidro"),*[A(f"{l}_stairs[facing=south]",(x,1,z)) for x in (34,35,39,40) for z in (-18,-15,-12)],B([34,1,-24],[40,1,-22],"friso"),A("escada[facing=north]",(36,1,-21),(37,1,-21),(38,1,-21)),B([37,1,-21],[37,1,-7],"tapete"),
          A("escada[facing=north]",(37,1,-21)),A("candle[candles=4,lit=true]",(35,2,-23),(39,2,-23)),A("bell[attachment=ceiling]",(37,12,-9)),A("lantern[hanging=true]",(37,12,-14),(37,12,-20))]
    return {"operations":o}
# (x, y, z, ação, bloco, letreiro) e (x, y, z, giro, papel) dentro do castelo, no sistema dele
CASTELO_PONTOS = lambda t: [(0,3,-23,"trono","quartz_stairs[facing=north]","Trono de "+t["titulo"]),(-21,2,-17,"refeicao","cake","Mesa da Cozinha Real"),(20,1,-16,"livro","lectern[facing=south]","Crônicas do Reino"),(12,-7,-22,"tesouro","gold_block","Tesouro Real"),
  (37,2,-23,"bencao","gilded_blackstone","Altar da Bênção"),(18,11,-4,"cla","fletching_table","Mesa do Conselho"),(-6,1,26,"warp","lodestone","Pedra de Viagem"),(-22,10,-16,"descanso","red_bed[facing=north]","") if 0 else (-15,1,-14,"refeicao","barrel[facing=up]","Despensa")]
CASTELO_GENTE = [(-3,3,-22,0,"rei"),(3,3,-22,0,"conselheiro"),(-5,1,1,0,"guarda"),(5,1,1,0,"guarda"),(-6,0,38,0,"guarda"),(6,0,38,0,"guarda"),(-21,1,-20,0,"cozinheiro"),(17,1,-18,0,"sabio"),(17,1,-4,0,"armeiro"),(-29,1,-20,-90,"tratador"),(-29,1,3,-90,"tratador"),(37,2,-22,0,"sacerdote"),(27,1,20,90,"treinador"),(-20,10,-19,0,"criado"),(0,18,-20,0,"guardiao"),(4,-7,-15,0,"carcereiro"),(-10,1,20,0,"jardineiro")]

def cidade(nome):
    t = TEMAS[nome]; rng = random.Random(t["seed"]); l = t["lenho"]; f = t["bandeira"]
    ocup = {}
    def marca(x0,z0,x1,z1,v=1):
        for x in range(x0,x1+1):
            for z in range(z0,z1+1): ocup[x,z] = v
    def livre(x0,z0,x1,z1): return all((x,z) not in ocup and hypot(x,z) < M-6 for x in range(x0,x1+1) for z in range(z0,z1+1))
    ruas = [(-4,-20,4,M),(-M+2,17,M-2,23),(-84,-19,84,-15),(-46,-19,-42,96),(42,-19,46,96),(-98,58,98,62),(-54,-80,-51,-15),(51,-80,54,-15),(-76,-60,-73,-19),(73,-60,76,-19),(-24,40,-21,62),(21,40,24,62),(-60,60,-57,84),(57,60,60,84),(-100,-14,-97,60),(97,-14,100,60)]
    for r in ruas: marca(*r, 2)
    for a in range(0,3600):
        x, z = 86*cos(a*pi/1800), 86*sin(a*pi/1800)
        if z > -78 or 1:
            for d in range(-2,3):
                p = (round((86+d)*cos(a*pi/1800)), round((86+d)*sin(a*pi/1800)))
                if not (abs(p[0]) < 50 and p[1] < -20): ocup[p] = 2
    ruas_pts = sorted(p for p,v in ocup.items() if v == 2 and hypot(*p) < M+1)
    marca(-52,-100,52,-22)  # castelo
    for x in range(-19,20):
        for z in range(1,40):
            if hypot(x,z-20) < 18.5: ocup[x,z] = 2; ruas_pts.append((x,z))
    pontos, gente, ops, letreiros = [], [], [], []
    parques = [(-80,27,-49,55),(49,27,80,55),(-39,66,-8,94),(8,66,39,94)]
    for p in parques: marca(p[0]-1,p[1]-1,p[2]+1,p[3]+1)
    comp = {"torre_canto":torre(6,26,t["perfil"] or [1]),"torre_portao":torre(4,20,t["perfil"] or [1]),"torreta":torre(4,20,t["perfil"] or [1],3),"torre_cidade":torre(5,17,(t["perfil"] or [1])[:6]),"torre_mor":torre(7,50,t["perfil"] or [1],5),"barraca":barraca,"moinho":moinho}
    if t["perfil"] is None:
        for k in ("torre_canto","torre_portao","torreta","torre_cidade","torre_mor"):
            r = comp[k]["operations"][-1]; cx, cy, cz = r["center"]
            comp[k]["operations"][-1] = {"type":"dome","center":[cx,cy,cz],"radius":r["radius"]+.5,"height":r["radius"]*1.5,"block":"domo"}
            comp[k]["operations"].append(B([cx,cy+int(r["radius"]*1.5),cz],[cx,cy+int(r["radius"]*1.5)+3,cz],"lightning_rod"))
    # prédios públicos: (nome, largura, fundo, altura, letreiro, mobília, pontos, gente)
    est = lambda *c: [B([x,1,z0],[x,3,z1],"bookshelf") for x,z0,z1 in c]
    P = {
     "taverna": (20,14,6,"Taverna",[*[x for a in (3,8,13) for z in (5,10) for x in mesa(l,a,z)],B([3,1,2],[12,1,2],f"{l}_planks"),A("barrel[facing=south]",*[(x,y,1) for x in range(3,13,2) for y in (1,2)]),A("jukebox",(18,1,1)),A("smoker[facing=south]",(15,1,1)),A("brewing_stand",(8,2,2)),*[A("note_block",(18,1,z)) for z in (4,6,8)]],[(5,2,2,"refeicao","cake","Balcão da Taverna")],[(10,1,1,0,"taverneiro"),(17,1,5,90,"bardo"),(6,1,7,0,"fregues")]),
     "biblioteca": (20,14,8,"Biblioteca",[*est((3,2,5),(6,2,5),(9,2,5),(12,2,5),(15,2,5),(18,2,5)),B([1,1,8],[1,4,12],"bookshelf"),*mesa(l,5,10),*mesa(l,13,10),A("enchanting_table",(17,1,8))],[(10,1,8,"livro","lectern[facing=south]","Livro das Lendas")],[(9,1,7,0,"sabio")]),
     "forja": (16,12,6,"Forja",[A("anvil",(4,1,5),(8,1,5)),A("blast_furnace[facing=south]",(3,1,1),(5,1,1),(7,1,1)),B([10,1,1],[13,1,2],"bricks"),B([11,1,1],[12,1,1],"lava"),A("grindstone[face=floor]",(12,1,6)),A("smithing_table",(14,1,8)),A("stonecutter",(2,1,8)),A("water_cauldron[level=3]",(2,1,5))],[],[(6,1,4,0,"ferreiro"),(11,1,8,90,"aprendiz")]),
     "templo": (18,16,11,"Templo dos Dragões",[*[A(f"{l}_stairs[facing=south]",(x,1,z)) for x in (3,4,5,13,14,15) for z in (7,9,11)],B([4,1,1],[14,1,3],"friso"),A("candle[candles=4,lit=true]",(5,2,2),(13,2,2)),B([8,3,1],[10,8,1],"la"),A("bell[attachment=ceiling]",(9,11,12)),B([9,1,5],[9,1,14],"tapete"),A("escada[facing=north]",(8,1,4),(9,1,4),(10,1,4))],[(9,2,2,"bencao","gilded_blackstone","Altar da Bênção")],[(7,2,2,0,"sacerdote"),(4,1,13,180,"fiel")]),
     "guilda": (20,14,8,"Guilda dos Aventureiros",[*mesa(l,4,9),*mesa(l,14,9),A("crafting_table",(1,1,1)),A("ender_chest[facing=south]",(3,1,1)),A("decorated_pot",(1,1,12),(19,1,12)),B([8,2,1],[12,4,1],f"{l}_planks")],[(10,1,3,"missao","cartography_table","Quadro de Missões"),(6,1,2,"banco","gold_block","Banco"),(14,1,2,"mercado","barrel[facing=up]","Mercado dos Jogadores")],[(12,1,2,0,"mestre"),(16,1,5,0,"aventureiro")]),
     "chocadeira": (20,14,9,"Chocadeira de Dragões",[*[B([x,0,3],[x+3,0,6],"hay_block") for x in (2,8,14)],*[A("lantern",(x,1,z)) for x in (1,6,7,12,13,18) for z in (3,6)],A("campfire[lit=true]",(10,1,10)),A("chest[facing=south]",(2,1,1)),*mesa(l,3,10)],[],[(11,1,8,0,"criador"),(16,1,9,0,"criadora")]),
     "banhos": (18,14,7,"Casa de Banhos",[B([3,-1,3],[15,0,9],"friso"),B([4,0,4],[14,0,8],"water"),A("sea_lantern",(4,-1,4),(14,-1,8),(9,-1,6)),*[A(f"{l}_stairs[facing=west]",(1,1,z)) for z in (4,6,8)],A("campfire[lit=true]",(16,1,1))],[(9,1,2,"descanso","decorated_pot","Águas Quentes")],[(16,1,11,90,"banhista")]),
     "escola": (18,12,6,"Escola",[*[A(f"{l}_slab[type=top]",(x,1,z)) for x in (4,8,12) for z in (4,7)],*[A(f"{l}_stairs[facing=south]",(x,1,z+1)) for x in (4,8,12) for z in (4,7)],B([5,2,1],[12,4,1],"black_concrete"),B([16,1,2],[16,3,5],"bookshelf")],[(8,1,2,"livro","lectern[facing=south]","Lição do Dia")],[(10,1,2,0,"professora"),(6,1,8,180,"aluno"),(12,1,9,180,"aluna")]),
    }
    lotes = [("taverna",-38,-13,"S",0),("biblioteca",18,-13,"S",0),("guilda",-41,26,"S",1),("templo",20,25,"N",0),("chocadeira",-78,-13,"S",0),("banhos",58,-13,"S",0),("forja",-32,42,"S",0),("escola",22,43,"S",0)]
    for k,x,z,lado,_ in lotes:
        W,D,alt,let,mob,pt,ge = P[k]; w,d = (W,D) if lado in "SN" else (D,W)
        x = max(x,-41) if -46 < x < 0 else x
        comp[k] = predio(t,W,D,alt,mob); at = canto(x,z,W,D,lado); marca(x-1,z-1,x+w+1,z+d+2)
        ops.append({"id":k,"type":"place","component":k,"at":[at[0],0,at[1]],"rotate":LADO[lado]})
        for a,b,c,acao,bl,le in pt: X,Z = gira(at,lado,a,c); pontos.append((X,b,Z,acao,bl,le))
        for a,b,c,g,papel in ge: X,Z = gira(at,lado,a,c); gente.append((X,b,Z,g+LADO[lado],papel))
        X,Z = gira(at,lado,W//2,D+2); letreiros.append((X,5,Z,let))
    # casas ao longo das ruas, sempre de frente para elas
    tipos = {"casa_p":(8,8),"casa_m":(10,9),"casa_g":(13,10)}; casas = []; trilhos = []
    for k,(W,D) in tipos.items():
        for c in (1,2,3): comp[f"{k}{c}"] = casa_nova(t,W,D,"reboco"+("" if c==1 else str(c)))
    rua = {p for p in ruas_pts}
    # varre o mapa em ordem, encaixando a casa sorteada ou, se não couber, uma menor
    def tenta(x, z, k):
        W,D = tipos[k]; lados = list("SNEW"); rng.shuffle(lados)
        for lado in lados:
            w,d = (W,D) if lado in "SN" else (D,W); at = canto(x,z,W,D,lado); trilho = []
            if not livre(x-1,z-1,x+w+1,z+d+1): continue
            for k2 in range(D+2,D+9):
                p = gira(at,lado,W//2,k2)
                if p in rua: break
                if ocup.get(p): break
                trilho.append(p)
            if p not in rua or not trilho: continue
            casas.append(k); n = len(casas); marca(x-1,z-1,x+w+1,z+d+1); trilhos.extend(trilho)
            for p in trilho: ocup[p] = 3
            ops.append({"id":f"casa{n}","type":"place","component":f"{k}{rng.randint(1,3)}","at":[at[0],0,at[1]],"rotate":LADO[lado]})
            if n%4 == 0: X,Z = gira(at,lado,W//2+2,D+2); gente.append((X,1,Z,LADO[lado],"morador"))
            elif n%4 == 2: X,Z = gira(at,lado,W//2,D//2); gente.append((X,1,Z,LADO[lado],"morador"))
            return True
    for z in range(-M,M):
        for x in range(-M,M):
            if (x,z) in ocup or hypot(x,z) > M-6: continue
            k = rng.choice(["casa_g","casa_m","casa_m","casa_p"])
            for q in ("casa_g","casa_m","casa_p")[["casa_g","casa_m","casa_p"].index(k):]:
                if tenta(x,z,q): break
    # parques: jardim, labirinto, xadrez e festa, parque dos dragões
    jar,lab,xad,dra = parques
    def cerca(p, portas): 
        x0,z0,x1,z1 = p; o = [B([x0,1,z0],[x1,1,z1],f"{l}_fence",walls=True)]
        for x,z in portas: o.append(B([x-1,1,z-1],[x+1,1,z+1],"air"))
        return o
    luz = lambda *q: [y for x,z in q for y in (B([x,1,z],[x,3,z],f"{l}_fence"),A("lantern",(x,4,z)))]
    x0,z0,x1,z1 = jar; cx,cz = (x0+x1)//2,(z0+z1)//2
    ops += [{"id":"jardim","type":"group","operations":[*cerca(jar,((cx,z0),(cx,z1),(x1,cz),(x0,cz))),B([cx-1,0,z0],[cx+1,0,z1],"chao"),B([x0,0,cz-1],[x1,0,cz+1],"chao"),{"type":"cylinder","center":[cx,0,cz],"radius":7,"height":1,"block":"chao"},
      {"type":"cylinder","center":[cx,1,cz],"radius":4,"height":1,"block":"friso"},*[B([cx+a,2,cz+b],[cx+a,5,cz+b],f"{l}_fence") for a in (-3,3) for b in (-3,3)],{"type":"roof","shape":"hip","from":[cx-3,6,cz-3],"to":[cx+3,6,cz+3],"block":"telhado","overhang":1},A("escada[facing=north]",*[(cx+i,1,cz+5) for i in (-1,0,1)]),A("escada[facing=south]",*[(cx+i,1,cz-5) for i in (-1,0,1)]),A(f"{l}_stairs[facing=west]",(cx-3,2,cz)),A(f"{l}_stairs[facing=east]",(cx+3,2,cz)),A("lantern[hanging=true]",(cx,5,cz)),A("telhado",(cx,6,cz)),
      {"type":"cylinder","center":[x0+7,0,z0+6],"radius":4,"height":1,"block":"water"},{"type":"cylinder","center":[x0+7,-1,z0+6],"radius":4,"height":1,"block":"clay"},A("lily_pad",(x0+6,1,z0+5),(x0+9,1,z0+7)),
      *[{"type":"tree","kind":t["arvores"][i%3],"at":[x,1,z],"seed":i} for i,(x,z) in enumerate(((x0+4,z1-4),(x1-4,z0+4),(x1-5,z1-5),(x0+11,z1-8)))],
      *[A(f"{l}_stairs[facing=north]",(cx+3,1,z),(cx+4,1,z)) for z in (z0+5,z1-5)],*luz((cx-2,z0+3),(cx+2,z0+3),(cx-2,z1-3),(cx+2,z1-3),(x0+3,cz+2),(x1-3,cz-2))]}]
    gente += [(cx,2,cz+1,0,"jardineiro"),(cx+5,1,z0+7,0,"crianca")]; letreiros.append((cx,3,z1+1,"Jardim Real"))
    # labirinto: corredores de 1 com cercas de folhas, sorteado e sempre com saída
    x0,z0,x1,z1 = lab; n,mz = 15,14; cel = {(0,0)}; pilha=[(0,0)]; vao=set()
    while pilha:
        a,b = pilha[-1]; v = [(a+i,b+j) for i,j in ((1,0),(-1,0),(0,1),(0,-1)) if 0<=a+i<n and 0<=b+j<mz and (a+i,b+j) not in cel]
        if not v: pilha.pop(); continue
        q = rng.choice(v); cel.add(q); vao.add((a+q[0]+1,b+q[1]+1)); pilha.append(q)
    folha = "spruce_leaves[persistent=true]" if t["perfil"] else "azalea_leaves[persistent=true]"
    muro = [(x0+i,z0+j) for i in range(2*n+1) for j in range(2*mz+1) if not ((i%2 and j%2) or (i,j) in vao or (i,j) in ((1,0),(2*n-1,2*mz)))]
    ops += [{"id":"labirinto","type":"group","operations":[B([x0,0,z0],[x0+2*n,0,z0+2*mz],"chao"),A(folha,*[(x,y,z) for x,z in muro for y in (1,2,3)]),A("lantern",*[(x,4,z) for x,z in muro[::23]])]}]
    pontos.append((x0+n,1,z0+mz//2*2+1,"tesouro2","decorated_pot","")); letreiros.append((x0+1,5,z0-1,"Labirinto")); gente.append((x0+4,1,z0-1,180,"crianca"))
    # xadrez gigante, palco e brinquedos
    x0,z0,x1,z1 = xad
    ops += [{"id":"festa","type":"group","operations":[*cerca(xad,((x0+15,z0),(x1,z0+14),(x0,z0+14))),B([x0+1,0,z0+1],[x1-1,0,z1-1],"grama"),S("for(let i=0;i<8;i++)for(let j=0;j<8;j++)set(args.x+i,0,args.z+j,(i+j)%2?'black_concrete':'white_concrete')","xadrez",x=x0+3,z=z0+4),
      *[A(b,(x0+3+i,1,z0+4+j)) for i in range(8) for j,b in ((0,"quartz_pillar"),(1,"diorite_wall"),(6,"polished_blackstone_wall"),(7,"polished_blackstone"))],
      B([x0+15,1,z1-8],[x1-3,1,z1-2],"madeira"),A("escada[facing=south]",*[(x,1,z1-9) for x in range(x0+18,x0+24)]),*[A("note_block",(x,2,z1-4)) for x in range(x0+17,x1-4,2)],A("jukebox",(x0+16,2,z1-6)),B([x0+15,2,z1-2],[x1-3,6,z1-2],"la"),
      *[A(f"{l}_stairs[facing=north]",(x,1,z)) for x in range(x0+17,x1-3,2) for z in (z1-14,z1-17)],*luz((x0+13,z0+3),(x0+13,z1-3),(x1-3,z0+3))]}]
    gente += [(x0+20,2,z1-6,180,"bardo"),(x0+19,1,z1-15,0,"crianca")]; letreiros.append((x0+15,4,z0-1,"Praça de Festas"))
    # parque dos dragões: ninho, ossos e poleiros
    x0,z0,x1,z1 = dra; cx,cz = (x0+x1)//2,(z0+z1)//2
    ops += [{"id":"parque_dragoes","type":"group","operations":[*cerca(dra,((cx,z0),(x0,cz),(x1,cz))),{"id":"n","type":"group","offset":[cx,0,cz+2],"operations":[S(NINHO,"nn")]},*luz((x0+3,z0+3),(x1-3,z0+3),(x0+3,z1-3),(x1-3,z1-3)),*[A(f"{l}_stairs[facing=south]",(x,1,z0+3)) for x in (cx-6,cx-5,cx+5,cx+6)]]}]
    gente += [(cx+4,1,z0+2,0,"tratador"),(cx-8,1,z0+4,0,"crianca")]; letreiros.append((cx,4,z0-1,"Parque dos Dragões"))
    # praça central com monumento, feira e postes
    for i,(x,z) in enumerate(((-15,9),(-15,27),(11,9),(11,27))): ops.append({"type":"place","component":"barraca","at":[x,1,z]}); gente.append((x+2,1,z+1,0,"feirante"))
    ops += [{"id":"monumento","type":"group","offset":[0,0,20],"operations":[{"type":"cylinder","center":[0,1,0],"radius":7,"height":1,"block":"friso","hollow":True},{"type":"cylinder","center":[0,1,0],"radius":6,"height":1,"block":"water"},{"type":"cylinder","center":[0,1,0],"radius":3,"height":3,"block":"base"},
      S(DRAGAO,"dragao")]}]
    pontos += [(0,1,28,"poco","gilded_blackstone","Fonte dos Desejos"),(9,1,34,"warp","lodestone","Pedra de Viagem")]
    postes = [(s*6,z) for s in (-1,1) for z in (-12,44,56,68,80,92,104)]+[(x,s) for x in (-104,-92,-70,-58,-30,30,58,70,92,104) for s in (15,25)]
    ops.append({"id":"postes","type":"group","operations":luz(*[p for p in postes if ocup.get(p) != 2 and (ocup.get(p) is None)])})
    # muralha da cidade, torres e três portões
    ops.append(S("""const M=args.m; for(let x=-M-3;x<=M+3;x++)for(let z=-M-3;z<=M+3;z++){const d=Math.hypot(x,z); if(d<M-.5||d>=M+2.5)continue; const fora=d>=M+1.5; box([x,-6,z],[x,10,z],fora&&d<M+2.5&&Math.floor((Math.atan2(z,x)+Math.PI)*M/7)%2?'base':'parede'); set(x,10,z,'friso');
      if(fora){set(x,11,z,'parede'); if(Math.floor((Math.atan2(z,x)+Math.PI)*M/2)%2)set(x,12,z,'parede')} if(d<M+.5&&Math.floor((Math.atan2(z,x)+Math.PI)*M/9)%4===0&&Math.floor((Math.atan2(z,x)+Math.PI)*M)%9===0)set(x,11,z,'lantern')}""","muralha",m=M))
    for a in range(0,360,30):
        x,z = round((M+1)*cos((a+15)*pi/180)),round((M+1)*sin((a+15)*pi/180)); ops.append({"type":"place","component":"torre_cidade","at":[x,0,z]})
    def portao(x,z,lado):
        at = (x,z); g = [B([-7,-4,-3],[7,15,4],"parede"),B([-4,1,-4],[4,7,5],"air"),{"type":"arch","from":[-5,5,-3],"to":[5,11,4],"block":"friso","style":"pointed","rise":4,"cut":True},B([-4,0,-4],[4,0,5],"chao"),B([-4,7,1],[4,10,1],"iron_bars"),
          {"type":"roof","shape":"gable","axis":"x","from":[-7,16,-3],"to":[7,16,4],"block":"telhado","pitch":1,"overhang":1,"gable":"parede"},*[A(f"{f}_wall_banner[facing=south]",(i,9,5)) for i in (-6,6)],*[{"type":"place","component":"torre_portao","at":[i,0,1]} for i in (-11,11)]]
        ops.append({"id":f"portao{lado}","type":"group","offset":[x,0,z],"rotate":LADO[lado],"operations":g})
    portao(0,M,"S"); comp["portal"]={"operations":[]}
    for lado,x in (("W",-M),("E",M)): portao(x,20,lado)
    gente += [(-6,1,M-6,180,"guarda"),(6,1,M-6,180,"guarda"),(-108,1,24,180,"guarda"),(108,1,24,180,"guarda")]
    # castelo e torre-mor atrás da menagem
    ops += [B([-50,-2,CZ-36],[50,H,CZ+36],"base")|{"id":"platô"},B([-49,H,CZ-35],[49,H,CZ+35],"chao"),B([-50,H+1,CZ-36],[50,H+1,CZ+36],f"cobblestone_wall" if t["perfil"] else "sandstone_wall",walls=True),B([-8,H+1,CZ+36],[8,H+1,CZ+36],"air"),
      *[B([-8,H-k,CZ+36+k],[8,H-k,CZ+36+k],"escada[facing=north]") for k in range(H)],*[B([-8,0,CZ+36+k],[8,H-k-1,CZ+36+k],"base") for k in range(H)],
      *[{"type":"place","component":"torre_mor","at":[x,H,CZ-35]} for x in (-21,21)],{"id":"castelo","type":"place","component":"castelo","at":[0,H,CZ]}]
    comp["castelo"] = castelo(t)
    pontos += [(x,y+H,z+CZ,a,b,s) for x,y,z,a,b,s in CASTELO_PONTOS(t)]; gente += [(x,y+H if z<37 else 1,(z+CZ) if z<37 else z+CZ+6,g,p) for x,y,z,g,p in CASTELO_GENTE]
    # fora dos muros: estrada, cais, campos e matas
    fora = [S("""for(let z=args.m;z<=172;z++){const y=Math.max(-10,Math.min(0,-Math.round((z-128)*.45)));for(let x=-3;x<=3;x++){box([x,y+1,z],[x,y+5,z],'air');box([x,y-3,z],[x,y,z],'chao')}}""","estrada",m=M+5),
      B([-4,-11,150],[4,-11,186],l+"_planks"),*[B([x,-18,z],[x,-10,z],"viga") for x in (-4,4) for z in range(152,187,8)],*[A("lantern",(x,-9,z)) for x in (-4,4) for z in range(152,187,8)],{"id":"navio","type":"group","offset":[13,-13,172],"operations":[S(NAVIO,"nv")]}]
    mata = [{"id":f"mata{i}","type":"scatter","from":[a,-9,b],"to":[c,40,d],"on":["grass_block","podzol","moss_block","coarse_dirt","sand","snow_block"],"tree":t["arvores"][i%3],"density":.012,"spacing":7} for i,(a,b,c,d) in enumerate(((-165,-120,-128,120),(128,-120,165,120),(-125,-165,125,-128),(-120,128,-14,160),(32,128,120,160)))]
    return t, dict(comp), [S(TERRA_NOVA,"terreno",monte=t["monte"],duna=0 if t["perfil"] else 1), S("for(const [x,z] of args.p)set(x,0,z,'chao')","ruas",p=[list(p) for p in {*ruas_pts,*trilhos} if hypot(*p)<M]), *fora[:1], *ops, *fora[1:],
      {"id":"flores","type":"scatter","from":[-150,-9,-150],"to":[150,3,150],"on":["grass_block"],"block":"flora","density":.1}, *mata,
      {"id":"pontos","type":"group","operations":[A(b,(x,y,z)) for x,y,z,_,b,_ in pontos]}], pontos, gente, letreiros, len(casas)

DRAGAO = """const P='friso',O='base'; for(let i=0;i<=26;i++){const t=i/26,a=t*Math.PI*2.4,r=3-t*1.2,x=Math.round(Math.cos(a)*r),z=Math.round(Math.sin(a)*r),y=4+Math.round(t*13);sphere({center:[x,y,z],radius:1.7-t*.5,block:P})}
 sphere({center:[1,18,2],radius:2,block:P}); box([0,17,4],[2,18,7],P); set(0,19,4,'sea_lantern'); set(2,19,4,'sea_lantern'); line([0,20,1],[-1,23,-1],O); line([2,20,1],[3,23,-1],O);
 for(const s of[-1,1])for(let i=0;i<=9;i++){const top=14+Math.round(Math.sin(i/9*Math.PI*.8)*6); for(let k=0;k<=7-Math.floor(i*.5);k++)set(s*(3+i),top-k,-Math.floor(k/3),k===0||i%3===0?O:'la')}"""
TERRA_NOVA = """const suave=t=>{t=Math.min(1,Math.max(0,t));return t*t*(3-2*t)}; const R=170;
for(let x=-R;x<=R;x++)for(let z=-R;z<=R;z++){const d=Math.hypot(x,z); if(d>R)continue; const n=fbm(x/26,0,z/26); let h=-Math.round(19*suave((d+n*12-130)/34));
 if(args.monte&&z<-20&&d>124){const v=suave((d-124)/12)*(1-suave((d-152)/17))*suave((-20-z)/50); h+=Math.round(v*(34+n*46+fbm(x/8,3,z/8)*8))} if(args.duna&&d>126&&d<158)h+=Math.round(Math.max(0,fbm(x/18,5,z/12))*9);
 const alto=h>4, t=h<=-11?'areia':alto?(h>20+n*8?'pico':'monte'):'grama'; box([x,-26,z],[x,h-1,z],alto||h<-11?'monte':'dirt'); set(x,h,z,t); if(h<-13)box([x,h+1,z],[x,-13,z],'water')}"""

def req(u,d=None):
    try: return urllib.request.urlopen(urllib.request.Request("http://127.0.0.1:8765"+u,json.dumps(d).encode() if d else None,{"content-type":"application/json"}),timeout=100).read()
    except urllib.error.HTTPError as e: print(e.code,e.read().decode()[:4000]); sys.exit(1)

if __name__ == "__main__":
    vistas = [a[6:] for a in sys.argv[1:] if a.startswith("vista=")]; quais = [a for a in sys.argv[1:] if a in TEMAS] or list(TEMAS)
    for nome in quais:
        t, comp, ops, pontos, gente, letreiros, ncasas = cidade(nome); l = t["lenho"]
        pal = {**t["paleta"],"madeira":f"{l}_planks","viga":f"stripped_{l}_log","chao":{"mix":{"cobblestone":3,"gravel":2,"andesite":3,"stone":1} if t["perfil"] else {"smooth_sandstone":4,"cut_sandstone":2,"sand":1},"scale":2},"areia":{"mix":{"gravel":2,"sand":3},"scale":3},"lona":t["paleta"]["la"],
          "domo":{"mix":{"waxed_cut_copper":4,"waxed_exposed_cut_copper":2},"scale":3},"rocha":t["paleta"]["monte"],"casco":{"mix":{"dark_oak_planks":4,"spruce_planks":1},"scale":3},"ninho":{"mix":{"hay_block":4,"moss_block":1,"coarse_dirt":1},"scale":2},"ovo":{"mix":{"light_blue_concrete":3,"lapis_block":1,"prismarine_bricks":1},"scale":2},"trilha":"gravel",
          "flora":{"mix":{"short_grass":12,"fern":3,"poppy":1,"dandelion":1,"cornflower":2,"oxeye_daisy":1}}}
        feito = json.loads(req("/api/build",{"spec":{"name":t["titulo"],"minecraftVersion":"26.3","seed":t["seed"],"palette":pal,"components":comp,"operations":ops}})); print(nome,ncasas,"casas;",len(gente),"moradores;",len(pontos),"pontos;",feito["summary"][:500])
        open(nome+".schem","wb").write(req("/api/export/schem"))
        json.dump({"origem":feito["build"]["origin"],"pontos":pontos,"gente":gente,"letreiros":letreiros},open(nome+".json","w",encoding="utf-8"),ensure_ascii=False)
        for v in vistas: open(f"/e/moddedmc/prints/{nome}-{v}.png".replace("/e/","E:/"),"wb").write(req("/api/render.png?size=1400&views="+v)); print("imagem",nome,v)
