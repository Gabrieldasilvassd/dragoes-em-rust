fill ~-64 ~-48 ~-65 ~-33 ~-17 ~-34 minecraft:air
fill ~-64 ~-16 ~-65 ~-33 ~15 ~-34 minecraft:air
fill ~-64 ~16 ~-65 ~-33 ~47 ~-34 minecraft:air
fill ~-64 ~48 ~-65 ~-33 ~79 ~-34 minecraft:air
place template minecraft:eldravar/bosque/7 ~-64 ~-48 ~-65
execute if block ~-58 ~7 ~-49 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
