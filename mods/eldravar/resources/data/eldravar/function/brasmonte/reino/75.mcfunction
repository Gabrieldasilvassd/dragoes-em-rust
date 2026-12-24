fill ~-42 ~-12 ~54 ~-11 ~19 ~85 minecraft:air
fill ~-42 ~20 ~54 ~-11 ~51 ~85 minecraft:air
fill ~-42 ~52 ~54 ~-11 ~83 ~85 minecraft:air
fill ~-42 ~-52 ~54 ~-11 ~-27 ~85 minecraft:stone replace minecraft:water
place template minecraft:eldravar/brasmonte/75 ~-42 ~-26 ~54
execute if block ~-15 ~7 ~54 minecraft:red_nether_brick_stairs run scoreboard players add #pedacos_brasmonte eld 1
