fill ~54 ~-12 ~-106 ~85 ~19 ~-75 minecraft:air
fill ~54 ~20 ~-106 ~85 ~51 ~-75 minecraft:air
fill ~54 ~52 ~-106 ~85 ~83 ~-75 minecraft:air
fill ~54 ~-52 ~-106 ~85 ~-27 ~-75 minecraft:stone replace minecraft:water
place template minecraft:eldravar/brasmonte/23 ~54 ~-26 ~-106
execute if block ~54 ~35 ~-92 minecraft:red_nether_brick_slab run scoreboard players add #pedacos_brasmonte eld 1
