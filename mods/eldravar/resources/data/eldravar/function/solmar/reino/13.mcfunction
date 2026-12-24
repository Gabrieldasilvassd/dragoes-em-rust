fill ~54 ~-12 ~-138 ~85 ~19 ~-107 minecraft:air
fill ~54 ~20 ~-138 ~85 ~51 ~-107 minecraft:air
fill ~54 ~52 ~-138 ~85 ~83 ~-107 minecraft:air
fill ~54 ~-52 ~-138 ~85 ~-27 ~-107 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/13 ~54 ~-26 ~-138
execute if block ~55 ~11 ~-107 minecraft:smooth_sandstone run scoreboard players add #pedacos_solmar eld 1
