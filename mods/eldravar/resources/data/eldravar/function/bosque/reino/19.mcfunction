fill ~-96 ~-48 ~-1 ~-65 ~-17 ~30 minecraft:air
fill ~-96 ~-16 ~-1 ~-65 ~15 ~30 minecraft:air
fill ~-96 ~16 ~-1 ~-65 ~47 ~30 minecraft:air
fill ~-96 ~48 ~-1 ~-65 ~79 ~30 minecraft:air
place template minecraft:eldravar/bosque/19 ~-96 ~-48 ~-1
execute if block ~-79 ~7 ~20 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
