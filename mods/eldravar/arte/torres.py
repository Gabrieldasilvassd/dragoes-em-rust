"""As quatro dungeons: torres de vinte andares em ilhas no mar, com escadaria por dentro. Precisa do VibeSchem em 127.0.0.1:8765, como zonas.py.
`torres.py <torre>... vista=<iso|...> corte=<andar>`; andares, ângulos, grades e nichos seguem as mesmas contas de plantas.py e src/torres.rs."""
import sys
import plantas, zonas
from zonas import *
# Vale para todos os scripts: y do piso do andar n, onde começa a escada dele e a altura da casca numa coluna.
CONTAS = """const {tema,andares,grades,dados}=args; const base=-9, AND=11, N=20, TOPO=base+AND*N, giro=n=>-Math.PI/2+3.63*(n-1), piso=n=>base+AND*(n-1), dif=(a,b)=>{let d=(a-b)%(2*Math.PI); if(d>Math.PI)d-=2*Math.PI; if(d<-Math.PI)d+=2*Math.PI; return d};
const met=(x,z)=>tema==='sol'?Math.max(Math.abs(x),Math.abs(z)):tema==='gelo'?Math.max(Math.abs(x),Math.abs(z),(Math.abs(x)+Math.abs(z))*.7071):Math.hypot(x,z);
const casca=(x,z,m0)=>{const m=m0-27; if(m<=31)return TOPO; const a=Math.atan2(z,x);
 if(tema==='sol')return m<=34?piso(16):m<=37?piso(11):m<=41?piso(6):-99;
 if(tema==='gelo'){let y=m<=38?base+(38-m)/7*AND*N:-99; const c=Math.abs(dif(a*4,Math.PI/2*1))/4; if(c*m0<3.6&&m<44)y=Math.max(y,base+175*Math.pow(1-(m-31)/13,1.4)); return y}
 if(tema==='forja')return m<=42?base+190*Math.pow(1-(m-31)/11,2.3)+4:-99;
 let y=m<=35?base+(m<=33?44:22):-99; const c=Math.abs(dif(a*12,Math.PI))/12; if(c*m0<2.6&&m<42)y=Math.max(y,base+165*Math.pow(1-(m-31)/11,.8)); return y};
"""
ILHOTA = CONTAS + """const R=108, suave=t=>{t=Math.min(1,Math.max(0,t));return t*t*(3-2*t)};
for(let x=-R-6;x<=R+6;x++)for(let z=-R-6;z<=R+6;z++){const d=Math.hypot(x,z)+fbm(x/18,0,z/18)*11; if(d>R)continue; const chato=1-suave((Math.hypot(x,z)-82)/8), porta=Math.hypot(x,z-81)<14, p=suave((d-89)/17);
 let h=-9+Math.round((1-chato)*Math.max(0,fbm(x/10,3,z/10)+.25)*9*(1-p)-p*17); if(porta)h=-9; box([x,-30,z],[x,h-3,z],'rocha');box([x,h-2,z],[x,h-1,z],'terra');set(x,h,z,h<-12?'rocha':'grama'); if(h<-13)box([x,h+1,z],[x,-13,z],'water')}"""
