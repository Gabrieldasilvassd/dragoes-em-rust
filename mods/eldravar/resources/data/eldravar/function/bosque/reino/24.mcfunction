fill ~64 ~-48 ~-1 ~95 ~-17 ~30 minecraft:air
fill ~64 ~-16 ~-1 ~95 ~15 ~30 minecraft:air
fill ~64 ~16 ~-1 ~95 ~47 ~30 minecraft:air
fill ~64 ~48 ~-1 ~95 ~79 ~30 minecraft:air
place template minecraft:eldravar/bosque/24 ~64 ~-48 ~-1
execute if block ~81 ~6 ~29 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
