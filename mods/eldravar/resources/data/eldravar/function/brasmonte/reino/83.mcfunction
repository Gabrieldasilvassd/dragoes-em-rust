fill ~-138 ~-12 ~86 ~-107 ~19 ~117 minecraft:air
fill ~-138 ~20 ~86 ~-107 ~51 ~117 minecraft:air
fill ~-138 ~52 ~86 ~-107 ~83 ~117 minecraft:air
fill ~-138 ~-52 ~86 ~-107 ~-27 ~117 minecraft:stone replace minecraft:water
place template minecraft:eldravar/brasmonte/83 ~-138 ~-26 ~86
execute if block ~-107 ~-2 ~87 minecraft:grass_block run scoreboard players add #pedacos_brasmonte eld 1
