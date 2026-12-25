fill ~0 ~-48 ~31 ~31 ~-17 ~62 minecraft:air
fill ~0 ~-16 ~31 ~31 ~15 ~62 minecraft:air
fill ~0 ~16 ~31 ~31 ~47 ~62 minecraft:air
fill ~0 ~48 ~31 ~31 ~79 ~62 minecraft:air
place template minecraft:eldravar/bosque/29 ~0 ~-48 ~31
execute if block ~0 ~5 ~49 minecraft:dark_oak_planks run scoreboard players add #pedacos_bosque eld 1
