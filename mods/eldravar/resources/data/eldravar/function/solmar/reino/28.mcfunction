fill ~-138 ~-12 ~-74 ~-107 ~19 ~-43 minecraft:air
fill ~-138 ~20 ~-74 ~-107 ~51 ~-43 minecraft:air
fill ~-138 ~52 ~-74 ~-107 ~83 ~-43 minecraft:air
fill ~-138 ~-52 ~-74 ~-107 ~-27 ~-43 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/28 ~-138 ~-26 ~-74
execute if block ~-112 ~12 ~-43 minecraft:cut_sandstone run scoreboard players add #pedacos_solmar eld 1
