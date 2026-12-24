"""Projeto do reino. Precisa do VibeSchem aberto em 127.0.0.1:8765; grava reino.schem e reino.json, que o gerar.py usa."""
from pecas import *
extra=[S(NINHO,"n0")]
flamula=lambda x,y,z,c:A(f"{c}_wall_banner[facing=south]",(x,y,z))
# Blocos clicáveis: (x, y, z, ação do módulo, bloco, letreiro)
PONTOS=[(-7,-9,80,"missao","cartography_table","Quadro de Missões"),(26,-9,77,"banco","gold_block","Banco de Pedralva"),(-12,-9,102,"mercado","barrel[facing=up]","Mercado dos Jogadores"),
 (0,-9,97,"poco","gilded_blackstone","Fonte dos Desejos"),(-2,4,-17,"cla","fletching_table","Mesa dos Clãs"),
 (25,-9,109,"livro-1","chiseled_bookshelf[slot_0_occupied=true,slot_1_occupied=true,slot_4_occupied=true]",""),(28,-9,109,"livro-2","chiseled_bookshelf[slot_0_occupied=true,slot_2_occupied=true]","Biblioteca"),(31,-9,109,"livro-3","chiseled_bookshelf[slot_1_occupied=true,slot_5_occupied=true]",""),
 *[(x,y+1,z,"warp","lodestone","Pedra de Viagem") for x,y,z in((7,-9,80),(-5,1,20),(7,-9,157),(57,-9,62),(-88,35,33),(69,-9,120))],
 *[(x,y,z,f"reliquia-{i}","decorated_pot","") for i,(x,y,z) in enumerate(((-83,35,27),(68,21,133),(12,-10,181),(-50,-8,169),(102,-4,66),(-62,-9,107),(7,4,-20),(-5,1,-26)),1)]]
# Botões que disparam eventos do jogo: (x, y, z, nome, bloco, letreiro)
BOTOES=[(87,-8,76,"arena","stone_button[face=floor,facing=north]","Desafio da Arena"),(-88,36,27,"altar","polished_blackstone_button[face=floor,facing=north]","Altar da Tempestade"),
 (0,2,12,"fogos","stone_button[face=floor,facing=north]","Fogos do Reino"),(-4,2,25,"portao","stone_button[face=wall,facing=north]","Portão"),
 *[(78,-8,z,"alvo","target","Tiro ao Alvo" if z==104 else "") for z in(100,104,108)]]
SUPORTE="polished_deepslate"
INTERATIVO=[B([-9,-9,79],[-5,-7,79],"dark_oak_planks"),B([-10,-9,79],[-10,-6,79],"viga"),B([-4,-9,79],[-4,-6,79],"viga"),B([-10,-6,79],[-4,-6,80],"spruce_slab"),A("lantern",(-7,-5,79)),
 *[A(SUPORTE,(x,y-1,z)) for x,y,z,a,b,_ in PONTOS if a=="warp" or a in("reliquia-1","reliquia-2","reliquia-4")],A(SUPORTE,(-88,34,33)),
 *[A(SUPORTE,(x,y-1,z)) for x,y,z,n,b,_ in BOTOES if n in("arena","altar","fogos")],*[B([79,-9,z-1],[79,-7,z+1],"hay_block") for z in(100,104,108)],*[A("hay_block",(78,-9,z)) for z in(100,104,108)],B([68,-9,98],[68,-9,110],"spruce_fence"),
 B([23,-9,103],[23,-7,111],"bookshelf"),A("quartz_stairs[facing=south]",(-2,4,-20)),B([-3,4,-21],[-1,7,-21],"blue_wool"),
 *[A(b,(x,y,z)) for x,y,z,_,b,_ in PONTOS+BOTOES]]
