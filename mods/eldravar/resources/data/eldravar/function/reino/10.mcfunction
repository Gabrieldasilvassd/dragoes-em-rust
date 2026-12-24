fill ~-50 ~-12 ~-64 ~-19 ~19 ~-33 minecraft:air
fill ~-50 ~20 ~-64 ~-19 ~51 ~-33 minecraft:air
fill ~-50 ~52 ~-64 ~-19 ~83 ~-33 minecraft:air
fill ~-50 ~-52 ~-64 ~-19 ~-27 ~-33 minecraft:stone replace minecraft:water
place template minecraft:eldravar/10 ~-50 ~-26 ~-64
execute if block ~-31 ~31 ~-33 minecraft:blue_concrete_slab run scoreboard players add #pedacos eld 1
