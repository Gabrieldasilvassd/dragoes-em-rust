fill ~-42 ~-12 ~-42 ~-11 ~19 ~-11 minecraft:air
fill ~-42 ~20 ~-42 ~-11 ~51 ~-11 minecraft:air
fill ~-42 ~52 ~-42 ~-11 ~83 ~-11 minecraft:air
fill ~-42 ~-52 ~-42 ~-11 ~-27 ~-11 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/42 ~-42 ~-26 ~-42
execute if block ~-42 ~42 ~-28 minecraft:blue_concrete_slab run scoreboard players add #pedacos_norvendal eld 1
