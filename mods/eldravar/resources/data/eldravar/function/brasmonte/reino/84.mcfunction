fill ~-106 ~-12 ~86 ~-75 ~19 ~117 minecraft:air
fill ~-106 ~20 ~86 ~-75 ~51 ~117 minecraft:air
fill ~-106 ~52 ~86 ~-75 ~83 ~117 minecraft:air
fill ~-106 ~-52 ~86 ~-75 ~-27 ~117 minecraft:stone replace minecraft:water
place template minecraft:eldravar/brasmonte/84 ~-106 ~-26 ~86
execute if block ~-83 ~28 ~86 minecraft:red_concrete_slab run scoreboard players add #pedacos_brasmonte eld 1
