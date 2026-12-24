fill ~-10 ~-12 ~-138 ~21 ~19 ~-107 minecraft:air
fill ~-10 ~20 ~-138 ~21 ~51 ~-107 minecraft:air
fill ~-10 ~52 ~-138 ~21 ~83 ~-107 minecraft:air
fill ~-10 ~-52 ~-138 ~21 ~-27 ~-107 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/11 ~-10 ~-26 ~-138
execute if block ~21 ~12 ~-118 minecraft:cut_sandstone run scoreboard players add #pedacos_solmar eld 1
