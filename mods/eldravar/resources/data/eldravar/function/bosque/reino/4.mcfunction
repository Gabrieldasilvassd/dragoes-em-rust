fill ~32 ~-48 ~-97 ~63 ~-17 ~-66 minecraft:air
fill ~32 ~-16 ~-97 ~63 ~15 ~-66 minecraft:air
fill ~32 ~16 ~-97 ~63 ~47 ~-66 minecraft:air
fill ~32 ~48 ~-97 ~63 ~79 ~-66 minecraft:air
place template minecraft:eldravar/bosque/4 ~32 ~-48 ~-97
execute if block ~57 ~5 ~-68 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
