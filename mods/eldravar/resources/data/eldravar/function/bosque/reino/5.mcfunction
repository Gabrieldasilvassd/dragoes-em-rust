fill ~64 ~-48 ~-97 ~95 ~-17 ~-66 minecraft:air
fill ~64 ~-16 ~-97 ~95 ~15 ~-66 minecraft:air
fill ~64 ~16 ~-97 ~95 ~47 ~-66 minecraft:air
fill ~64 ~48 ~-97 ~95 ~79 ~-66 minecraft:air
place template minecraft:eldravar/bosque/5 ~64 ~-48 ~-97
execute if block ~64 ~2 ~-66 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
