fill ~22 ~-12 ~-106 ~53 ~19 ~-75 minecraft:air
fill ~22 ~20 ~-106 ~53 ~51 ~-75 minecraft:air
fill ~22 ~52 ~-106 ~53 ~83 ~-75 minecraft:air
fill ~22 ~-52 ~-106 ~53 ~-27 ~-75 minecraft:stone replace minecraft:water
place template minecraft:eldravar/brasmonte/22 ~22 ~-26 ~-106
execute if block ~22 ~75 ~-96 minecraft:red_nether_brick_slab run scoreboard players add #pedacos_brasmonte eld 1
