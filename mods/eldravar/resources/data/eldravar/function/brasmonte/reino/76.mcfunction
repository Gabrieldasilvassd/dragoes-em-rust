fill ~-10 ~-12 ~54 ~21 ~19 ~85 minecraft:air
fill ~-10 ~20 ~54 ~21 ~51 ~85 minecraft:air
fill ~-10 ~52 ~54 ~21 ~83 ~85 minecraft:air
fill ~-10 ~-52 ~54 ~21 ~-27 ~85 minecraft:stone replace minecraft:water
place template minecraft:eldravar/brasmonte/76 ~-10 ~-26 ~54
execute if block ~21 ~9 ~54 minecraft:red_nether_brick_slab run scoreboard players add #pedacos_brasmonte eld 1
