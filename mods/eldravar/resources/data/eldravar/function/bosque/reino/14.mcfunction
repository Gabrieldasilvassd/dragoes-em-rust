fill ~-32 ~-48 ~-33 ~-1 ~-17 ~-2 minecraft:air
fill ~-32 ~-16 ~-33 ~-1 ~15 ~-2 minecraft:air
fill ~-32 ~16 ~-33 ~-1 ~47 ~-2 minecraft:air
fill ~-32 ~48 ~-33 ~-1 ~79 ~-2 minecraft:air
place template minecraft:eldravar/bosque/14 ~-32 ~-48 ~-33
execute if block ~-32 ~1 ~-24 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
