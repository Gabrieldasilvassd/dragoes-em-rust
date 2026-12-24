fill ~54 ~-12 ~86 ~85 ~19 ~117 minecraft:air
fill ~54 ~20 ~86 ~85 ~51 ~117 minecraft:air
fill ~54 ~52 ~86 ~85 ~83 ~117 minecraft:air
fill ~54 ~-52 ~86 ~85 ~-27 ~117 minecraft:stone replace minecraft:water
place template minecraft:eldravar/brasmonte/89 ~54 ~-26 ~86
execute if block ~85 ~28 ~86 minecraft:red_nether_brick_slab run scoreboard players add #pedacos_brasmonte eld 1
