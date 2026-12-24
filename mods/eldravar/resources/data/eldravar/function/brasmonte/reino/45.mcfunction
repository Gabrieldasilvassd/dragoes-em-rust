fill ~54 ~-12 ~-42 ~85 ~19 ~-11 minecraft:air
fill ~54 ~20 ~-42 ~85 ~51 ~-11 minecraft:air
fill ~54 ~52 ~-42 ~85 ~83 ~-11 minecraft:air
fill ~54 ~-52 ~-42 ~85 ~-27 ~-11 minecraft:stone replace minecraft:water
place template minecraft:eldravar/brasmonte/45 ~54 ~-26 ~-42
execute if block ~54 ~35 ~-28 minecraft:red_nether_brick_slab run scoreboard players add #pedacos_brasmonte eld 1
