fill ~0 ~-48 ~-1 ~31 ~-17 ~30 minecraft:air
fill ~0 ~-16 ~-1 ~31 ~15 ~30 minecraft:air
fill ~0 ~16 ~-1 ~31 ~47 ~30 minecraft:air
fill ~0 ~48 ~-1 ~31 ~79 ~30 minecraft:air
place template minecraft:eldravar/bosque/22 ~0 ~-48 ~-1
execute if block ~31 ~0 ~30 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
