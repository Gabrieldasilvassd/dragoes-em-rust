fill ~4 ~-37 ~6 ~35 ~-6 ~37 minecraft:air
fill ~4 ~-5 ~6 ~35 ~26 ~37 minecraft:air
fill ~4 ~27 ~6 ~35 ~58 ~37 minecraft:air
place template minecraft:eldravar/duelo/10 ~4 ~-37 ~6
execute if block ~25 ~44 ~25 minecraft:blue_concrete_slab run scoreboard players add #pedacos_duelo eld 1
