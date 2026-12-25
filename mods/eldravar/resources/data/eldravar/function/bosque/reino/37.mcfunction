fill ~64 ~-48 ~63 ~95 ~-17 ~94 minecraft:air
fill ~64 ~-16 ~63 ~95 ~15 ~94 minecraft:air
fill ~64 ~16 ~63 ~95 ~47 ~94 minecraft:air
fill ~64 ~48 ~63 ~95 ~79 ~94 minecraft:air
place template minecraft:eldravar/bosque/37 ~64 ~-48 ~63
execute if block ~64 ~4 ~63 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
