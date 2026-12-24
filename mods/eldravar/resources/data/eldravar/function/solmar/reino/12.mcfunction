fill ~22 ~-12 ~-138 ~53 ~19 ~-107 minecraft:air
fill ~22 ~20 ~-138 ~53 ~51 ~-107 minecraft:air
fill ~22 ~52 ~-138 ~53 ~83 ~-107 minecraft:air
fill ~22 ~-52 ~-138 ~53 ~-27 ~-107 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/12 ~22 ~-26 ~-138
execute if block ~33 ~21 ~-109 minecraft:chiseled_sandstone run scoreboard players add #pedacos_solmar eld 1
