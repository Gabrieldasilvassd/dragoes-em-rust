fill ~-138 ~-12 ~-10 ~-107 ~19 ~21 minecraft:air
fill ~-138 ~20 ~-10 ~-107 ~51 ~21 minecraft:air
fill ~-138 ~52 ~-10 ~-107 ~83 ~21 minecraft:air
fill ~-138 ~-52 ~-10 ~-107 ~-27 ~21 minecraft:stone replace minecraft:water
place template minecraft:eldravar/brasmonte/50 ~-138 ~-26 ~-10
execute if block ~-119 ~32 ~9 minecraft:red_concrete_slab run scoreboard players add #pedacos_brasmonte eld 1
