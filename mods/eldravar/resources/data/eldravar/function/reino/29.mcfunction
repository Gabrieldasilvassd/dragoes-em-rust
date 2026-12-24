fill ~-18 ~-12 ~0 ~13 ~19 ~31 minecraft:air
fill ~-18 ~20 ~0 ~13 ~51 ~31 minecraft:air
fill ~-18 ~52 ~0 ~13 ~83 ~31 minecraft:air
fill ~-18 ~-52 ~0 ~13 ~-27 ~31 minecraft:stone replace minecraft:water
place template minecraft:eldravar/29 ~-18 ~-26 ~0
execute if block ~7 ~33 ~31 minecraft:blue_concrete_slab run scoreboard players add #pedacos eld 1
