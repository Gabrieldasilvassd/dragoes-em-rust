fill ~-42 ~-12 ~-138 ~-11 ~19 ~-107 minecraft:air
fill ~-42 ~20 ~-138 ~-11 ~51 ~-107 minecraft:air
fill ~-42 ~52 ~-138 ~-11 ~83 ~-107 minecraft:air
fill ~-42 ~-52 ~-138 ~-11 ~-27 ~-107 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/10 ~-42 ~-26 ~-138
execute if block ~-29 ~21 ~-109 minecraft:chiseled_sandstone run scoreboard players add #pedacos_solmar eld 1
