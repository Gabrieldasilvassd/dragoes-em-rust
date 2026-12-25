fill ~96 ~-48 ~-1 ~127 ~-17 ~30 minecraft:air
fill ~96 ~-16 ~-1 ~127 ~15 ~30 minecraft:air
fill ~96 ~16 ~-1 ~127 ~47 ~30 minecraft:air
fill ~96 ~48 ~-1 ~127 ~79 ~30 minecraft:air
place template minecraft:eldravar/bosque/25 ~96 ~-48 ~-1
execute if block ~96 ~1 ~3 minecraft:stone run scoreboard players add #pedacos_bosque eld 1
