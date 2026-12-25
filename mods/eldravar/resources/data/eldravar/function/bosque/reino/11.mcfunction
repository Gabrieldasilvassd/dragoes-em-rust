fill ~64 ~-48 ~-65 ~95 ~-17 ~-34 minecraft:air
fill ~64 ~-16 ~-65 ~95 ~15 ~-34 minecraft:air
fill ~64 ~16 ~-65 ~95 ~47 ~-34 minecraft:air
fill ~64 ~48 ~-65 ~95 ~79 ~-34 minecraft:air
place template minecraft:eldravar/bosque/11 ~64 ~-48 ~-65
execute if block ~80 ~6 ~-43 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
