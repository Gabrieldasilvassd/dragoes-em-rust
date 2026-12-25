fill ~-32 ~-48 ~-1 ~-1 ~-17 ~30 minecraft:air
fill ~-32 ~-16 ~-1 ~-1 ~15 ~30 minecraft:air
fill ~-32 ~16 ~-1 ~-1 ~47 ~30 minecraft:air
fill ~-32 ~48 ~-1 ~-1 ~79 ~30 minecraft:air
place template minecraft:eldravar/bosque/21 ~-32 ~-48 ~-1
execute if block ~-2 ~0 ~30 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
