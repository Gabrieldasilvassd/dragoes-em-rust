fill ~-28 ~-37 ~-26 ~3 ~-6 ~5 minecraft:air
fill ~-28 ~-5 ~-26 ~3 ~26 ~5 minecraft:air
fill ~-28 ~27 ~-26 ~3 ~58 ~5 minecraft:air
place template minecraft:eldravar/duelo/5 ~-28 ~-37 ~-26
execute if block ~-25 ~44 ~-25 minecraft:blue_concrete_slab run scoreboard players add #pedacos_duelo eld 1
