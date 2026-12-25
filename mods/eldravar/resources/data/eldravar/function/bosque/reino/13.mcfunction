fill ~-64 ~-48 ~-33 ~-33 ~-17 ~-2 minecraft:air
fill ~-64 ~-16 ~-33 ~-33 ~15 ~-2 minecraft:air
fill ~-64 ~16 ~-33 ~-33 ~47 ~-2 minecraft:air
fill ~-64 ~48 ~-33 ~-33 ~79 ~-2 minecraft:air
place template minecraft:eldravar/bosque/13 ~-64 ~-48 ~-33
execute if block ~-44 ~6 ~-26 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
