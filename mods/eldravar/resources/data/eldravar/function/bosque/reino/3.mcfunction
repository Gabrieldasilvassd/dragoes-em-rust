fill ~0 ~-48 ~-97 ~31 ~-17 ~-66 minecraft:air
fill ~0 ~-16 ~-97 ~31 ~15 ~-66 minecraft:air
fill ~0 ~16 ~-97 ~31 ~47 ~-66 minecraft:air
fill ~0 ~48 ~-97 ~31 ~79 ~-66 minecraft:air
place template minecraft:eldravar/bosque/3 ~0 ~-48 ~-97
execute if block ~10 ~7 ~-84 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
