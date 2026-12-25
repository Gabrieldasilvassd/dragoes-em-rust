fill ~64 ~-48 ~-33 ~95 ~-17 ~-2 minecraft:air
fill ~64 ~-16 ~-33 ~95 ~15 ~-2 minecraft:air
fill ~64 ~16 ~-33 ~95 ~47 ~-2 minecraft:air
fill ~64 ~48 ~-33 ~95 ~79 ~-2 minecraft:air
place template minecraft:eldravar/bosque/17 ~64 ~-48 ~-33
execute if block ~88 ~6 ~-4 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
