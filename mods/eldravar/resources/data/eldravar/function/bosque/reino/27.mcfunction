fill ~-64 ~-48 ~31 ~-33 ~-17 ~62 minecraft:air
fill ~-64 ~-16 ~31 ~-33 ~15 ~62 minecraft:air
fill ~-64 ~16 ~31 ~-33 ~47 ~62 minecraft:air
fill ~-64 ~48 ~31 ~-33 ~79 ~62 minecraft:air
place template minecraft:eldravar/bosque/27 ~-64 ~-48 ~31
execute if block ~-59 ~6 ~53 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
