kill @e[tag=eld_texto,distance=..260]
kill @e[type=minecraft:marker,tag=eld_botao]
ponto limpar
terreno proteger 10
execute positioned ~82 ~ ~66 run terreno arena 2
execute positioned ~-7 ~-9 ~80 run ponto missao
execute positioned ~26 ~-9 ~77 run ponto banco
execute positioned ~-12 ~-9 ~102 run ponto mercado
execute positioned ~0 ~-9 ~97 run ponto poco
execute positioned ~-2 ~4 ~-17 run ponto cla
execute positioned ~25 ~-9 ~109 run ponto livro-1
execute positioned ~28 ~-9 ~109 run ponto livro-2
execute positioned ~31 ~-9 ~109 run ponto livro-3
execute positioned ~7 ~-8 ~80 run ponto warp
execute positioned ~-5 ~2 ~20 run ponto warp
execute positioned ~7 ~-8 ~157 run ponto warp
execute positioned ~57 ~-8 ~62 run ponto warp
execute positioned ~-88 ~36 ~33 run ponto warp
execute positioned ~69 ~-8 ~120 run ponto warp
execute positioned ~-83 ~35 ~27 run ponto reliquia-1
execute positioned ~68 ~21 ~133 run ponto reliquia-2
execute positioned ~12 ~-10 ~181 run ponto reliquia-3
execute positioned ~-50 ~-8 ~169 run ponto reliquia-4
execute positioned ~102 ~-4 ~66 run ponto reliquia-5
execute positioned ~-62 ~-9 ~107 run ponto reliquia-6
execute positioned ~7 ~4 ~-20 run ponto reliquia-7
execute positioned ~-5 ~1 ~-26 run ponto reliquia-8
summon minecraft:marker ~87 ~-8 ~76 {Tags:["eld_botao","eld_b_arena"]}
summon minecraft:marker ~-88 ~36 ~27 {Tags:["eld_botao","eld_b_altar"]}
summon minecraft:marker ~0 ~2 ~12 {Tags:["eld_botao","eld_b_fogos"]}
summon minecraft:marker ~-4 ~2 ~25 {Tags:["eld_botao","eld_b_portao"]}
summon minecraft:marker ~78 ~-8 ~100 {Tags:["eld_botao","eld_b_alvo"]}
summon minecraft:marker ~78 ~-8 ~104 {Tags:["eld_botao","eld_b_alvo"]}
summon minecraft:marker ~78 ~-8 ~108 {Tags:["eld_botao","eld_b_alvo"]}
summon minecraft:marker ~82 ~-9 ~66 {Tags:["eld_botao","eld_arena"]}
summon minecraft:text_display ~-7 ~-7.4 ~80 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Quadro de Missões", "color": "gold", "bold": true}}
summon minecraft:text_display ~26 ~-7.4 ~77 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Banco de Pedralva", "color": "gold", "bold": true}}
summon minecraft:text_display ~-12 ~-7.4 ~102 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Mercado dos Jogadores", "color": "gold", "bold": true}}
summon minecraft:text_display ~0 ~-7.4 ~97 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Fonte dos Desejos", "color": "gold", "bold": true}}
summon minecraft:text_display ~-2 ~5.6 ~-17 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Mesa dos Clãs", "color": "gold", "bold": true}}
summon minecraft:text_display ~28 ~-7.4 ~109 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Biblioteca", "color": "gold", "bold": true}}
summon minecraft:text_display ~7 ~-6.4 ~80 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Pedra de Viagem", "color": "gold", "bold": true}}
summon minecraft:text_display ~-5 ~3.6 ~20 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Pedra de Viagem", "color": "gold", "bold": true}}
summon minecraft:text_display ~7 ~-6.4 ~157 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Pedra de Viagem", "color": "gold", "bold": true}}
summon minecraft:text_display ~57 ~-6.4 ~62 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Pedra de Viagem", "color": "gold", "bold": true}}
summon minecraft:text_display ~-88 ~37.6 ~33 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Pedra de Viagem", "color": "gold", "bold": true}}
summon minecraft:text_display ~69 ~-6.4 ~120 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Pedra de Viagem", "color": "gold", "bold": true}}
summon minecraft:text_display ~87 ~-6.4 ~76 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Desafio da Arena", "color": "gold", "bold": true}}
summon minecraft:text_display ~-88 ~37.6 ~27 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Altar da Tempestade", "color": "gold", "bold": true}}
summon minecraft:text_display ~0 ~3.6 ~12 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Fogos do Reino", "color": "gold", "bold": true}}
summon minecraft:text_display ~-4 ~3.6 ~25 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Portão", "color": "gold", "bold": true}}
summon minecraft:text_display ~78 ~-6.4 ~104 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Tiro ao Alvo", "color": "gold", "bold": true}}
execute positioned ~0 ~-9 ~104 rotated 180 0 run marcarwarp spawn
execute positioned ~0 ~1 ~21 rotated 180 0 run marcarwarp castelo
execute positioned ~0 ~-9 ~157 rotated 0 0 run marcarwarp porto
execute positioned ~57 ~-9 ~66 rotated -90 0 run marcarwarp arena
execute positioned ~-88 ~35 ~30 rotated 180 0 run marcarwarp ninho
execute positioned ~66 ~-9 ~119 rotated 0 0 run marcarwarp mago
function eldravar:npcs
setworldspawn ~ ~-9 ~104
tellraw @a {"text":"O reino de Eldravar está de pé! Use /spawn para chegar.","color":"gold"}
forceload remove ~-146 ~-96 ~14 ~64
forceload remove ~-146 ~65 ~14 ~224
forceload remove ~15 ~-96 ~174 ~64
forceload remove ~15 ~65 ~174 ~224
