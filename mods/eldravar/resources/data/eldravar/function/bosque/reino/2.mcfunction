fill ~-32 ~-48 ~-97 ~-1 ~-17 ~-66 minecraft:air
fill ~-32 ~-16 ~-97 ~-1 ~15 ~-66 minecraft:air
fill ~-32 ~16 ~-97 ~-1 ~47 ~-66 minecraft:air
fill ~-32 ~48 ~-97 ~-1 ~79 ~-66 minecraft:air
place template minecraft:eldravar/bosque/2 ~-32 ~-48 ~-97
execute if block ~-24 ~8 ~-73 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
