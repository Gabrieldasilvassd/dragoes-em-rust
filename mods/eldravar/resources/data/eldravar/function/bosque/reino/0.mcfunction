fill ~-96 ~-48 ~-97 ~-65 ~-17 ~-66 minecraft:air
fill ~-96 ~-16 ~-97 ~-65 ~15 ~-66 minecraft:air
fill ~-96 ~16 ~-97 ~-65 ~47 ~-66 minecraft:air
fill ~-96 ~48 ~-97 ~-65 ~79 ~-66 minecraft:air
place template minecraft:eldravar/bosque/0 ~-96 ~-48 ~-97
execute if block ~-65 ~1 ~-68 minecraft:andesite run scoreboard players add #pedacos_bosque eld 1
