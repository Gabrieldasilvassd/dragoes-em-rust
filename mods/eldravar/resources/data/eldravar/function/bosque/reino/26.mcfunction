fill ~-96 ~-48 ~31 ~-65 ~-17 ~62 minecraft:air
fill ~-96 ~-16 ~31 ~-65 ~15 ~62 minecraft:air
fill ~-96 ~16 ~31 ~-65 ~47 ~62 minecraft:air
fill ~-96 ~48 ~31 ~-65 ~79 ~62 minecraft:air
place template minecraft:eldravar/bosque/26 ~-96 ~-48 ~31
execute if block ~-71 ~5 ~51 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
