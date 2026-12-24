fill ~86 ~-12 ~86 ~117 ~19 ~117 minecraft:air
fill ~86 ~20 ~86 ~117 ~51 ~117 minecraft:air
fill ~86 ~52 ~86 ~117 ~83 ~117 minecraft:air
fill ~86 ~-52 ~86 ~117 ~-27 ~117 minecraft:stone replace minecraft:water
place template minecraft:eldravar/brasmonte/90 ~86 ~-26 ~86
execute if block ~86 ~26 ~86 minecraft:red_nether_brick_slab run scoreboard players add #pedacos_brasmonte eld 1