TORRE = CONTAS + """const RR=73; const S=new Map(), k=(x,z)=>x*200+z, topo=(x,z)=>S.get(k(x,z))??-99;
for(let x=-RR;x<=RR;x++)for(let z=-RR;z<=RR;z++){const m=met(x,z), y=Math.min(TOPO,Math.round(casca(x,z,m))); if(y<base)continue; S.set(k(x,z),y); box([x,-20,z],[x,y,z],'parede'); box([x,-20,z],[x,Math.min(y,base+3),z],'base')}
const viz=[[1,0],[-1,0],[0,1],[0,-1]], beira=(x,z,y)=>topo(x,z)>=y&&viz.some(([a,b])=>topo(x+a,z+b)<y);
// cada andar aparece por fora; a cada cinco, uma varanda com ameias
for(let n=1;n<=N;n++)for(let x=-RR;x<=RR;x++)for(let z=-RR;z<=RR;z++){const y=piso(n)+AND, m=Math.hypot(x,z); if(m<56)continue; if(beira(x,z,y-1)){set(x,y-1,z,'friso'); if(n%5===0&&topo(x,z)>=y-6)set(x,y-6,z,'faixa')}
 if(n%5===0&&topo(x,z)<y-1){let p=9; for(let u=-3;u<=3;u++)for(let v=-3;v<=3;v++)if(topo(x+u,z+v)>=y-1)p=Math.min(p,Math.hypot(u,v)); if(p<=3){set(x,y-1,z,'friso');if(p<=2)set(x,y-2,z,'parede');if(p<=1)set(x,y-3,z,'parede'); if(p>2){set(x,y,z,'parede');if((((x+z)%4)+4)%4<2)set(x,y+1,z,'parede')}}}}
// janelas acesas
const normais=tema==='sol'?[0,1,2,3].flatMap(i=>[-40,-20,0,20,40].map(o=>[i*Math.PI/2,o])):tema==='gelo'?[0,1,2,3,4,5,6,7].flatMap(i=>[-15,0,15].map(o=>[i*Math.PI/4,o])):Array.from({length:24},(_,i)=>[i*Math.PI/12,0]);
for(let n=1;n<=N;n++)for(const [a0,o] of normais){if(n<3&&Math.abs(dif(a0,Math.PI/2))<.3&&Math.abs(o)<16)continue; const a=a0+(tema==='necro'&&n%2?Math.PI/24:0), c=Math.cos(a), s=Math.sin(a), y0=piso(n)+3, grande=o===0; for(let w=grande?-2:-1;w<=(grande?2:1);w++)for(let y=0;y<=6;y++){const l=Math.abs(w), em=q=>[Math.round(c*q-s*(o+w)),Math.round(s*q+c*(o+w))]; let q=74; while(q>55&&topo(...em(q))<y0+y)q-=.5; const borda=y===0||y>=6-l||l===(grande?2:1); const [X,Z]=em(q); if(borda){if(y<=6-l+1)set(X,y0+y,Z,'friso');continue} set(X,y0+y,Z,'air'); const [G,H]=em(q-1); set(G,y0+y,H,'vidro'); const [I,J]=em(q-2); if(Math.hypot(I,J)>56.6)set(I,y0+y,J,'luz_forte')}}"""
SALOES = CONTAS + """const M=52, viz=[[1,0],[-1,0],[0,1],[0,-1]];
for(let n=1;n<=N;n++){const y=piso(n), G=andares[n-1], em=(x,z)=>G[z+M]?.[x+M]??' ', P=(x,h,z,b)=>set(x,y+h,z,b), oco=c=>c!=='#'&&c!==' '&&c!=='s';
 for(let x=-57;x<=57;x++)for(let z=-57;z<=57;z++){const d=Math.hypot(x,z), c=em(x,z); if(d>57)continue;
  if(!oco(c)){box([x,y,z],[x,y+10,z],'parede'); if(c===' ')continue; const v=viz.filter(([a,b])=>oco(em(x+a,z+b))), quina=(v.some(k=>k[0])&&v.some(k=>k[1])), reto=v.length&&(((v[0][0]?z:x)%7)+7)%7===3;
   if(v.length){P(x,1,z,'base');P(x,8,z,'friso');P(x,9,z,'friso'); if(quina||reto)box([x,y+2,z],[x,y+7,z],'coluna')} if(c==='s')box([x,y+1,z],[x,y+7,z],'falsa'); continue}
  box([x,y+1,z],[x,y+9,z],'air'); P(x,10,z,'parede'); const a=Math.atan2(z,x);
  if(c==='a'||c==='b'){P(x,0,z,d<3.3?'brilho':[8.5,16,25.5].some(r=>Math.abs(d-r)<.6)?'friso':Math.abs(Math.sin(a*4))*d<.7?'brilho':Math.floor(d/2)%2?'chao2':'chao'); if(Math.abs(Math.sin(a*4))*d<.7||d<2)P(x,10,z,'viga'); if(c==='b')for(let h=1;h<=9;h++)P(x,h,z,h>5?'parede':'iron_bars[north=true,south=true,east=true,west=true]')}
  else if(c==='g'){P(x,0,z,d>50.8||d<47.2?'friso':'chao'); if(Math.abs(Math.sin(a*12))*d<1){for(let h=8;h<=9;h++)if(d>50.5||d<47.6||h===9)P(x,h,z,'viga')}}
  else if(c==='r'){const borda=viz.some(([a,b])=>em(x+a,z+b)!=='r'); P(x,0,z,borda?'friso':(x+z)%2?'chao':'chao2'); if((((x%7)+7)%7===3||((z%7)+7)%7===3))P(x,9,z,'viga')}
  else if(c==='t')P(x,0,z,'armadilha'); else {P(x,0,z,noise(x/3,y,z/3)>.35?'chao2':'chao'); if(oco(em(x+4,z))!==oco(em(x-4,z))&&((z%7)+7)%7===0)P(x,9,z,'viga')}
 }
 // luzes: poucas no labirinto, para dar medo; muitas nas salas e na arena
 for(let i=-6;i<=6;i++)for(let j=-6;j<=6;j++){const x=7*i,z=7*j,c=em(x,z); if(c==='r'){P(x,9,z,'viga');P(x,8,z,'luz')} else if(c==='.'&&(i*3+j*5+n)%2===0){P(x,9,z,'viga');P(x,8,z,'luz')}}
 for(let i=0;i<24;i++){const a=(i+.5)*Math.PI/12,x=Math.round(Math.cos(a)*49),z=Math.round(Math.sin(a)*49);P(x,9,z,'viga');P(x,8,z,'luz')}
 const A=n%5?17:22; for(const [q,k] of[[A-5,8],[A*.45,4]])for(let i=0;i<k;i++){const a=(i+.5)*2*Math.PI/k,x=Math.round(Math.cos(a)*q),z=Math.round(Math.sin(a)*q);P(x,9,z,'iron_chain');P(x,8,z,'iron_chain');P(x,7,z,'luz_forte')}
 // colunas grossas da arena, onde dá para se esconder do chefe
 for(let i=0;i<8;i++){const a=(i+.5)*Math.PI/4+.4*(n%3),X=Math.round(Math.cos(a)*(A-3.5)),Z=Math.round(Math.sin(a)*(A-3.5)); for(let u=-2;u<=2;u++)for(let v=-2;v<=2;v++){const m=Math.abs(u)+Math.abs(v); if(m>3)continue; if(Math.max(Math.abs(u),Math.abs(v))<=1)box([X+u,y+1,Z+v],[X+u,y+9,Z+v],m===2?'friso':'coluna'); else{P(X+u,1,Z+v,'base');P(X+u,9,Z+v,'friso')}} for(const [u,v] of[[2,0],[-2,0],[0,2],[0,-2]]){P(X+u,5,Z+v,'friso');P(X+u,6,Z+v,'luz_chao')}}
}
for(let n=1;n<N;n++){const y=piso(n), t=giro(n), P=(x,h,z,b)=>set(x,y+h,z,b);
 // escada em meia-laje no miolo da parede: 22 meios degraus até o andar de cima
 for(let x=-57;x<=57;x++)for(let z=-57;z<=57;z++){const d=Math.hypot(x,z), q=dif(Math.atan2(z,x),t)*54.5; if(d<51.9||d>=57||q<-4.5||q>=26.5)continue; const h=Math.max(0,Math.min(22,Math.floor(q)+1)), cheio=Math.floor(h/2);
  if(d>=53.4){box([x,y,z],[x,y+cheio,z],'base'); box([x,y+cheio+1,z],[x,y+cheio+5,z],'air'); if(h%2)P(x,cheio+1,z,'degrau'); if(d>56&&((Math.floor(q)%7)+7)%7===3)P(x,cheio+4,z,'luz_forte')}
  else if(q<-.2){box([x,y+1,z],[x,y+4,z],'air');P(x,0,z,'chao')} else if(q>=22.4){box([x,y+12,z],[x,y+15,z],'air');P(x,11,z,'chao')}}
 // a grade da escada, que o servidor abre quando o chefe cai
 for(const [x,z] of grades[n-1])for(let h=1;h<=4;h++)P(x,h,z,'iron_bars[north=true,south=true,east=true,west=true]');
}
for(let n=1;n<=N;n++){const y=piso(n), D=dados[n-1], P=(x,h,z,b)=>set(x,y+h,z,b);
 // baús de costas para o fundo do beco
 for(const [x,z] of D.baus){const dx=7*Math.round(x/7)-x,dz=7*Math.round(z/7)-z; P(x,1,z,`chest[facing=${dx>0?'east':dx<0?'west':dz>0?'south':'north'}]`)}
 // o altar de cada selo e as peças do tema em volta
 for(const [X,Z,r] of D.salas){box([X-1,y+1,Z-1],[X+1,y+1,Z+1],'friso');P(X,2,Z,'selo'); for(const u of[-1,1])for(const v of[-1,1]){const x=X+u*(r-2),z=Z+v*(r-2);
  if(tema==='gelo'){box([x,y+1,z],[x,y+4+((x+z+n)&1),z],'blue_ice');for(const [a,b] of viz)box([x+a,y+1,z+b],[x+a,y+1+((x*3+a+b*2+n)&1),z+b],'packed_ice')}
  else if(tema==='sol'){box([x-1,y+1,z-1],[x+1,y+1,z+1],'friso');box([x,y+2,z],[x,y+4,z],'coluna');P(x,5,z,'gold_block');P(x,6,z,'luz_chao')}
  else if(tema==='forja'){box([x-1,y+1,z-1],[x+1,y+2,z+1],'friso');P(x,2,z,'lava');for(const a of[-1,1])for(const b of[-1,1])box([x+a,y+3,z+b],[x+a,y+5,z+b],'iron_bars');box([x-1,y+6,z-1],[x+1,y+6,z+1],'friso')}
  else{box([x-1,y+1,z],[x+1,y+1,z],'base');P(x,2,z,'bone_block');P(x,3,z,'skeleton_skull');P(x+1,2,z,'luz_chao');P(x-1,2,z,'luz_chao')}}}
}"""
PORTAO = CONTAS + """const box0=box,set0=set;for(let Z=51;Z<=74;Z++)for(let x=-9;x<=9;x++){const z=Z-27; const box=(a,b,k)=>box0([a[0],a[1],a[2]+27],[b[0],b[1],b[2]+27],k),set=(x,y,z,k)=>set0(x,y,z+27,k);const a=Math.abs(x), alt=20-Math.max(0,a-3)*1.6; if(z>=30&&a>=5&&a<=8&&z<=46)box([x,-20,z],[x,base+Math.round(alt),z],a===8||z===46?'friso':'parede'); if(z>=30&&a<5&&z<=45)box([x,base+10,z],[x,base+Math.round(alt),z],z===45?'friso':'parede');
 if(a<5){const t=base+9-Math.round(a*a/6); box([x,base+1,z],[x,t,z],'air'); if(z>=30)box([x,t+1,z],[x,base+10,z],z===45?'brilho':'parede'); set(x,base,z,'chao'); if(z===31)box([x,base+1,z],[x,t,z],'iron_bars[east=true,west=true]')}}
{const box=(a,b,k)=>box0([a[0],a[1],a[2]+27],[b[0],b[1],b[2]+27],k),set=(x,y,z,k)=>set0(x,y,z+27,k);
for(const s of[-1,1]){box([s*7-1,base+3,47],[s*7+1,base+11,47],'faixa');set(s*7,base+12,47,'luz_forte');for(let y=0;y<9;y++){const r=Math.max(0,2-Math.floor(y/3));box([s*7-r,base+14+y,45-r],[s*7+r,base+14+y,45+r],'telha')}}
for(let z=40;z<=66;z++)for(let x=-13;x<=13;x++){const d=Math.hypot(x,z-54); if(z<47||d>12.4)continue; set(x,base,z,d<2?'brilho':Math.abs(d-8)<.6||d>11.4?'friso':'chao'); box([x,base+1,z],[x,base+9,z],'air')}
for(const x of[-9,9])for(const z of[49,59]){box([x,base+1,z],[x,base+3,z],'base');box([x,base+4,z],[x,base+5,z],'coluna');set(x,base+6,z,'luz_forte')} set(0,base+1,50,'lodestone');}"""
COROA = {
 "gelo": CONTAS + """const agulha=(X,Z,Y,r,h)=>{for(let y=0;y<=h;y++){const q=r*Math.pow(1-y/h,1.15);for(let x=-Math.ceil(q);x<=q;x++)for(let z=-Math.ceil(q);z<=q;z++)if((Math.abs(x)+Math.abs(z))*.75<=q&&Math.max(Math.abs(x),Math.abs(z))<=q)set(X+x,Y+y,Z+z,y>h*.6||(x+z+y)%7===0?'blue_ice':'packed_ice')}};
 agulha(0,0,TOPO,32,32); for(let i=0;i<8;i++){const a=(i+.5)*Math.PI/4; agulha(Math.round(Math.cos(a)*48),Math.round(Math.sin(a)*48),TOPO,9,i%2?26:19); agulha(Math.round(Math.cos(a)*68),Math.round(Math.sin(a)*68),-10,6,58-((i*13)%27)); agulha(Math.round(Math.cos(a+.3)*76),Math.round(Math.sin(a+.3)*76)-(i===1||i===2?14:0),-11,4,30-((i*7)%13))}""",
 "sol": CONTAS + """for(let y=0;y<16;y++){const r=52-2*y; box([-r,TOPO+y,-r],[r,TOPO+y,r],y%4===3?'gold_block':'telha')} for(let x=-9;x<=9;x++)for(let y=-9;y<=9;y++){const d=Math.hypot(x,y); if(d<=8.6)box([x,TOPO+22+y,-1],[x,TOPO+22+y,1],d>7?'gold_block':d<4?'luz_forte':'faixa')}
 for(const [Y,q] of[[piso(6),64],[piso(11),61],[piso(16),58],[TOPO,56]])for(const a of[-1,1])for(const b of[-1,1]){const X=a*q,Z=b*q; for(let y=0;y<16;y++){const r=y<2?2:y<13?1:0;box([X-r,Y+y,Z-r],[X+r,Y+y,Z+r],y<2?'friso':y>=13?'gold_block':'parede')}}
 for(const s of[-1,1]){const X=s*22,b=(a,c,k)=>box([X+a[0],a[1]-9,76+a[2]],[X+c[0],c[1]-9,76+c[2]],k);b([-5,-2,-5],[5,3,6],'base');b([-4,4,-4],[4,13,0],'parede');b([-4,4,1],[-2,8,5],'parede');b([2,4,1],[4,8,5],'parede');b([-5,13,-3],[5,19,1],'parede');b([-6,8,-2],[-5,18,1],'friso');b([5,8,-2],[6,18,1],'friso');b([-2,20,-3],[2,26,1],'parede');b([-4,19,-3],[-3,27,0],'gold_block');b([3,19,-3],[4,27,0],'gold_block');b([-3,27,-3],[3,28,1],'gold_block');b([-1,24,2],[-1,24,2],'luz_forte');b([1,24,2],[1,24,2],'luz_forte')}""",
 "forja": CONTAS + """for(let y=0;y<=20;y++){const r=57-Math.round(y*1.05); for(let x=-r;x<=r;x++)for(let z=-r;z<=r;z++){const d=Math.hypot(x,z); if(d>r+.3||d<r-3.5&&y>1)continue; const a=Math.atan2(z,x),s=((a+Math.PI)*9/Math.PI)%1; set(x,TOPO+y,z,s>.38&&s<.62&&y>3&&y<17?(d>r-1?'vidro':'luz_forte'):y%9===0?'friso':'parede'); if(y===20&&s>.5)box([x,TOPO+21,z],[x,TOPO+24,z],'parede')}} for(let x=-41;x<=41;x++)for(let z=-41;z<=41;z++)if(Math.hypot(x,z)<=41){set(x,TOPO+15,z,'friso');set(x,TOPO+16,z,noise(x/4,0,z/4)>.1?'magma_block':'lava')}
 for(const [a,H] of[[.79,95],[2.36,150],[3.93,120],[5.5,175]]){const X=Math.round(Math.cos(a)*64),Z=Math.round(Math.sin(a)*64); for(let y=-18;y<=H;y++)for(let x=-6;x<=6;x++)for(let z=-6;z<=6;z++){const d=Math.hypot(x,z),r=y>H-4?6:y<4?6:4.6; if(d>r)continue; set(X+x,y,Z+z,y>H-3&&d<4?(y===H-2?'magma_block':y>H-2?'air':'parede'):y%14===0?'waxed_cut_copper':y>H-4?'friso':'parede')} set(X,H-1,Z,'campfire');set(X+1,H-1,Z,'campfire')}
 for(let i=0;i<6;i++){const a=.4+i*Math.PI/3; if(Math.abs(dif(a,Math.PI/2))<.35)continue; for(let q=70;q<102;q++){const px=Math.cos(a+Math.sin(q/6)*.09)*q,pz=Math.sin(a+Math.sin(q/6)*.09)*q; for(let u=-2;u<=2;u++)for(let v=-2;v<=2;v++){const x=Math.round(px)+u,z=Math.round(pz)+v,g=surface(x,z); if(g===null||g>2||g<-12)continue; const m=Math.hypot(u,v); if(m<1.5)set(x,g,z,'lava');else if(m<2.6&&get(x,g,z)!=='lava')set(x,g,z,'magma_block')}}}""",
 "necro": CONTAS + """for(let x=-57;x<=57;x++)for(let z=-57;z<=57;z++){const d=Math.hypot(x,z); if(d<=57.4)set(x,TOPO,z,d>55?'friso':'chao')}
 for(let i=0;i<20;i++){const a=(i+.5)*Math.PI/10,X=Math.round(Math.cos(a)*56),Z=Math.round(Math.sin(a)*56),h=i%2?20:14; for(let y=0;y<=h;y++){const r=y<h*.45?2:Math.max(0,Math.round(2*(1-(y-h*.45)/(h*.55)))); box([X-r,TOPO+y,Z-r],[X+r,TOPO+y,Z+r],y<h*.45?'parede':'telha')} set(X,TOPO+h+1,Z,'friso')}
 // costelas de osso abraçando a torre
 for(const Y of[40,95,150])for(let i=0;i<12;i++){const a=(i+.5)*Math.PI/6+Y; for(let k=0;k<=30;k++){const t=k/30,q=58+Math.sin(t*Math.PI)*13,y=Y+t*34,b=a+t*.35; const p=[Math.round(Math.cos(b)*q),Math.round(y),Math.round(Math.sin(b)*q)]; const r=t<.15||t>.85?1.2:2.2; sphere({center:p,radius:r,block:'osso_claro'})}}""",
}
def torre_dungeon(tema, extras=(), **pal):
    return pal, [S(ILHOTA, "ilha", tema=tema), S(TORRE, "casca", tema=tema), S(COROA[tema], "coroa", tema=tema), S(SALOES, "saloes", tema=tema, andares=[plantas.mapa(m) for m, _ in plantas.TODAS], grades=[d["grade"] for _, d in plantas.TODAS], dados=[{"salas": d["salas"], "baus": d["baus"] + [s["bau"] for s in d["segredos"]]} for _, d in plantas.TODAS]), S(PORTAO, "portao", tema=tema), *extras]
