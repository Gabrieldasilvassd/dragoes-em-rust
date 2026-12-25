fill ~32 ~-48 ~63 ~63 ~-17 ~94 minecraft:air
fill ~32 ~-16 ~63 ~63 ~15 ~94 minecraft:air
fill ~32 ~16 ~63 ~63 ~47 ~94 minecraft:air
fill ~32 ~48 ~63 ~63 ~79 ~94 minecraft:air
place template minecraft:eldravar/bosque/36 ~32 ~-48 ~63
execute if block ~49 ~7 ~69 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
