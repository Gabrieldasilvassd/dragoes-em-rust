fill ~-106 ~-12 ~-138 ~-75 ~19 ~-107 minecraft:air
fill ~-106 ~20 ~-138 ~-75 ~51 ~-107 minecraft:air
fill ~-106 ~52 ~-138 ~-75 ~83 ~-107 minecraft:air
fill ~-106 ~-52 ~-138 ~-75 ~-27 ~-107 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/8 ~-106 ~-26 ~-138
execute if block ~-75 ~40 ~-111 minecraft:stone run scoreboard players add #pedacos_norvendal eld 1
