fill ~-96 ~-48 ~-33 ~-65 ~-17 ~-2 minecraft:air
fill ~-96 ~-16 ~-33 ~-65 ~15 ~-2 minecraft:air
fill ~-96 ~16 ~-33 ~-65 ~47 ~-2 minecraft:air
fill ~-96 ~48 ~-33 ~-65 ~79 ~-2 minecraft:air
place template minecraft:eldravar/bosque/12 ~-96 ~-48 ~-33
execute if block ~-71 ~7 ~-32 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
