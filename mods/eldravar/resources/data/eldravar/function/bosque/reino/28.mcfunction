fill ~-32 ~-48 ~31 ~-1 ~-17 ~62 minecraft:air
fill ~-32 ~-16 ~31 ~-1 ~15 ~62 minecraft:air
fill ~-32 ~16 ~31 ~-1 ~47 ~62 minecraft:air
fill ~-32 ~48 ~31 ~-1 ~79 ~62 minecraft:air
place template minecraft:eldravar/bosque/28 ~-32 ~-48 ~31
execute if block ~-32 ~1 ~62 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
