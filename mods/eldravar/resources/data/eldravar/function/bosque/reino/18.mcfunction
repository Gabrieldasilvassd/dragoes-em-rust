fill ~96 ~-48 ~-33 ~127 ~-17 ~-2 minecraft:air
fill ~96 ~-16 ~-33 ~127 ~15 ~-2 minecraft:air
fill ~96 ~16 ~-33 ~127 ~47 ~-2 minecraft:air
fill ~96 ~48 ~-33 ~127 ~79 ~-2 minecraft:air
place template minecraft:eldravar/bosque/18 ~96 ~-48 ~-33
execute if block ~96 ~2 ~-5 minecraft:stone run scoreboard players add #pedacos_bosque eld 1
