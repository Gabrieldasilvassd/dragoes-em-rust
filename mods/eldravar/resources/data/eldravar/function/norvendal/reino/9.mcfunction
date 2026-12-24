fill ~-74 ~-12 ~-138 ~-43 ~19 ~-107 minecraft:air
fill ~-74 ~20 ~-138 ~-43 ~51 ~-107 minecraft:air
fill ~-74 ~52 ~-138 ~-43 ~83 ~-107 minecraft:air
fill ~-74 ~-52 ~-138 ~-43 ~-27 ~-107 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/9 ~-74 ~-26 ~-138
execute if block ~-43 ~47 ~-129 minecraft:stone run scoreboard players add #pedacos_norvendal eld 1
