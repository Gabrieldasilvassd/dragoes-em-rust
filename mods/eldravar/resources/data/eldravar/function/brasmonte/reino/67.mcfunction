fill ~54 ~-12 ~22 ~85 ~19 ~53 minecraft:air
fill ~54 ~20 ~22 ~85 ~51 ~53 minecraft:air
fill ~54 ~52 ~22 ~85 ~83 ~53 minecraft:air
fill ~54 ~-52 ~22 ~85 ~-27 ~53 minecraft:stone replace minecraft:water
place template minecraft:eldravar/brasmonte/67 ~54 ~-26 ~22
execute if block ~85 ~15 ~48 minecraft:brick_slab run scoreboard players add #pedacos_brasmonte eld 1
