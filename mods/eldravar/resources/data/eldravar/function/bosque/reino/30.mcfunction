fill ~32 ~-48 ~31 ~63 ~-17 ~62 minecraft:air
fill ~32 ~-16 ~31 ~63 ~15 ~62 minecraft:air
fill ~32 ~16 ~31 ~63 ~47 ~62 minecraft:air
fill ~32 ~48 ~31 ~63 ~79 ~62 minecraft:air
place template minecraft:eldravar/bosque/30 ~32 ~-48 ~31
execute if block ~49 ~9 ~62 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
