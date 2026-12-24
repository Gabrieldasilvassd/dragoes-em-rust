fill ~-138 ~-12 ~-138 ~-107 ~19 ~-107 minecraft:air
fill ~-138 ~20 ~-138 ~-107 ~51 ~-107 minecraft:air
fill ~-138 ~52 ~-138 ~-107 ~83 ~-107 minecraft:air
fill ~-138 ~-52 ~-138 ~-107 ~-27 ~-107 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/7 ~-138 ~-26 ~-138
execute if block ~-107 ~23 ~-107 minecraft:andesite run scoreboard players add #pedacos_norvendal eld 1
