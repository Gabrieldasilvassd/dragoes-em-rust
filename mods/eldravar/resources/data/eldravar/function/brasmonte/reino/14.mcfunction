fill ~86 ~-12 ~-138 ~117 ~19 ~-107 minecraft:air
fill ~86 ~20 ~-138 ~117 ~51 ~-107 minecraft:air
fill ~86 ~52 ~-138 ~117 ~83 ~-107 minecraft:air
fill ~86 ~-52 ~-138 ~117 ~-27 ~-107 minecraft:stone replace minecraft:water
place template minecraft:eldravar/brasmonte/14 ~86 ~-26 ~-138
execute if block ~86 ~32 ~-107 minecraft:blackstone run scoreboard players add #pedacos_brasmonte eld 1
