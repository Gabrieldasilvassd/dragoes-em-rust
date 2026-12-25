fill ~0 ~-48 ~-33 ~31 ~-17 ~-2 minecraft:air
fill ~0 ~-16 ~-33 ~31 ~15 ~-2 minecraft:air
fill ~0 ~16 ~-33 ~31 ~47 ~-2 minecraft:air
fill ~0 ~48 ~-33 ~31 ~79 ~-2 minecraft:air
place template minecraft:eldravar/bosque/15 ~0 ~-48 ~-33
execute if block ~29 ~0 ~-2 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