spec={"name":"Reino de Eldravar","minecraftVersion":"26.3","seed":21,"palette":{
 "parede":{"mix":{"stone_bricks":8,"cracked_stone_bricks":2,"andesite":2,"mossy_stone_bricks":1},"scale":3},
 "base":{"mix":{"cobbled_deepslate":4,"cobblestone":3,"mossy_cobblestone":2},"scale":3},
 "friso":"polished_andesite","telhado":{"mix":{"blue_concrete_stairs":5,"blue_wool_stairs":2},"scale":3},"telhado_casa":{"mix":{"dark_oak_stairs":4,"spruce_stairs":1},"scale":3},
 "madeira":"spruce_planks","viga":"stripped_dark_oak_log","reboco":{"mix":{"white_terracotta":4,"calcite":3},"scale":2},"vidro":"yellow_stained_glass_pane",
 "chao":{"mix":{"cobblestone":3,"gravel":2,"andesite":3,"stone":1},"scale":2},"rocha":{"mix":{"stone":6,"andesite":3,"tuff":2,"cobblestone":1},"scale":4},
 "grama":{"mix":{"grass_block":14,"moss_block":2,"podzol":1},"scale":3},"areia":{"mix":{"gravel":2,"sand":3},"scale":3},"lona":"red_wool","areia_arena":{"mix":{"sand":5,"red_sand":1,"gravel":1},"scale":3},"arquib":{"mix":{"spruce_planks":3,"stone_bricks":2},"scale":2},
 "mago":{"mix":{"deepslate_bricks":6,"deepslate_tiles":2,"cracked_deepslate_bricks":1},"scale":3},"telhado_mago":{"mix":{"purple_concrete_stairs":4,"purple_wool_stairs":2},"scale":3},"casco":{"mix":{"dark_oak_planks":4,"spruce_planks":1},"scale":3},
 "ninho":{"mix":{"hay_block":4,"moss_block":1,"coarse_dirt":1},"scale":2},"ovo":{"mix":{"light_blue_concrete":3,"lapis_block":1,"prismarine_bricks":1},"scale":2},"trilha":{"mix":{"gravel":2,"cobblestone":3,"andesite":2},"scale":2},"pico":{"mix":{"snow_block":3,"stone":2,"andesite":1},"scale":3},
 "flora":{"mix":{"short_grass":12,"fern":3,"poppy":1,"dandelion":1,"cornflower":2,"oxeye_daisy":1}}},
 "components":{"torre":torre(5,20,[1,1,1.5,2,2,3,3]),"torre_portao":torre(4,18,[1,1.5,2,2,3,3]),"torre_mor":torre(7,42,[1,1,1.5,2,2,2.5,3,3,4],5),"torreta":torre(3,30,[1,2,2,3,3],3),"casa":casa,"taverna":taverna,"salao":salao,"forja":forja,"moinho":moinho,"mago":mago,"farol":farol,"barraca":barraca},
 "operations":[S(TERRA,"terreno"),
 B([-29,0,-29],[29,0,29],"chao")|{"id":"patio"},
 B([-30,-5,-30],[30,12,30],"parede",walls=True,thickness=3)|{"id":"muralha"},
 B([-28,12,-28],[28,12,28],"friso",walls=True,thickness=1)|{"id":"ronda"},S(MURO,"ameias"),
 {"id":"torres","type":"place","component":"torre","at":[30,0,30],"symmetry":{"x":0,"z":0}},
 {"id":"torres_lado","type":"place","component":"torreta","at":[30,-10,0],"symmetry":{"x":0}},
 {"id":"portao","type":"group","operations":[B([-6,0,26],[6,17,33],"parede"),B([-2,1,25],[2,7,34],"air"),{"type":"arch","from":[-3,6,25],"to":[3,10,34],"block":"friso","style":"pointed","rise":4,"cut":True},
  B([-2,5,32],[2,9,32],"iron_bars"),B([-3,12,33],[3,14,33],"friso"),B([-1,12,33],[1,14,33],"vidro"),
  {"type":"roof","shape":"gable","axis":"x","from":[-6,18,26],"to":[6,18,33],"block":"telhado","pitch":1.5,"overhang":1,"gable":"parede","eaves":"stone_brick_stairs"},
  B([-3,0,24],[3,0,37],"chao"),
  {"type":"place","component":"torre_portao","at":[-8,0,32]},{"type":"place","component":"torre_portao","at":[8,0,32]},
  flamula(-3,11,34,"blue"),flamula(3,11,34,"blue"),A("lantern",(-3,1,36),(3,1,36))]},
 {"id":"salao","type":"group","operations":[B([-15,-3,-24],[11,3,-6],"base"),B([-14,1,-23],[10,20,-7],"parede",walls=True,thickness=2),B([-12,1,-21],[8,20,-9],"air"),B([-12,3,-21],[8,3,-9],"madeira"),B([-12,11,-21],[8,11,-9],"madeira"),
  B([-14,11,-23],[10,11,-7],"friso",walls=True),B([-14,20,-23],[10,20,-7],"friso",walls=True),
  {"type":"group","repeat":{"count":6,"offset":[4,0,0]},"operations":[B([-12,4,-6],[-12,17,-6],"parede"),A("stone_brick_stairs[facing=north]",(-12,18,-6)),A("stone_brick_stairs[facing=north]",(-12,4,-5))]},
  {"type":"group","repeat":{"count":5,"offset":[4,0,0]},"operations":[B([-10,6,-7],[-10,9,-7],"vidro"),B([-10,14,-7],[-10,17,-7],"vidro"),B([-10,6,-8],[-10,9,-8],"air"),B([-10,14,-8],[-10,17,-8],"air")]},
  {"type":"group","repeat":{"count":3,"offset":[0,0,5]},"operations":[B([-14,6,-20],[-14,9,-20],"vidro"),B([-14,14,-20],[-14,17,-20],"vidro")]},
  {"type":"roof","shape":"gable","axis":"x","from":[-14,21,-23],"to":[10,21,-7],"block":"telhado","pitch":1.5,"overhang":1,"gable":"parede","eaves":"stone_brick_stairs","ridge":"polished_andesite"}]},
 {"id":"entrada","type":"group","operations":[B([-7,-2,-8],[3,3,-2],"base"),B([-6,1,-8],[2,15,-3],"parede"),B([-4,4,-8],[0,9,-4],"air"),{"type":"arch","from":[-5,8,-3],"to":[1,13,-3],"block":"friso","style":"pointed","rise":4,"cut":True},
  B([-3,13,-3],[-1,14,-3],"vidro"),{"type":"roof","shape":"gable","axis":"z","from":[-6,16,-14],"to":[2,16,-3],"block":"telhado","pitch":2,"overhang":1,"gable":"parede","eaves":"stone_brick_stairs"},
  *[B([-5,3-i,-1+i],[1,3-i,-1+i],"stone_brick_stairs[facing=north]") for i in range(3)],*[B([-5,1,-1+i],[1,2-i,-1+i],"base") for i in range(2)],
  B([-4,3,-8],[0,3,-2],"friso"),A("dark_oak_door[facing=north,hinge=left]",(-3,4,-7)),flamula(-6,9,-2,"blue"),flamula(2,9,-2,"blue"),A("lantern",(-6,4,-2),(2,4,-2))]},
 {"id":"torre_mor","type":"place","component":"torre_mor","at":[14,0,-18]},
 {"id":"torreta_oeste","type":"place","component":"torreta","at":[-15,0,-8]},{"id":"torreta_norte","type":"place","component":"torreta","at":[-15,0,-23]},
 {"id":"casa1","type":"place","component":"casa","at":[-26,0,14],"rotate":270},{"id":"casa2","type":"place","component":"casa","at":[-24,0,18]},
 {"id":"casa3","type":"place","component":"casa","at":[26,0,3],"rotate":90},{"id":"casa4","type":"place","component":"casa","at":[14,0,17]},
 {"id":"mercado","type":"group","operations":[{"type":"place","component":"barraca","at":[-11,1,5]},{"type":"place","component":"barraca","at":[-11,1,12]},{"type":"place","component":"barraca","at":[6,1,12]}]},
 {"id":"poco","type":"group","offset":[8,1,3],"operations":[{"type":"cylinder","center":[0,0,0],"radius":2,"height":2,"block":"base","hollow":True},B([-1,0,-1],[1,0,1],"water"),B([-2,2,0],[-2,3,0],"spruce_fence"),B([2,2,0],[2,3,0],"spruce_fence"),{"type":"roof","shape":"gable","axis":"x","from":[-2,4,-1],"to":[2,4,1],"block":"telhado_casa","overhang":1}]},

 S(TRILHA,"trilha"),{"id":"ninho","type":"group","offset":[-88,34,22],"operations":[S(NINHO,"n")]},
 {"id":"vila","type":"group","offset":[0,P,0],"operations":[
  {"type":"place","component":"taverna","at":[-33,0,74]},{"type":"place","component":"salao","at":[20,0,74]},{"type":"place","component":"forja","at":[-36,0,98]},{"type":"place","component":"salao","at":[34,0,112],"rotate":180},
  S(CASAS,"casas",p=0,l=[[38,79,0],[-48,77,0],[-46,100,180],[52,78,0],[-12,114,90],[-12,127,90],[-12,140,90],[12,122,270],[12,135,270],[24,130,0],[-28,130,0],[44,106,180]]),
  *[{"type":"place","component":"barraca","at":[x,1,z]} for x,z in((-14,82),(9,82),(-14,99),(9,99))],
  {"type":"cylinder","center":[0,1,92],"radius":5,"height":1,"block":"friso","hollow":True},{"type":"cylinder","center":[0,0,92],"radius":4,"height":1,"block":"base"},{"type":"cylinder","center":[0,1,92],"radius":4,"height":1,"block":"water"},B([0,1,92],[0,5,92],"parede"),A("sea_lantern",(0,6,92)),A("water",(1,5,92),(-1,5,92),(0,5,93),(0,5,91)),
  *[x for z in(100,112,124,136,148,160) for x in(B([-4,1,z],[-4,3,z],"spruce_fence"),B([4,1,z],[4,3,z],"spruce_fence"),A("lantern",(-4,4,z),(4,4,z)))],
  *[x for z in(48,58,68) for x in()],
  *[x for q in(-54,-20,20,40,54) for x in(B([q,1,89],[q,3,89],"spruce_fence"),A("lantern",(q,4,89)))]]},
 {"id":"arena","type":"group","offset":[82,P,66],"operations":[S(ARENA,"ar")]},
 {"id":"caminho_arena","type":"group","operations":[B([80,P,88],[84,P,93],"chao"),B([54,P,64],[59,P,68],"chao")]},
 {"id":"fazenda","type":"group","offset":[-62,P,118],"operations":[{"type":"place","component":"moinho","at":[0,0,-14],"rotate":0},
  S("""for(const [x0,z0,c] of args.l){for(let x=0;x<13;x++)for(let z=0;z<11;z++){const b=x===0||x===12||z===0||z===10; if(b){set(x0+x,0,z0+z,'spruce_log')}else if(x===6)set(x0+x,0,z0+z,'water');else{set(x0+x,0,z0+z,'farmland[moisture=7]');set(x0+x,1,z0+z,c)}}}""","campos",l=[[-22,-8,"wheat[age=7]"],[9,-8,"carrots[age=7]"],[-22,6,"potatoes[age=7]"],[-7,6,"wheat[age=7]"],[9,6,"beetroots[age=3]"]])]},
 {"id":"mago","type":"place","component":"mago","at":[66,P,130],"rotate":180},
 {"id":"porto","type":"group","offset":[0,-11,0],"operations":[B([-5,0,160],[5,0,196],"spruce_planks"),B([-26,0,168],[5,0,172],"spruce_planks"),*[B([x,-9,z],[x,1,z],"viga") for x,z in((-5,164),(5,164),(-5,172),(5,172),(-5,184),(5,184),(-5,192),(5,192),(-26,168),(-26,172),(-16,172),(-16,168))],
  *[A("lantern",(x,2,z)) for x,z in((-5,172),(5,172),(-5,192),(5,192),(-26,168),(-26,172))],B([-20,1,169],[-18,2,170],"barrel[facing=up]"),B([-14,1,168],[-12,1,170],"hay_block")]},
 {"id":"navio","type":"group","offset":[12,-13,180],"operations":[S(NAVIO,"nv")]},
 {"id":"farol","type":"place","component":"farol","at":[-50,-10,164]},
 {"id":"interativo","type":"group","operations":INTERATIVO},
 {"id":"limo","type":"replace","from":[-40,0,-40],"to":[40,5,40],"target":"stone_bricks","block":"mossy_stone_bricks","chance":0.2},
 *[{"id":f"mata{i}","type":"scatter","from":[a,-12,b],"to":[c,3,d],"on":["grass_block","podzol","moss_block"],"tree":k,"density":q,"spacing":e} for i,(a,b,c,d,k,q,e) in enumerate((
   (-60,-90,60,-38,"spruce",.02,6),(-60,-90,60,-38,"oak",.01,7),(38,-80,130,34,"spruce",.018,6),(38,-80,130,34,"birch",.012,6),(-135,64,-90,150,"spruce",.016,6),(-135,-40,-40,-20,"spruce",.018,6),
   (84,104,135,160,"cherry",.012,8),(30,142,62,175,"oak",.012,7),(-48,34,-10,60,"spruce",.012,7),(10,44,50,60,"oak",.012,7),(-40,146,-26,160,"oak",.01,7)))],
 {"id":"flores","type":"scatter","from":[-140,-12,-90],"to":[140,3,190],"on":["grass_block"],"block":"flora","density":0.16}]}
def req(u,d=None):
    try: return urllib.request.urlopen(urllib.request.Request("http://127.0.0.1:8765"+u,json.dumps(d).encode() if d else None,{"content-type":"application/json"}),timeout=100).read()
    except urllib.error.HTTPError as e: print(e.code,e.read().decode()[:4000]); sys.exit(1)
feito=json.loads(req("/api/build",{"spec":spec})); print(feito["summary"][:300])
open("reino.schem","wb").write(req("/api/export/schem"))
json.dump({"origem":feito["build"]["origin"],"pontos":PONTOS,"botoes":BOTOES},open("reino.json","w",encoding="utf-8"),ensure_ascii=False,indent=1)
for v in sys.argv[1:]: open(v+".png","wb").write(req("/api/render.png?size=1200&views="+v)); print("imagem",v)
