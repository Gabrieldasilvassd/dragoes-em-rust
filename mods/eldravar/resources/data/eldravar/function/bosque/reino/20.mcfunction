fill ~-64 ~-48 ~-1 ~-33 ~-17 ~30 minecraft:air
fill ~-64 ~-16 ~-1 ~-33 ~15 ~30 minecraft:air
fill ~-64 ~16 ~-1 ~-33 ~47 ~30 minecraft:air
fill ~-64 ~48 ~-1 ~-33 ~79 ~30 minecraft:air
place template minecraft:eldravar/bosque/20 ~-64 ~-48 ~-1
execute if block ~-49 ~5 ~0 minecraft:dark_oak_planks run scoreboard players add #pedacos_bosque eld 1
