fill ~-74 ~-12 ~-138 ~-43 ~19 ~-107 minecraft:air
fill ~-74 ~20 ~-138 ~-43 ~51 ~-107 minecraft:air
fill ~-74 ~52 ~-138 ~-43 ~83 ~-107 minecraft:air
fill ~-74 ~-52 ~-138 ~-43 ~-27 ~-107 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/9 ~-74 ~-26 ~-138
execute if block ~-54 ~12 ~-107 minecraft:cut_sandstone run scoreboard players add #pedacos_solmar eld 1
