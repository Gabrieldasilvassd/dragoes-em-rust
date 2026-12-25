fill ~32 ~-48 ~-65 ~63 ~-17 ~-34 minecraft:air
fill ~32 ~-16 ~-65 ~63 ~15 ~-34 minecraft:air
fill ~32 ~16 ~-65 ~63 ~47 ~-34 minecraft:air
fill ~32 ~48 ~-65 ~63 ~79 ~-34 minecraft:air
place template minecraft:eldravar/bosque/10 ~32 ~-48 ~-65
execute if block ~63 ~8 ~-53 minecraft:grass_block run scoreboard players add #pedacos_bosque eld 1