def mato(tipos, n): return S(ARVORES, "arvores", n=n, raio=103, longe=[[0, 0, 80], [0, 81, 18]], tipos=tipos, passo=6)
def pontos(k, nome): return [(0, -8, 77, f"dungeon-{k}", "lodestone", nome)]
def gelo():
    pal, ops = torre_dungeon("gelo", [mato(["spruce"], 26)], grama="snow_block", terra="packed_ice", rocha={"mix": {"stone": 5, "andesite": 3, "packed_ice": 2}, "scale": 5}, parede={"mix": {"polished_diorite": 4, "calcite": 5, "packed_ice": 2}, "scale": 6}, base={"mix": {"tuff_bricks": 5, "tuff": 3}, "scale": 3}, friso="chiseled_tuff_bricks", coluna="quartz_pillar", viga="stripped_spruce_log",
      telha={"mix": {"blue_ice": 3, "packed_ice": 4}, "scale": 4}, falsa="cracked_stone_bricks", armadilha="magma_block", selo="lapis_block", vidro="light_blue_stained_glass", faixa="light_blue_wool", chao={"mix": {"polished_tuff": 5, "tuff_bricks": 3}, "scale": 3}, chao2="packed_ice", degrau="tuff_brick_slab", brilho="sea_lantern", luz="soul_lantern[hanging=true]", luz_chao="soul_lantern", luz_forte="sea_lantern")
    return "Torre de Hrimgar", pal, {}, ops, pontos("gelo", "Entrar na Torre de Hrimgar")
