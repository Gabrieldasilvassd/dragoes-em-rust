"""Projeto do reino. Precisa do VibeSchem aberto em 127.0.0.1:8765; grava reino.schem e reino.json, que o gerar.py usa."""
import json,os,urllib.request,sys
os.chdir(os.path.dirname(os.path.abspath(__file__)))
S=lambda code,id,**a:{"id":id,"type":"script","code":code,"args":a}
B=lambda a,b,k,**e:{"type":"box","from":a,"to":b,"block":k,**e}
A=lambda k,*at:{"type":"blocks","block":k,"at":[list(p) for p in at]}
ANEL="const {r,y}=args; for(let x=-r;x<=r;x++)for(let z=-r;z<=r;z++){const d=Math.hypot(x,z); if(d>=r+.5||d<r-.5)continue; const f=Math.abs(x)>=Math.abs(z)?(x>0?'west':'east'):(z>0?'north':'south'); set(x,y,z,`stone_brick_stairs[half=top,facing=${f}]`);}"
AMEIA="const {r,y}=args; for(let x=-r;x<=r;x++)for(let z=-r;z<=r;z++){const d=Math.hypot(x,z); if(d>=r+.5||d<r-.5)continue; set(x,y,z,'parede'); if(Math.floor((Math.atan2(z,x)+Math.PI)*r/1.6)%2===0)set(x,y+1,z,'parede');}"
def torre(r,h,perfil,gal=4):
    return {"operations":[
        {"type":"cylinder","center":[0,-6,0],"radius":r+2,"height":7,"block":"base"},
        {"type":"cylinder","center":[0,1,0],"radius":r+2,"radiusTop":r,"height":4,"block":"base"},
        {"type":"cylinder","center":[0,5,0],"radius":r,"height":h-5,"block":"parede","hollow":True},
        {"type":"cylinder","center":[0,h//2,0],"radius":r,"height":1,"block":"friso","hollow":True},
        {"type":"group","symmetry":{"x":0,"z":0},"operations":[B([0,8,-r],[0,10,-r],"air"),B([-r,h//2+4,0],[-r,h//2+6,0],"vidro"),B([0,h//2+4,-r],[0,h//2+6,-r],"vidro")]},
        S(ANEL,"c",r=r+1,y=h),
        {"type":"cylinder","center":[0,h,0],"radius":r,"height":1,"block":"madeira"},
        {"type":"cylinder","center":[0,h+1,0],"radius":r+1,"height":gal,"block":"parede","hollow":True},
        {"type":"cylinder","center":[0,h+gal,0],"radius":r+1,"height":1,"block":"friso","hollow":True},
        {"type":"group","symmetry":{"x":0,"z":0},"operations":[B([-1,h+2,-r-1],[1,h+3,-r-1],"vidro"),B([-r-1,h+2,-1],[-r-1,h+3,1],"vidro")]},
        {"type":"roof","shape":"cone","center":[0,h+gal+1,0],"radius":r+1,"block":"telhado","profile":perfil,"overhang":1,"ridge":"lightning_rod"}]}
casa={"operations":[B([0,-3,0],[8,0,6],"base"),B([0,1,0],[8,3,6],"parede",walls=True),B([1,1,1],[7,3,5],"air"),
 B([-1,4,-1],[9,4,7],"viga"),B([-1,5,-1],[9,8,7],"reboco",walls=True),B([0,5,0],[8,8,6],"air"),
 *[B([x,5,z],[x,8,z],"viga") for x in(-1,4,9) for z in(-1,7)],
 {"type":"roof","shape":"gable","axis":"x","from":[-1,9,-1],"to":[9,9,7],"block":"telhado_casa","pitch":1.5,"overhang":1,"gable":"reboco","eaves":"spruce_stairs"},
 A("spruce_door[facing=north]",(4,1,6)),B([1,2,6],[2,2,6],"vidro"),B([6,2,6],[7,2,6],"vidro"),B([1,6,7],[2,7,7],"vidro"),B([6,6,7],[7,7,7],"vidro"),
 A("spruce_trapdoor[open=true,facing=south]",(0,6,8),(0,7,8),(3,6,8),(3,7,8),(5,6,8),(5,7,8),(8,6,8),(8,7,8)),
 A("lantern[hanging=true]",(3,3,7),(5,3,7)),B([7,5,2],[8,17,3],"bricks"),A("campfire[lit=true]",(7,18,2),(8,18,3))]}
barraca={"operations":[*[B([x,0,z],[x,2,z],"spruce_fence") for x in(0,4) for z in(0,3)],B([0,3,0],[4,3,3],"lona"),B([0,4,1],[4,4,2],"lona"),B([1,0,3],[3,0,3],"barrel[facing=up]"),A("lantern[hanging=true]",(2,2,1))]}
TERRA="""const suave=t=>{t=Math.min(1,Math.max(0,t));return t*t*(3-2*t)};
const plano=(x,z,cx,cz,r,f)=>1-suave((Math.hypot(x-cx,z-cz)-r)/f);
for(let x=-146;x<=146;x++)for(let z=-96;z<=196;z++){
 const c=Math.hypot(x,z-50); if(c>146)continue;
 const n=fbm(x/28,0,z/28), costa=c+n*22;
 let h=-10+Math.round(fbm(x/22,5,z/22)*3.2);
 const chato=Math.max(plano(x,z,0,92,34,14),plano(x,z,82,66,30,8),plano(x,z,-62,118,26,10),plano(x,z,66,130,14,8),plano(x,z,0,150,20,10),plano(x,z,72,104,12,6));
 h=Math.round(h*(1-chato)-10*chato);
 const d=Math.max(Math.hypot(x,z)*.93,Math.max(Math.abs(x),Math.abs(z))*.98)+fbm(x/14,0,z/14)*5;
 const m=1-suave((d-37)/19); h=Math.round(h*(1-m));
 const p=Math.hypot(x+88,z-22)+fbm(x/9,3,z/9)*9, alto=p<13?34:34-(p-13)*1.28; const pico=p<44&&alto>h; if(pico)h=Math.round(alto+(p<13?0:fbm(x/5,7,z/5)*3));
 const praia=suave((costa-116)/14); h=Math.round(h*(1-praia)-21*praia);
 const est=(Math.abs(x)<=3&&z>30&&z<172); if(est)h=Math.max(-10,Math.min(0,Math.round(-(z-37)*.38)));
 const rad=z<60?0:Math.abs(z-92)<=2&&x>-62&&x<84?1:0, rad2=Math.abs(x-66)<=1&&z>92&&z<126, rad3=Math.abs(x+62)<=1&&z>92&&z<112||(z<72&&z>28&&x<-2&&x>-46&&Math.abs((x+3)*43-(z-72)*41)<100), praca=Math.hypot(x,z-92)<17;
 const ing=(m>.12&&m<.93)||pico, topo=est||((rad||rad2||rad3||praca)&&h>-13)?'chao':h<=-12?'areia':pico&&h>26?'pico':ing&&noise(x/6,1,z/6)>(pico?-.22:.16)?'rocha':'grama';
 box([x,-26,z],[x,h-1,z],pico||h<-12?'rocha':'dirt'); set(x,h,z,topo); if(h<-13)box([x,h+1,z],[x,-13,z],'water');}"""
MURO="""const R=30; for(let i=-R;i<=R;i++){for(const s of[-1,1]){for(const [x,z,dx,dz] of[[i,s*R,0,s],[s*R,i,s,0]]){ for(let y=1;y<=3;y++)set(x+dx,y,z+dz,'base');
 if(((i%8)+8)%8===4){for(let y=1;y<=9;y++)set(x+dx,y,z+dz,'parede'); set(x+dx,10,z+dz,`stone_brick_stairs[facing=${dx?(dx>0?'west':'east'):(dz>0?'north':'south')}]`)}
 else set(x+dx,12,z+dz,`stone_brick_stairs[half=top,facing=${dx?(dx>0?'west':'east'):(dz>0?'north':'south')}]`);
 set(x+dx,13,z+dz,'parede'); if(((i%3)+3)%3!==2)set(x+dx,14,z+dz,'parede'); if(((i%10)+10)%10===0)set(x+dx,15,z+dz,'lantern'); }}}"""

from math import cos,sin,pi
P=-10
def ponto(b,at): return A(b,at)
ARENA="""const R=24; for(let x=-R-3;x<=R+3;x++)for(let z=-R-3;z<=R+3;z++){const d=Math.hypot(x,z), porta=Math.abs(x)<=2&&z>0||Math.abs(z)<=2&&x<0;
 if(d<14.5){set(x,0,z,'areia_arena');continue}
 if(d>=R+.5)continue; const n=Math.floor((d-14.5)/1.5); if(porta){set(x,0,z,'chao');if(d>14.5)box([x,1,z],[x,4,z],'air');if(d>14.5&&n>=3)set(x,5,z,'friso');continue}
 const alt=d>=R-1.2?11:Math.min(6,2+n); box([x,0,z],[x,alt,z],d>=R-1.2||d<16?'parede':'arquib');
 if(d>=R-1.2&&Math.floor((Math.atan2(z,x)+Math.PI)*R/2.2)%2===0)set(x,12,z,'parede');
 if(d>=R-1.2){const a=((Math.atan2(z,x)+Math.PI)*12/Math.PI)%1; if(a>.35&&a<.65)box([x,8,z],[x,9,z],'air')}}
 for(const [x,z] of[[13,0],[0,-13],[9,9],[-9,9],[9,-9],[-9,-9]]){box([x,1,z],[x,3,z],'cobblestone_wall');set(x,4,z,'lantern')}"""
CASAS="""for(const [x,z,r,k] of args.l){place(k||'casa',[x,args.p+0,z],{rotate:r})}"""
taverna={"operations":[B([0,-3,0],[16,0,11],"base"),B([0,1,0],[16,4,11],"parede",walls=True),B([1,1,1],[15,4,10],"air"),B([1,0,1],[15,0,10],"spruce_planks"),
 B([-1,5,-1],[17,5,12],"viga"),B([-1,6,-1],[17,9,12],"reboco",walls=True),B([0,6,0],[16,9,11],"air"),*[B([x,6,z],[x,9,z],"viga") for x in(-1,5,11,17) for z in(-1,12)],
 {"type":"roof","shape":"gable","axis":"x","from":[-1,10,-1],"to":[17,10,12],"block":"telhado_casa","pitch":1.5,"overhang":1,"gable":"reboco","eaves":"spruce_stairs"},
 B([7,1,11],[9,3,11],"air"),*[B([x,2,11],[x+2,3,11],"vidro") for x in(2,12)],*[B([x,7,12],[x+2,8,12],"vidro") for x in(1,7,13)],
 B([11,1,2],[11,1,7],"dark_oak_planks"),A("barrel[facing=up]",(14,1,2),(14,1,3),(14,2,2),(14,1,5)),
 *[A("spruce_fence",(x,1,z)) for x in(3,7) for z in(3,7)],*[A("spruce_pressure_plate",(x,2,z)) for x in(3,7) for z in(3,7)],
 *[A("spruce_stairs[facing=west]",(x-1,1,z)) for x in(3,7) for z in(3,7)],*[A("spruce_stairs[facing=east]",(x+1,1,z)) for x in(3,7) for z in(3,7)],
 A("lantern[hanging=true]",(5,4,5),(10,4,5),(6,4,12),(10,4,12)),B([14,1,9],[15,19,10],"bricks"),A("campfire[lit=true]",(14,20,9),(15,20,10)),A("jukebox",(1,1,1)),B([1,1,9],[1,2,10],"bookshelf")]}
salao={"operations":[B([0,-3,0],[12,0,10],"base"),B([0,1,0],[12,6,10],"parede",walls=True),B([1,1,1],[11,6,9],"air"),B([1,0,1],[11,0,9],"polished_andesite"),
 *[B([x,1,z],[x,6,z],"friso") for x in(0,6,12) for z in(0,10)],{"type":"roof","shape":"gable","axis":"x","from":[0,7,0],"to":[12,7,10],"block":"telhado","pitch":1.5,"overhang":1,"gable":"parede","eaves":"stone_brick_stairs"},
 B([5,1,10],[7,3,10],"air"),*[B([x,2,10],[x+1,4,10],"vidro") for x in(2,9)],A("lantern[hanging=true]",(3,6,5),(9,6,5)),B([2,1,3],[10,1,3],"dark_oak_planks")]}
forja={"operations":[B([0,-3,0],[12,0,9],"base"),B([0,1,0],[12,4,0],"parede"),B([0,1,0],[0,4,9],"parede"),*[B([x,1,9],[x,4,9],"viga") for x in(4,8,12)],B([12,1,4],[12,4,4],"viga"),
 {"type":"roof","shape":"gable","axis":"x","from":[0,5,0],"to":[12,5,9],"block":"telhado_casa","pitch":1,"overhang":1,"gable":"viga"},B([2,1,1],[5,3,2],"bricks"),A("lava",(3,1,2),(4,1,2)),A("iron_bars",(3,1,3),(4,1,3)),B([3,4,1],[4,13,2],"bricks"),
 A("anvil",(8,1,3)),A("smithing_table",(10,1,1)),A("grindstone[face=floor]",(8,1,6)),A("blast_furnace[facing=south]",(7,1,1),(8,1,1)),A("water_cauldron[level=3]",(6,1,5)),A("lantern[hanging=true]",(8,4,9))]}
moinho={"operations":[{"type":"cylinder","center":[0,-4,0],"radius":6,"radiusTop":5,"height":7,"block":"base"},{"type":"cylinder","center":[0,3,0],"radius":5,"radiusTop":4,"height":12,"block":"reboco"},
 {"type":"roof","shape":"cone","center":[0,15,0],"radius":5,"block":"telhado_casa","profile":[1,1,2,2],"overhang":0},B([0,1,3],[0,3,6],"air"),B([0,8,-5],[0,9,-5],"vidro"),B([0,12,4],[0,12,7],"viga"),
 S("for(const [dx,dy] of[[1,1],[1,-1],[-1,1],[-1,-1]])for(let i=1;i<=9;i++){set(dx*i,12+dy*i,7,'spruce_fence'); if(i>2){set(dx*i-dx,12+dy*i,7,'white_wool'); if(i%2)set(dx*i-2*dx,12+dy*i,7,'white_wool')}}","velas")]}
mago={"operations":[{"type":"cylinder","center":[0,-5,0],"radius":7,"radiusTop":5,"height":10,"block":"base"},{"type":"cylinder","center":[0,5,0],"radius":4,"height":28,"block":"mago","hollow":True},{"type":"cylinder","center":[0,1,0],"radius":3,"height":32,"block":"air"},
 {"type":"cylinder","center":[0,0,0],"radius":4,"height":1,"block":"polished_deepslate"},{"type":"cylinder","center":[0,30,0],"radius":7,"height":1,"block":"mago"},S(ANEL,"c",r=6,y=29),{"type":"cylinder","center":[0,31,0],"radius":7,"height":6,"block":"mago","hollow":True},{"type":"cylinder","center":[0,31,0],"radius":6,"height":6,"block":"air"},
 {"type":"group","symmetry":{"x":0,"z":0},"operations":[B([-1,32,-7],[1,35,-7],"purple_stained_glass_pane"),B([-7,32,-1],[-7,35,1],"purple_stained_glass_pane"),B([0,15,-4],[0,17,-4],"purple_stained_glass_pane")]},
 {"type":"roof","shape":"cone","center":[0,37,0],"radius":7,"block":"telhado_mago","profile":[1,1,1.5,2,2,3,3,4],"overhang":1,"ridge":"lightning_rod"},
 S("""for(let y=0;y<=30;y++){const a=y*Math.PI/5;for(let k=1;k<=3;k++){const x=Math.round(Math.cos(a)*k),z=Math.round(Math.sin(a)*k);set(x,y,z,'dark_oak_slab[type=bottom]');for(let u=1;u<=3;u++)if(y+u>30)set(x,y+u,z,'air')}set(0,y,0,'dark_oak_log')}""","escada"),
 B([0,1,4],[0,3,8],"air"),*[B([x,31,-5],[x,33,-5],"bookshelf") for x in(-3,-2,2,3)],A("enchanting_table",(4,31,0)),A("brewing_stand",(-4,31,0)),A("amethyst_cluster[facing=up]",(4,31,3),(-4,31,3)),A("soul_lantern",(0,31,-5),(1,1,6),(-1,1,6))]}
farol={"operations":[{"type":"cylinder","center":[0,-14,0],"radius":7,"radiusTop":5,"height":16,"block":"base"},{"type":"cylinder","center":[0,2,0],"radius":4,"radiusTop":3,"height":24,"block":"white_concrete"},{"type":"cylinder","center":[0,8,0],"radius":4,"height":4,"block":"red_concrete"},{"type":"cylinder","center":[0,17,0],"radius":3,"height":4,"block":"red_concrete"},
 {"type":"cylinder","center":[0,26,0],"radius":5,"height":1,"block":"friso"},{"type":"cylinder","center":[0,27,0],"radius":3,"height":4,"block":"vidro","hollow":True},B([-1,27,-1],[1,29,1],"sea_lantern"),{"type":"roof","shape":"cone","center":[0,31,0],"radius":4,"block":"red_nether_brick_stairs","profile":[1,1,2]}]}
NAVIO="""for(let z=-15;z<=15;z++){const w=Math.max(0,Math.round(5.4*Math.sqrt(1-Math.pow(Math.abs(z)/16,2.6)))),fim=z<-9?2:z>10?2:0;
 for(let x=-w;x<=w;x++){const b=Math.abs(x)===w; for(let y=-2;y<=2;y++){if(Math.abs(x)<=w-(y<0?-y:0))set(x,y,z,b||y===-2||y===2?'casco':'air')} if(b)box([x,3,z],[x,3+fim,z],'casco'); else if(fim)set(x,2+fim,z,'spruce_planks'); if(b)set(x,4+fim,z,'spruce_fence')}}
 for(const [mz,t] of[[-6,17],[5,20]]){box([0,3,mz],[0,3+t,mz],'viga'); for(const [y,l] of[[8,6],[14,4]]){box([-l,y+4,mz],[l,y+4,mz],'spruce_fence'); for(let x=-l;x<=l;x++)for(let q=0;q<4;q++)set(x,y+q,mz+(q===0||q===3?0:1),(Math.abs(x)<2&&q>0&&q<3)?'blue_wool':'white_wool')}}
 line([0,4,15],[0,9,22],'viga'); set(0,5,-13,'lantern'); set(0,5,13,'lantern');"""
NINHO="""for(let a=0;a<140;a++){const t=a*Math.PI/70; for(let k=0;k<3;k++){const r=7+k*.9; set(Math.round(Math.cos(t)*r),1+(k===1?1:0),Math.round(Math.sin(t)*r),chance(.6)?'dark_oak_log[axis=x]':'dark_oak_log[axis=z]')}}
 for(let x=-6;x<=6;x++)for(let z=-6;z<=6;z++)if(Math.hypot(x,z)<6.4)set(x,0,z,'ninho'); sphere({center:[-2,2,-2],radius:2,block:'ovo'}); sphere({center:[3,1,-1],radius:1,block:'ovo'});
 for(const [x,z] of[[11,0],[-11,0],[0,-11]]){for(let y=0;y<9;y++)box([Math.round(x*(1-y*.045)),y,Math.round(z*(1-y*.045))],[Math.round(x*(1-y*.045)),y,Math.round(z*(1-y*.045))],'bone_block');}"""
TRILHA="""let ant=null; for(let i=0;i<=560;i++){const t=i/560, a=.15+t*Math.PI*3.1, r=43-t*33; const x=Math.round(-88+Math.cos(a)*r), z=Math.round(22+Math.sin(a)*r), y=Math.round(-10+t*44); 
 for(let dx=-1;dx<=1;dx++)for(let dz=-1;dz<=1;dz++){box([x+dx,y+1,z+dz],[x+dx,y+4,z+dz],'air'); box([x+dx,y-2,z+dz],[x+dx,y,z+dz],'trilha')} if(i%40===0){set(x+1,y+1,z+1,'cobblestone_wall');set(x+1,y+2,z+1,'lantern')}}"""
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
