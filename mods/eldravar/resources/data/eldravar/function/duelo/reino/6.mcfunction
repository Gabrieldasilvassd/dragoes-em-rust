fill ~4 ~-37 ~-26 ~35 ~-6 ~5 minecraft:air
fill ~4 ~-5 ~-26 ~35 ~26 ~5 minecraft:air
fill ~4 ~27 ~-26 ~35 ~58 ~5 minecraft:air
place template minecraft:eldravar/duelo/6 ~4 ~-37 ~-26
execute if block ~25 ~44 ~-25 minecraft:blue_concrete_slab run scoreboard players add #pedacos_duelo eld 1
