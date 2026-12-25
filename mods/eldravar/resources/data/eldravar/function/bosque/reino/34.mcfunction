fill ~-32 ~-48 ~63 ~-1 ~-17 ~94 minecraft:air
fill ~-32 ~-16 ~63 ~-1 ~15 ~94 minecraft:air
fill ~-32 ~16 ~63 ~-1 ~47 ~94 minecraft:air
fill ~-32 ~48 ~63 ~-1 ~79 ~94 minecraft:air
place template minecraft:eldravar/bosque/34 ~-32 ~-48 ~63
execute if block ~-25 ~6 ~83 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
