fill ~0 ~-48 ~63 ~31 ~-17 ~94 minecraft:air
fill ~0 ~-16 ~63 ~31 ~15 ~94 minecraft:air
fill ~0 ~16 ~63 ~31 ~47 ~94 minecraft:air
fill ~0 ~48 ~63 ~31 ~79 ~94 minecraft:air
place template minecraft:eldravar/bosque/35 ~0 ~-48 ~63
execute if block ~7 ~8 ~88 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
