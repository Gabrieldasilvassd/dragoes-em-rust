fill ~0 ~-48 ~-65 ~31 ~-17 ~-34 minecraft:air
fill ~0 ~-16 ~-65 ~31 ~15 ~-34 minecraft:air
fill ~0 ~16 ~-65 ~31 ~47 ~-34 minecraft:air
fill ~0 ~48 ~-65 ~31 ~79 ~-34 minecraft:air
place template minecraft:eldravar/bosque/9 ~0 ~-48 ~-65
execute if block ~0 ~5 ~-49 minecraft:dark_oak_planks run scoreboard players add #pedacos_bosque eld 1
