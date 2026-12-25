fill ~-32 ~-48 ~95 ~-1 ~-17 ~126 minecraft:air
fill ~-32 ~-16 ~95 ~-1 ~15 ~126 minecraft:air
fill ~-32 ~16 ~95 ~-1 ~47 ~126 minecraft:air
fill ~-32 ~48 ~95 ~-1 ~79 ~126 minecraft:air
place template minecraft:eldravar/bosque/38 ~-32 ~-48 ~95
execute if block ~-9 ~1 ~96 minecraft:cobblestone run scoreboard players add #pedacos_bosque eld 1
