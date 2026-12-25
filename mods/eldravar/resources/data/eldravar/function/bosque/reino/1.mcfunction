fill ~-64 ~-48 ~-97 ~-33 ~-17 ~-66 minecraft:air
fill ~-64 ~-16 ~-97 ~-33 ~15 ~-66 minecraft:air
fill ~-64 ~16 ~-97 ~-33 ~47 ~-66 minecraft:air
fill ~-64 ~48 ~-97 ~-33 ~79 ~-66 minecraft:air
place template minecraft:eldravar/bosque/1 ~-64 ~-48 ~-97
execute if block ~-33 ~6 ~-81 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
