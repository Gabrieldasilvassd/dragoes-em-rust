fill ~-64 ~-48 ~63 ~-33 ~-17 ~94 minecraft:air
fill ~-64 ~-16 ~63 ~-33 ~15 ~94 minecraft:air
fill ~-64 ~16 ~63 ~-33 ~47 ~94 minecraft:air
fill ~-64 ~48 ~63 ~-33 ~79 ~94 minecraft:air
place template minecraft:eldravar/bosque/33 ~-64 ~-48 ~63
execute if block ~-37 ~8 ~70 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