def sol():
    pal, ops = torre_dungeon("sol", grama={"mix": {"sand": 9, "smooth_sandstone": 1}, "scale": 4}, terra="sandstone", rocha={"mix": {"sandstone": 5, "terracotta": 3}, "scale": 5}, parede={"mix": {"smooth_sandstone": 5, "sandstone": 3, "cut_sandstone": 3}, "scale": 6}, base={"mix": {"red_sandstone": 4, "cut_red_sandstone": 3}, "scale": 3}, friso="cut_red_sandstone", coluna="chiseled_sandstone", viga="stripped_acacia_log",
      telha={"mix": {"orange_terracotta": 4, "smooth_red_sandstone": 3}, "scale": 4}, falsa="chiseled_red_sandstone", armadilha="magma_block", selo="gold_block", vidro="orange_stained_glass", faixa="orange_wool", chao={"mix": {"cut_sandstone": 5, "smooth_sandstone": 3}, "scale": 3}, chao2="orange_terracotta", degrau="red_sandstone_slab", brilho="gold_block", luz="lantern[hanging=true]", luz_chao="lantern", luz_forte="ochre_froglight")
    return "Torre do Sol Caído", pal, {}, ops, pontos("sol", "Entrar na Torre do Sol Caído")
def forja():
    pal, ops = torre_dungeon("forja", grama={"mix": {"blackstone": 7, "basalt": 4}, "scale": 7}, terra="blackstone", rocha={"mix": {"blackstone": 5, "basalt": 4}, "scale": 5}, parede={"mix": {"polished_blackstone_bricks": 6, "cracked_polished_blackstone_bricks": 3, "blackstone": 1}, "scale": 5}, base={"mix": {"deepslate_bricks": 4, "deepslate_tiles": 3}, "scale": 3}, friso="waxed_cut_copper", coluna="polished_basalt", viga="polished_deepslate",
      telha={"mix": {"deepslate_tiles": 6, "deepslate_bricks": 2}, "scale": 4}, falsa="gilded_blackstone", armadilha="magma_block", selo="redstone_block", vidro="orange_stained_glass", faixa="red_wool", chao={"mix": {"polished_blackstone": 5, "polished_blackstone_bricks": 4}, "scale": 3}, chao2="deepslate_tiles", degrau="polished_blackstone_brick_slab", brilho="gilded_blackstone", luz="lantern[hanging=true]", luz_chao="lantern", luz_forte="shroomlight")
    return "Torre de Vulkar", pal, {}, ops, pontos("forja", "Entrar na Torre de Vulkar")
