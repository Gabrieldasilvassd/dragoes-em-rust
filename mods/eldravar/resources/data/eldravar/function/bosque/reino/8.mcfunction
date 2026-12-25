fill ~-32 ~-48 ~-65 ~-1 ~-17 ~-34 minecraft:air
fill ~-32 ~-16 ~-65 ~-1 ~15 ~-34 minecraft:air
fill ~-32 ~16 ~-65 ~-1 ~47 ~-34 minecraft:air
fill ~-32 ~48 ~-65 ~-1 ~79 ~-34 minecraft:air
place template minecraft:eldravar/bosque/8 ~-32 ~-48 ~-65
execute if block ~-6 ~4 ~-54 minecraft:stone_bricks run scoreboard players add #pedacos_bosque eld 1
