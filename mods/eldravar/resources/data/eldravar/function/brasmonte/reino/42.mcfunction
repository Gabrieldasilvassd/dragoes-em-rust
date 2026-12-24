fill ~-42 ~-12 ~-42 ~-11 ~19 ~-11 minecraft:air
fill ~-42 ~20 ~-42 ~-11 ~51 ~-11 minecraft:air
fill ~-42 ~52 ~-42 ~-11 ~83 ~-11 minecraft:air
fill ~-42 ~-52 ~-42 ~-11 ~-27 ~-11 minecraft:stone replace minecraft:water
place template minecraft:eldravar/brasmonte/42 ~-42 ~-26 ~-42
execute if block ~-42 ~40 ~-28 minecraft:red_nether_brick_slab run scoreboard players add #pedacos_brasmonte eld 1