def necropole():
    pal, ops = torre_dungeon("necro", [{"id": "ossada", "type": "group", "offset": [0, 211, 0], "operations": [S(DRAGAO_GRANDE, "dragao")]}, mato(["dead"], 26)], grama={"mix": {"podzol": 5, "moss_block": 2, "coarse_dirt": 3}, "scale": 6}, terra="coarse_dirt", rocha={"mix": {"deepslate": 6, "tuff": 3}, "scale": 5}, parede={"mix": {"deepslate_bricks": 6, "deepslate_tiles": 3, "cracked_deepslate_bricks": 2}, "scale": 5}, base={"mix": {"cobbled_deepslate": 4, "blackstone": 2}, "scale": 3}, friso="polished_deepslate", coluna="polished_basalt", viga="dark_oak_log",
      telha={"mix": {"dark_prismarine": 6, "warped_planks": 1}, "scale": 4}, falsa="chiseled_deepslate", armadilha="soul_sand", selo="amethyst_block", vidro="purple_stained_glass", faixa="purple_wool", chao={"mix": {"deepslate_tiles": 5, "polished_deepslate": 2}, "scale": 3}, chao2="polished_blackstone_bricks", degrau="deepslate_tile_slab", brilho="crying_obsidian", luz="soul_lantern[hanging=true]", luz_chao="soul_lantern", luz_forte="pearlescent_froglight", osso_claro={"mix": {"bone_block": 5, "calcite": 2}, "scale": 2},
      dragao={"mix": {"bone_block": 4, "calcite": 2}, "scale": 2}, ventre="bone_block", osso="blackstone", membrana={"mix": {"black_wool": 3, "gray_wool": 2}, "scale": 3})
    return "Torre de Morwen", pal, {}, ops, pontos("necropole", "Entrar na Torre de Morwen")
if __name__ == "__main__": zonas.desenhar({"gelo": gelo, "sol": sol, "forja": forja, "necropole": necropole})
