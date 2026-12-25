fill ~-96 ~-48 ~-65 ~-65 ~-17 ~-34 minecraft:air
fill ~-96 ~-16 ~-65 ~-65 ~15 ~-34 minecraft:air
fill ~-96 ~16 ~-65 ~-65 ~47 ~-34 minecraft:air
fill ~-96 ~48 ~-65 ~-65 ~79 ~-34 minecraft:air
place template minecraft:eldravar/bosque/6 ~-96 ~-48 ~-65
execute if block ~-69 ~6 ~-34 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
