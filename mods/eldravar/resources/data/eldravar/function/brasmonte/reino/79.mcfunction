fill ~86 ~-12 ~54 ~117 ~19 ~85 minecraft:air
fill ~86 ~20 ~54 ~117 ~51 ~85 minecraft:air
fill ~86 ~52 ~54 ~117 ~83 ~85 minecraft:air
fill ~86 ~-52 ~54 ~117 ~-27 ~85 minecraft:stone replace minecraft:water
place template minecraft:eldravar/brasmonte/79 ~86 ~-26 ~54
execute if block ~86 ~28 ~85 minecraft:red_nether_brick_slab run scoreboard players add #pedacos_brasmonte eld 1
