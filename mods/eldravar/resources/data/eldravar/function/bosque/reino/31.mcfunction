fill ~64 ~-48 ~31 ~95 ~-17 ~62 minecraft:air
fill ~64 ~-16 ~31 ~95 ~15 ~62 minecraft:air
fill ~64 ~16 ~31 ~95 ~47 ~62 minecraft:air
fill ~64 ~48 ~31 ~95 ~79 ~62 minecraft:air
place template minecraft:eldravar/bosque/31 ~64 ~-48 ~31
execute if block ~72 ~6 ~55 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
